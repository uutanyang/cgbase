//! 字段级透明加密 (TDE+) 模块
//!
//! 对标记为"加密"的字段，在 Rust 内存层完成 SM4 加解密。
//! DBA 直连数据库仅见密文，密钥通过 KMS/HSM 统一管理。
//!
//! ## 核心特性
//!
//! - 透明性：应用层无需修改代码
//! - 字段级粒度：精确控制哪些字段需要加密
//! - 密钥管理：支持 KMS/HSM
//! - 性能目标：加解密延迟 ≤0.05ms/次
//!
//! ## 使用示例
//!
//! ```rust,ignore
//! use cgbase_core::tde::{TdeEngine, EncryptionPolicy, KeyProvider};
//!
//! // 创建加密引擎
//! let engine = TdeEngine::new(Sm4KeyProvider::new(kms_config));
//!
//! // 注册加密字段
//! engine.register_encrypted_field("user", "phone", EncryptionPolicy::default());
//!
//! // 自动加解密
//! let encrypted = engine.encrypt_field("user", "phone", "13800138000");
//! let decrypted = engine.decrypt_field("user", "phone", &encrypted);
//! ```

mod engine;
mod policy;
mod key_provider;
mod kms;
mod hsm;
mod audit;

pub use engine::{TdeEngine, EncryptedField};
pub use policy::{EncryptionPolicy, FieldEncryptionConfig, SensitivityLevel, EncryptionRegistry};
pub use key_provider::{KeyProvider, KeyVersion, KeyId, EncryptedKey, LocalKeyProvider, KeyCache};
pub use kms::{KmsClient, KmsConfig, CachedKmsProvider};
pub use hsm::{HsmClient, HsmConfig, HsmType, HsmProviderWithFallback, HsmConnectionState, HsmFallbackStrategy};
pub use audit::{TdeAuditLog, AuditEventType, AuditResult, ComplianceReport};

/// TDE 模块版本
pub const TDE_VERSION: &str = "1.0.0";

/// 加密算法标识
pub const ENCRYPTION_ALGORITHM: &str = "SM4-GCM";

/// 密钥版本前缀
pub const KEY_VERSION_PREFIX: &str = "v";