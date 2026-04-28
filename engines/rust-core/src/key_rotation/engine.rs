//! 密钥轮换引擎核心实现

use crate::{Error, Result};
use crate::key_rotation::{KeyId, KeyVersion, KeyMetadata, RotationState};
use crate::key_rotation::derivation::{KeyDerivation, DerivedKey};
use crate::key_rotation::rotation::{RotationScheduler, RotationResult};
use crate::key_rotation::lazy_decrypt::{LazyDecryptor, KeyVersionCache};
use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use chrono::{DateTime, Utc};

/// 轮换配置
#[derive(Debug, Clone)]
pub struct RotationConfig {
    /// 自动轮换周期 (天)
    pub rotation_period_days: u32,
    /// 是否启用自动轮换
    pub auto_rotation_enabled: bool,
    /// 最大密钥版本数
    pub max_key_versions: u32,
    /// 懒解密阈值 (秒)
    pub lazy_decrypt_threshold_secs: u64,
}

impl Default for RotationConfig {
    fn default() -> Self {
        Self {
            rotation_period_days: 90,
            auto_rotation_enabled: true,
            max_key_versions: 10,
            lazy_decrypt_threshold_secs: 3600,
        }
    }
}

/// 密钥轮换引擎
pub struct KeyRotationEngine {
    /// 密钥派生器
    derivation: Arc<KeyDerivation>,
    /// 轮换调度器
    scheduler: RotationScheduler,
    /// 懒解密器
    lazy_decryptor: LazyDecryptor,
    /// 密钥元数据缓存
    key_metadata: RwLock<HashMap<KeyId, KeyMetadata>>,
    /// 密钥版本缓存
    key_versions: RwLock<HashMap<KeyId, HashMap<KeyVersion, DerivedKey>>>,
    /// 配置
    config: RotationConfig,
}

impl KeyRotationEngine {
    /// 创建密钥轮换引擎
    pub fn new(config: RotationConfig) -> Self {
        Self {
            derivation: Arc::new(KeyDerivation::new()),
            scheduler: RotationScheduler::new(config.rotation_period_days),
            lazy_decryptor: LazyDecryptor::new(config.lazy_decrypt_threshold_secs),
            key_metadata: RwLock::new(HashMap::new()),
            key_versions: RwLock::new(HashMap::new()),
            config,
        }
    }

    /// 注册新密钥
    pub fn register_key(&self, key_id: KeyId, master_key: &[u8]) -> Result<()> {
        // 派生初始密钥
        let derived = self.derivation.derive_key(&key_id, 1, master_key)?;

        // 存储元数据
        let metadata = KeyMetadata::new(key_id.clone());
        self.key_metadata.write().insert(key_id.clone(), metadata);

        // 存储密钥版本
        let mut versions = HashMap::new();
        versions.insert(1, derived);
        self.key_versions.write().insert(key_id, versions);

        Ok(())
    }

    /// 执行密钥轮换
    pub fn rotate_key(&self, key_id: &KeyId, master_key: &[u8]) -> Result<RotationResult> {
        // 获取当前元数据
        let metadata = self.key_metadata.read()
            .get(key_id)
            .cloned()
            .ok_or_else(|| Error::KeyRetrieval(format!("Key {} not found", key_id)))?;

        // 检查版本限制
        if metadata.current_version >= self.config.max_key_versions as u64 {
            return Err(Error::RotationFailed("Max key versions reached".to_string()));
        }

        // 更新状态为轮换中
        {
            let mut meta = self.key_metadata.write();
            if let Some(m) = meta.get_mut(key_id) {
                m.state = RotationState::Rotating;
            }
        }

        // 派生新密钥
        let new_version = metadata.current_version + 1;
        let derived = self.derivation.derive_key(key_id, new_version, master_key)?;

        // 存储新版本
        {
            let mut versions = self.key_versions.write();
            if let Some(v) = versions.get_mut(key_id) {
                v.insert(new_version, derived);
            }
        }

        // 更新元数据
        let now = Utc::now();
        {
            let mut meta = self.key_metadata.write();
            if let Some(m) = meta.get_mut(key_id) {
                m.current_version = new_version;
                m.last_rotation = Some(now);
                m.state = RotationState::Rotated;
            }
        }

        // 清理旧版本 (保留最近 N 个)
        self.cleanup_old_versions(key_id)?;

        Ok(RotationResult {
            key_id: key_id.clone(),
            old_version: metadata.current_version,
            new_version,
            rotated_at: now,
        })
    }

    /// 获取当前密钥版本
    pub fn get_current_version(&self, key_id: &KeyId) -> Result<KeyVersion> {
        let metadata = self.key_metadata.read()
            .get(key_id)
            .cloned()
            .ok_or_else(|| Error::KeyRetrieval(format!("Key {} not found", key_id)))?;

        Ok(metadata.current_version)
    }

    /// 获取密钥
    pub fn get_key(&self, key_id: &KeyId, version: KeyVersion) -> Result<Vec<u8>> {
        let versions = self.key_versions.read();
        let key_versions = versions.get(key_id)
            .ok_or_else(|| Error::KeyRetrieval(format!("Key {} not found", key_id)))?;

        let derived = key_versions.get(&version)
            .ok_or_else(|| Error::InvalidKeyVersion(version))?;

        Ok(derived.key_bytes.clone())
    }

