//! # CGBase Rust Core Engine
//!
//! 安全底座、性能极限突破者。所有跨语言调用的最终防线，所有涉密计算的执行沙箱。
//!
//! ## 模块概览
//!
//! | 模块 | 功能 | 状态 |
//! |:---|:---|:---:|
//! | `crypto` | RS-05~07 国密全栈与密钥管理 | 🚧 开发中 |
//! | `storage` | RS-01 多态存储路由引擎 | 🔴 待开发 |
//! | `metadata` | RS-02 元数据即时编译器 | 🔴 待开发 |
//! | `ddl` | RS-03 无锁在线DDL引擎 | 🔴 待开发 |
//! | `sql_sandbox` | RS-04 SQL注入免疫沙箱 | 🔴 待开发 |
//! | `tde` | RS-06 字段级透明加密 | 🔴 待开发 |
//! | `key_rotation` | RS-07 密钥自动轮换引擎 | 🔴 待开发 |
//! | `wasm_sandbox` | RS-08 WASM权限与AI拦截沙箱 | 🔴 待开发 |
//! | `spatial` | RS-09 空间算子加速(SIMD) | 🔴 待开发 |
//! | `timeseries` | RS-10 时序向量化聚合算子 | 🔴 待开发 |
//! | `audit` | RS-11 SM3链式防篡改审计 | 🔴 待开发 |
//!
//! ## 使用示例
//!
//! ```rust,ignore
//! use cgbase_core::crypto::{Sm2, Sm3, Sm4};
//!
//! // SM2 签名验签
//! let sm2 = Sm2::generate_keypair();
//! let signature = sm2.sign("message");
//! let valid = sm2.verify("message", &signature);
//!
//! // SM4 加解密
//! let sm4 = Sm4::new(key);
//! let encrypted = sm4.encrypt_gcm plaintext");
//! let decrypted = sm4.decrypt_gcm(&encrypted);
//! ```

#![warn(missing_docs)]
#![warn(rustdoc::missing_crate_level_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

pub mod error;
pub mod config;

// 模块导出（按 feature 控制）
#[cfg(feature = "crypto")]
pub mod crypto;

#[cfg(feature = "storage")]
pub mod storage;

#[cfg(feature = "metadata")]
pub mod metadata;

#[cfg(feature = "ddl")]
pub mod ddl;

#[cfg(feature = "sql-sandbox")]
pub mod sql_sandbox;

#[cfg(feature = "tde")]
pub mod tde;

#[cfg(feature = "key-rotation")]
pub mod key_rotation;

#[cfg(feature = "wasm-sandbox")]
pub mod wasm_sandbox;

#[cfg(feature = "spatial")]
pub mod spatial;

#[cfg(feature = "timeseries")]
pub mod timeseries;

#[cfg(feature = "audit")]
pub mod audit;

/// 公共类型和工具
pub mod common {
    /// ID 类型（雪花算法）
    pub type Id = u64;
    
    /// 时间戳类型
    pub type Timestamp = i64;
    
    /// 字节向量
    pub type Bytes = Vec<u8>;
    
    /// 十六进制字符串
    pub type HexString = String;
}

/// 库版本信息
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 构建信息
pub const BUILD_INFO: &str = concat!(
    "cgbase-rust-core v", env!("CARGO_PKG_VERSION"),
    " (", env!("CARGO_PKG_RUST_VERSION"), ")"
);

/// 初始化函数
pub fn init() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    
    tracing::info!("CGBase Rust Core Engine initialized: {}", BUILD_INFO);
    Ok(())
}

/// 重新导出常用类型
pub mod prelude {
    pub use crate::error::{Error, Result};
    pub use crate::common::*;
    
    #[cfg(feature = "crypto")]
    pub use crate::crypto::{Sm2, Sm3, Sm4, Sm4Mode};
}