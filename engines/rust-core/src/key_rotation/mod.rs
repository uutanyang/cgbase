//! # 密钥自动轮换引擎 (RS-07)
//!
//! 基于 SM2+SM3 实现密钥派生，支持字段加密密钥定期轮换。
//! 采用密钥版本标签 + 懒解密策略，无需全量重解密数据。
//!
//! ## 功能
//!
//! - 密钥派生 (SM2+SM3)
//! - 定期自动轮换
//! - 懒解密策略
//! - 多版本密钥并存
//! - 轮换回滚支持

mod engine;
mod derivation;
mod rotation;
mod lazy_decrypt;

pub use engine::{KeyRotationEngine, RotationConfig};
pub use derivation::{KeyDerivation, DerivedKey};
pub use rotation::{RotationScheduler, RotationResult};
pub use lazy_decrypt::{LazyDecryptor, KeyVersionCache};

/// 密钥 ID
pub type KeyId = String;

/// 密钥版本号
pub type KeyVersion = u64;

/// 轮换状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum RotationState {
    /// 未轮换
    NotRotated,
    /// 轮换中
    Rotating,
    /// 已轮换
    Rotated,
    /// 回滚中
    RollingBack,
    /// 已回滚
    RolledBack,
}

/// 密钥元数据
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct KeyMetadata {
    /// 密钥 ID
    pub key_id: KeyId,
    /// 当前版本
    pub current_version: KeyVersion,
    /// 创建时间
    pub created_at: chrono::DateTime<chrono::Utc>,
    /// 最后轮换时间
    pub last_rotation: Option<chrono::DateTime<chrono::Utc>>,
    /// 轮换状态
    pub state: RotationState,
    /// 轮换周期 (天)
    pub rotation_period_days: u32,
}

impl KeyMetadata {
    /// 创建新的密钥元数据
    pub fn new(key_id: KeyId) -> Self {
        Self {
            key_id,
            current_version: 1,
            created_at: chrono::Utc::now(),
            last_rotation: None,
            state: RotationState::NotRotated,
            rotation_period_days: 90,
        }
    }

    /// 检查是否需要轮换
    pub fn needs_rotation(&self) -> bool {
        if let Some(last) = self.last_rotation {
            let days_since = (chrono::Utc::now() - last).num_days();
            days_since >= self.rotation_period_days as i64
        } else {
            // 从未轮换过，检查创建时间
            let days_since = (chrono::Utc::now() - self.created_at).num_days();
            days_since >= self.rotation_period_days as i64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_metadata_creation() {
        let meta = KeyMetadata::new("key-001".to_string());
        assert_eq!(meta.current_version, 1);
        assert_eq!(meta.state, RotationState::NotRotated);
    }

    #[test]
    fn test_needs_rotation() {
        let meta = KeyMetadata::new("key-001".to_string());
        // 新创建的密钥不需要轮换
        assert!(!meta.needs_rotation());
    }
}