//! # 密钥自动轮换引擎 (RS-07)
//!
//! 基于 SM2+SM3 实现密钥派生，支持字段加密密钥定期轮换。
//! 采用密钥版本标签 + 懒解密策略，无需全量重解密数据。
//!
//! ## 特性
//!
//! - 定期/手动轮换
//! - 密钥版本管理
//! - 懒解密策略 (访问时自动解密)
//! - 多版本并存
//!
//! ## 性能目标
//!
//! - 密钥派生延迟: ≤ 2ms
//! - 无需全量重解密

mod engine;
mod derivation;
mod version;
mod rotation_log;

pub use engine::{KeyRotationEngine, RotationTrigger};
pub use derivation::{KeyDerivation, DerivedKey};
pub use version::{KeyVersionManager, KeyVersion, VersionedKey};
pub use rotation_log::{RotationLog, RotationRecord};

/// 密钥轮换周期默认值 (天)
pub const DEFAULT_ROTATION_PERIOD_DAYS: u32 = 90;

/// 最大密钥版本数
pub const MAX_KEY_VERSIONS: u32 = 10;

/// 密钥派生算法
pub const DERIVATION_ALGORITHM: &str = "SM2+SM3-KDF";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constants() {
        assert_eq!(DEFAULT_ROTATION_PERIOD_DAYS, 90);
        assert_eq!(MAX_KEY_VERSIONS, 10);
    }
}