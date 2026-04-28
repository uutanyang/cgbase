//! 密钥轮换引擎核心实现

use crate::{Error, Result};
use crate::crypto::{SM4_KEY_SIZE, SM2_KEY_SIZE};
use crate::crypto::sm2::{Sm2, Sm2KeyPair, Sm2PrivateKey};
use crate::crypto::sm3::Sm3;
use crate::key_rotation::{
    KeyDerivation, KeyVersionManager, RotationLog,
    DEFAULT_ROTATION_PERIOD_DAYS, MAX_KEY_VERSIONS,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use std::time::{Duration, Instant};

/// 轮换触发方式
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RotationTrigger {
    /// 自动定时轮换
    AutoScheduled,
    /// 手动触发轮换
    Manual,
    /// 密钥泄露触发轮换
    LeakDetected,
    /// 安全审计触发轮换
    AuditTriggered,
}

/// 轮换策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RotationPolicy {
    /// 密钥 ID
    pub key_id: String,
    /// 轮换周期 (天)
    pub rotation_period_days: u32,
    /// 是否自动轮换
    pub auto_rotation: bool,
    /// 最大版本数
    pub max_versions: u32,
    /// 警告阈值 (距离过期多少天开始警告)
    pub warning_threshold_days: u32,
}

impl Default for RotationPolicy {
    fn default() -> Self {
        Self {
            key_id: "".to_string(),
            rotation_period_days: DEFAULT_ROTATION_PERIOD_DAYS,
            auto_rotation: true,
            max_versions: MAX_KEY_VERSIONS,
            warning_threshold_days: 7,
        }
    }
}

impl RotationPolicy {
    /// 创建轮换策略
    pub fn new(key_id: impl Into<String>) -> Self {
        Self {
            key_id: key_id.into(),
            ..Default::default()
        }
    }

    /// 设置轮换周期
    pub fn with_period(mut self, days: u32) -> Self {
        self.rotation_period_days = days;
        self
    }

    /// 设置自动轮换
    pub fn with_auto_rotation(mut self, auto: bool) -> Self {
        self.auto_rotation = auto;
        self
    }

    /// 设置最大版本数
    pub fn with_max_versions(mut self, max: u32) -> Self {
        self.max_versions = max;
        self
    }

    /// 检查是否需要轮换
    pub fn needs_rotation(&self, current_version_age_days: u32) -> bool {
        self.auto_rotation && current_version_age_days >= self.rotation_period_days
    }
}

/// 密钥轮换引擎
pub struct KeyRotationEngine {
    /// 密钥派生器
    derivation: Arc<KeyDerivation>,
    /// 版本管理器
    version_manager: Arc<KeyVersionManager>,
    /// 轮换日志
    rotation_log: Arc<RotationLog>,
    /// 轮换策略
    policies: RwLock<HashMap<String, RotationPolicy>>,
    /// 主密钥对
    master_keypair: RwLock<Option<Sm2KeyPair>>,
}

impl KeyRotationEngine {
    /// 创建密钥轮换引擎
    pub fn new() -> Result<Self> {
        let derivation = Arc::new(KeyDerivation::new()?);
        let version_manager = Arc::new(KeyVersionManager::new());
        let rotation_log = Arc::new(RotationLog::new());

        Ok(Self {
            derivation,
            version_manager,
            rotation_log,
            policies: RwLock::new(HashMap::new()),
            master_keypair: RwLock::new(None),
        })
    }

    /// 初始化主密钥
    pub fn initialize_master_key(&self) -> Result<()> {
        let keypair = Sm2::generate_keypair()?;
        *self.master_keypair.write() = Some(keypair);
        Ok(())
    }

    /// 设置已有主密钥
    pub fn set_master_keypair(&self, keypair: Sm2KeyPair) {
        *self.master_keypair.write() = Some(keypair);
    }

    /// 注册轮换策略
    pub fn register_policy(&self, policy: RotationPolicy) -> Result<()> {
        self.policies.write().insert(policy.key_id.clone(), policy);
        Ok(())
    }

    /// 执行密钥轮换
    ///
    /// 生成新版本密钥，旧版本密钥保留用于懒解密
    pub fn rotate(&self, key_id: &str, trigger: RotationTrigger) -> Result<u32> {
        let policy = self.policies.read().get(key_id).cloned();
        let policy = policy.unwrap_or_else(|| RotationPolicy::new(key_id));

        // 检查最大版本数
        let current_versions = self.version_manager.version_count(key_id);
        if current_versions >= policy.max_versions {
            // 移除最旧版本
            let oldest = self.version_manager.get_oldest_version(key_id)?;
            self.version_manager.remove_version(key_id, oldest)?;
        }

        // 派生新密钥
        let master_keypair = self.master_keypair.read().clone();
        let master_keypair = master_keypair.ok_or_else(|| Error::KeyDerivation("Master key not initialized".to_string()))?;

        let new_version = self.version_manager.next_version(key_id);
        let derived_key = self.derivation.derive_key(
            &master_keypair.private_key(),
            key_id,
            new_version,
        )?;

        // 注册新版本
        self.version_manager.add_version(key_id, new_version, derived_key.key)?;

        // 记录轮换日志
        self.rotation_log.record(
            key_id,
            new_version,
            trigger,
            Instant::now(),
        )?;

        Ok(new_version)
    }

    /// 获取当前版本密钥
    pub fn get_current_key(&self, key_id: &str) -> Result<(u32, [u8; SM4_KEY_SIZE])> {
        let version = self.version_manager.get_current_version(key_id)?;
        let key = self.version_manager.get_key(key_id, version)?;
        Ok((version, key))
    }