    /// 获取当前密钥
    pub fn get_current_key(&self, key_id: &KeyId) -> Result<(KeyVersion, Vec<u8>)> {
        let version = self.get_current_version(key_id)?;
        let key = self.get_key(key_id, version)?;
        Ok((version, key))
    }

    /// 懒解密数据
    ///
    /// 如果数据使用旧版本密钥加密，按需解密
    pub fn lazy_decrypt(&self, key_id: &KeyId, ciphertext: &[u8], data_version: KeyVersion) -> Result<Vec<u8>> {
        self.lazy_decryptor.decrypt(key_id, ciphertext, data_version, self)
    }

    /// 回滚密钥轮换
    pub fn rollback(&self, key_id: &KeyId) -> Result<KeyVersion> {
        let metadata = self.key_metadata.read()
            .get(key_id)
            .cloned()
            .ok_or_else(|| Error::KeyRetrieval(format!("Key {} not found", key_id)))?;

        if metadata.current_version <= 1 {
            return Err(Error::RollbackFailed("Cannot rollback to version 0".to_string()));
        }

        // 更新状态
        {
            let mut meta = self.key_metadata.write();
            if let Some(m) = meta.get_mut(key_id) {
                m.state = RotationState::RollingBack;
            }
        }

        // 回滚到前一版本
        let rollback_version = metadata.current_version - 1;

        {
            let mut meta = self.key_metadata.write();
            if let Some(m) = meta.get_mut(key_id) {
                m.current_version = rollback_version;
                m.state = RotationState::RolledBack;
            }
        }

        Ok(rollback_version)
    }

    /// 清理旧版本密钥
    fn cleanup_old_versions(&self, key_id: &KeyId) -> Result<()> {
        let metadata = self.key_metadata.read()
            .get(key_id)
            .cloned()
            .ok_or_else(|| Error::KeyRetrieval(format!("Key {} not found", key_id)))?;

        let keep_count = self.config.max_key_versions as usize;
        let current = metadata.current_version;

        // 计算需要保留的最低版本
        let min_version = if current > keep_count as u64 {
            current - keep_count as u64 + 1
        } else {
            1
        };

        // 移除过低版本
        {
            let mut versions = self.key_versions.write();
            if let Some(v) = versions.get_mut(key_id) {
                v.retain(|ver, _| *ver >= min_version);
            }
        }

        Ok(())
    }

    /// 检查需要轮换的密钥
    pub fn check_keys_needing_rotation(&self) -> Vec<KeyId> {
        self.key_metadata.read()
            .iter()
            .filter(|(_, meta)| meta.needs_rotation() && self.config.auto_rotation_enabled)
            .map(|(key_id, _)| key_id.clone())
            .collect()
    }

    /// 获取密钥元数据
    pub fn get_metadata(&self, key_id: &KeyId) -> Option<KeyMetadata> {
        self.key_metadata.read().get(key_id).cloned()
    }

    /// 列出所有密钥版本
    pub fn list_versions(&self, key_id: &KeyId) -> Result<Vec<KeyVersion>> {
        let versions = self.key_versions.read();
        let key_versions = versions.get(key_id)
            .ok_or_else(|| Error::KeyRetrieval(format!("Key {} not found", key_id)))?;

        Ok(key_versions.keys().cloned().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_engine() -> KeyRotationEngine {
        KeyRotationEngine::new(RotationConfig::default())
    }

    #[test]
    fn test_register_key() {
        let engine = create_test_engine();
        let master_key = [0u8; 32];

        engine.register_key("key-001".to_string(), &master_key).unwrap();

        let version = engine.get_current_version(&"key-001".to_string()).unwrap();
        assert_eq!(version, 1);
    }

    #[test]
    fn test_rotate_key() {
        let engine = create_test_engine();
        let master_key = [0u8; 32];

        engine.register_key("key-001".to_string(), &master_key).unwrap();

        let result = engine.rotate_key(&"key-001".to_string(), &master_key).unwrap();
        assert_eq!(result.new_version, 2);

        let version = engine.get_current_version(&"key-001".to_string()).unwrap();
        assert_eq!(version, 2);
    }

    #[test]
    fn test_get_key() {
        let engine = create_test_engine();
        let master_key = [0u8; 32];

        engine.register_key("key-001".to_string(), &master_key).unwrap();

        let (version, key) = engine.get_current_key(&"key-001".to_string()).unwrap();
        assert_eq!(version, 1);
        assert_eq!(key.len(), 16);
    }

    #[test]
    fn test_rollback() {
        let engine = create_test_engine();
        let master_key = [0u8; 32];

        engine.register_key("key-001".to_string(), &master_key).unwrap();
        engine.rotate_key(&"key-001".to_string(), &master_key).unwrap();

        let rollback_version = engine.rollback(&"key-001".to_string()).unwrap();
        assert_eq!(rollback_version, 1);
    }
}