    /// 获取指定版本密钥 (懒解密支持)
    pub fn get_key_for_version(&self, key_id: &str, version: u32) -> Result<[u8; SM4_KEY_SIZE]> {
        self.version_manager.get_key(key_id, version)
    }

    /// 检查是否需要轮换
    pub fn check_rotation_needed(&self, key_id: &str) -> Result<bool> {
        let policy = self.policies.read().get(key_id).cloned();
        if let Some(policy) = policy {
            if !policy.auto_rotation {
                return Ok(false);
            }

            let last_rotation = self.rotation_log.last_rotation(key_id)?;
            let age_days = last_rotation.elapsed_days();

            Ok(policy.needs_rotation(age_days))
        } else {
            Ok(false)
        }
    }

    /// 获取即将过期的密钥列表
    pub fn get_expiring_keys(&self, within_days: u32) -> Result<Vec<String>> {
        let policies = self.policies.read();
        let mut expiring = Vec::new();

        for (key_id, policy) in policies.iter() {
            if policy.auto_rotation {
                let last_rotation = self.rotation_log.last_rotation(key_id)?;
                let age_days = last_rotation.elapsed_days();
                let days_to_expire = policy.rotation_period_days - age_days;

                if days_to_expire <= within_days {
                    expiring.push(key_id.clone());
                }
            }
        }

        Ok(expiring)
    }

    /// 回滚到指定版本
    pub fn rollback(&self, key_id: &str, target_version: u32) -> Result<()> {
        // 验证目标版本存在
        if !self.version_manager.has_version(key_id, target_version) {
            return Err(Error::InvalidKeyVersion(target_version));
        }

        // 设置当前版本为目标版本
        self.version_manager.set_current_version(key_id, target_version)?;

        // 记录回滚
        self.rotation_log.record(
            key_id,
            target_version,
            RotationTrigger::Manual,
            Instant::now(),
        )?;

        Ok(())
    }

    /// 批量轮换检查
    pub fn batch_check_and_rotate(&self) -> Result<Vec<(String, u32)>> {
        let mut rotated = Vec::new();
        let policies = self.policies.read().clone();

        for (key_id, _policy) in policies.iter() {
            if self.check_rotation_needed(key_id)? {
                let new_version = self.rotate(key_id, RotationTrigger::AutoScheduled)?;
                rotated.push((key_id.clone(), new_version));
            }
        }

        Ok(rotated)
    }

    /// 获取轮换历史
    pub fn get_rotation_history(&self, key_id: &str) -> Result<Vec<crate::key_rotation::RotationRecord>> {
        self.rotation_log.get_history(key_id)
    }

    /// 获取密钥版本信息
    pub fn get_version_info(&self, key_id: &str) -> Result<Vec<crate::key_rotation::KeyVersion>> {
        self.version_manager.get_all_versions(key_id)
    }

    /// 清理过期版本
    pub fn cleanup_old_versions(&self) -> Result<usize> {
        let mut cleaned = 0;
        let policies = self.policies.read();

        for (key_id, policy) in policies.iter() {
            let versions = self.version_manager.version_count(key_id);
            if versions > policy.max_versions {
                let to_remove = versions - policy.max_versions;
                for _ in 0..to_remove {
                    let oldest = self.version_manager.get_oldest_version(key_id)?;
                    self.version_manager.remove_version(key_id, oldest)?;
                    cleaned += 1;
                }
            }
        }

        Ok(cleaned)
    }
}

impl Default for KeyRotationEngine {
    fn default() -> Self {
        Self::new().expect("Failed to create KeyRotationEngine")
    }
}

/// 轮换状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RotationStatus {
    /// 密钥 ID
    pub key_id: String,
    /// 当前版本
    pub current_version: u32,
    /// 最后轮换时间
    pub last_rotation_at: u64,
    /// 下次轮换时间
    pub next_rotation_at: u64,
    /// 版本总数
    pub total_versions: u32,
    /// 状态
    pub status: KeyStatus,
}

/// 密钥状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyStatus {
    /// 正常
    Normal,
    /// 即将过期
    ExpiringSoon,
    /// 已过期
    Expired,
    /// 需要轮换
    NeedsRotation,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rotation_policy() {
        let policy = RotationPolicy::new("key_001")
            .with_period(30)
            .with_auto_rotation(true);

        assert_eq!(policy.key_id, "key_001");
        assert_eq!(policy.rotation_period_days, 30);
        assert!(policy.needs_rotation(30));
        assert!(!policy.needs_rotation(15));
    }

    #[test]
    fn test_key_rotation_engine() {
        let engine = KeyRotationEngine::new().unwrap();
        engine.initialize_master_key().unwrap();

        let policy = RotationPolicy::new("key_001");
        engine.register_policy(policy).unwrap();

        // 执行轮换
        let version = engine.rotate("key_001", RotationTrigger::Manual).unwrap();
        assert_eq!(version, 1);

        // 再次轮换
        let version2 = engine.rotate("key_001", RotationTrigger::Manual).unwrap();
        assert_eq!(version2, 2);

        // 获取当前密钥
        let (v, key) = engine.get_current_key("key_001").unwrap();
        assert_eq!(v, 2);
        assert_eq!(key.len(), SM4_KEY_SIZE);
    }

    #[test]
    fn test_rollback() {
        let engine = KeyRotationEngine::new().unwrap();
        engine.initialize_master_key().unwrap();

        engine.register_policy(RotationPolicy::new("key_001")).unwrap();

        // 轮换两次
        engine.rotate("key_001", RotationTrigger::Manual).unwrap();
        engine.rotate("key_001", RotationTrigger::Manual).unwrap();

        // 回滚到版本 1
        engine.rollback("key_001", 1).unwrap();

        let (version, _) = engine.get_current_key("key_001").unwrap();
        assert_eq!(version, 1);
    }
}