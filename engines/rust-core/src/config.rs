//! 配置管理模块
//!
//! 定义 Rust 核心引擎的配置结构。

use serde::{Deserialize, Serialize};
use std::path::Path;

/// 主配置结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// 服务配置
    pub service: ServiceConfig,
    
    /// 国密配置
    #[cfg(feature = "crypto")]
    pub crypto: CryptoConfig,
    
    /// 存储配置
    #[cfg(feature = "storage")]
    pub storage: StorageConfig,
    
    /// SQL 沙箱配置
    #[cfg(feature = "sql-sandbox")]
    pub sql_sandbox: SqlSandboxConfig,
    
    /// WASM 沙箱配置
    #[cfg(feature = "wasm-sandbox")]
    pub wasm_sandbox: WasmSandboxConfig,
}

/// 服务配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceConfig {
    /// 服务名称
    pub name: String,
    
    /// 服务版本
    pub version: String,
    
    /// 监听地址
    pub listen_addr: String,
    
    /// 监听端口
    pub listen_port: u16,
    
    /// 日志级别
    pub log_level: String,
    
    /// 是否启用指标
    pub metrics_enabled: bool,
    
    /// 指标端口
    pub metrics_port: u16,
}

impl Default for ServiceConfig {
    fn default() -> Self {
        Self {
            name: "cgbase-rust-core".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            listen_addr: "0.0.0.0".into(),
            listen_port: 9092,
            log_level: "info".into(),
            metrics_enabled: true,
            metrics_port: 9093,
        }
    }
}

/// 国密配置
#[cfg(feature = "crypto")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CryptoConfig {
    /// SM2 私钥文件路径
    pub sm2_private_key_path: String,
    
    /// SM2 公钥文件路径
    pub sm2_public_key_path: String,
    
    /// SM4 主密钥文件路径
    pub sm4_master_key_path: String,
    
    /// 是否使用 HSM
    pub use_hsm: bool,
    
    /// HSM 配置
    pub hsm: Option<HsmConfig>,
    
    /// 密钥轮换周期（天）
    pub key_rotation_days: u32,
}

#[cfg(feature = "crypto")]
impl Default for CryptoConfig {
    fn default() -> Self {
        Self {
            sm2_private_key_path: "/etc/cgbase/keys/sm2_private.key".into(),
            sm2_public_key_path: "/etc/cgbase/keys/sm2_public.key".into(),
            sm4_master_key_path: "/etc/cgbase/keys/sm4_master.key".into(),
            use_hsm: false,
            hsm: None,
            key_rotation_days: 90,
        }
    }
}

/// HSM 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HsmConfig {
    /// HSM 类型
    pub hsm_type: String,
    
    /// HSM 地址
    pub endpoint: String,
    
    /// HSM 槽位
    pub slot: u32,
    
    /// HSM 密码
    pub password: String,
}

/// 存储配置
#[cfg(feature = "storage")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StorageConfig {
    /// PostgreSQL 配置
    pub postgresql: DatabaseConfig,
    
    /// TDengine 配置
    pub tdengine: TdengineConfig,
    
    /// MinIO 配置
    pub minio: MinioConfig,
}

/// 数据库配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    /// 主库地址
    pub host: String,
    
    /// 主库端口
    pub port: u16,
    
    /// 数据库名
    pub database: String,
    
    /// 用户名
    pub username: String,
    
    /// 密码
    pub password: String,
    
    /// 连接池最小大小
    pub pool_min: u32,
    
    /// 连接池最大大小
    pub pool_max: u32,
    
    /// 连接超时（毫秒）
    pub connect_timeout_ms: u32,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            host: "localhost".into(),
            port: 5432,
            database: "cgbase".into(),
            username: "cgbase".into(),
            password: "".into(),
            pool_min: 10,
            pool_max: 100,
            connect_timeout_ms: 5000,
        }
    }
}

/// TDengine 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TdengineConfig {
    /// 服务地址
    pub host: String,
    
    /// 服务端口
    pub port: u16,
    
    /// 数据库名
    pub database: String,
    
    /// 用户名
    pub username: String,
    
    /// 密码
    pub password: String,
    
    /// 连接池大小
    pub pool_size: u32,
    
    /// 批量写入大小
    pub batch_size: u32,
    
    /// 批量写入超时（毫秒）
    pub batch_timeout_ms: u32,
}

impl Default for TdengineConfig {
    fn default() -> Self {
        Self {
            host: "localhost".into(),
            port: 6041,
            database: "cgbase_ts".into(),
            username: "root".into(),
            password: "taosdata".into(),
            pool_size: 50,
            batch_size: 1000,
            batch_timeout_ms: 1000,
        }
    }
}

/// MinIO 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinioConfig {
    /// 服务地址
    pub endpoint: String,
    
    /// Access Key
    pub access_key: String,
    
    /// Secret Key
    pub secret_key: String,
    
    /// 是否使用 SSL
    pub use_ssl: bool,
    
    /// 默认存储桶
    pub default_bucket: String,
}

impl Default for MinioConfig {
    fn default() -> Self {
        Self {
            endpoint: "localhost:9000".into(),
            access_key: "minioadmin".into(),
            secret_key: "minioadmin".into(),
            use_ssl: false,
            default_bucket: "cgbase".into(),
        }
    }
}

/// SQL 沙箱配置
#[cfg(feature = "sql-sandbox")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SqlSandboxConfig {
    /// 是否启用严格模式
    pub strict_mode: bool,
    
    /// 支持的 SQL 方言
    pub dialects: Vec<String>,
    
    /// 白名单表
    pub whitelist_tables: Vec<String>,
    
    /// 注入特征库路径
    pub injection_patterns_path: String,
}

#[cfg(feature = "sql-sandbox")]
impl Default for SqlSandboxConfig {
    fn default() -> Self {
        Self {
            strict_mode: true,
            dialects: vec!["postgresql".into(), "mysql".into(), "dameng".into()],
            whitelist_tables: vec!["system_config".into(), "public_data".into()],
            injection_patterns_path: "/etc/cgbase/config/injection_patterns.txt".into(),
        }
    }
}

/// WASM 沙箱配置
#[cfg(feature = "wasm-sandbox")]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WasmSandboxConfig {
    /// WASM 运行时类型
    pub runtime: String,
    
    /// 内存限制（字节）
    pub memory_limit: u64,
    
    /// 执行超时（毫秒）
    pub execution_timeout_ms: u64,
    
    /// 允许的函数白名单
    pub allowed_functions: Vec<String>,
}

#[cfg(feature = "wasm-sandbox")]
impl Default for WasmSandboxConfig {
    fn default() -> Self {
        Self {
            runtime: "wasmtime".into(),
            memory_limit: 10 * 1024 * 1024, // 10MB
            execution_timeout_ms: 5000,
            allowed_functions: vec![
                "check_permission".into(),
                "filter_result".into(),
                "validate_input".into(),
            ],
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            service: ServiceConfig::default(),
            
            #[cfg(feature = "crypto")]
            crypto: CryptoConfig::default(),
            
            #[cfg(feature = "storage")]
            storage: StorageConfig {
                postgresql: DatabaseConfig::default(),
                tdengine: TdengineConfig::default(),
                minio: MinioConfig::default(),
            },
            
            #[cfg(feature = "sql-sandbox")]
            sql_sandbox: SqlSandboxConfig::default(),
            
            #[cfg(feature = "wasm-sandbox")]
            wasm_sandbox: WasmSandboxConfig::default(),
        }
    }
}

impl Config {
    /// 从文件加载配置
    pub fn from_file(path: &Path) -> crate::error::Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| crate::error::Error::Config(e.to_string()))?;
        
        let config: Config = serde_yaml::from_str(&content)
            .map_err(|e| crate::error::Error::Config(e.to_string()))?;
        
        Ok(config)
    }
    
    /// 从环境变量加载配置
    pub fn from_env() -> crate::error::Result<Self> {
        dotenvy::dotenv().ok();
        
        let mut config = Config::default();
        
        // 从环境变量覆盖
        if let Ok(addr) = std::env::var("CGBASE_LISTEN_ADDR") {
            config.service.listen_addr = addr;
        }
        
        if let Ok(port) = std::env::var("CGBASE_LISTEN_PORT") {
            config.service.listen_port = port.parse()
                .map_err(|_| crate::error::Error::Config("Invalid port".into()))?;
        }
        
        if let Ok(level) = std::env::var("CGBASE_LOG_LEVEL") {
            config.service.log_level = level;
        }
        
        Ok(config)
    }
    
    /// 保存配置到文件
    pub fn save_to_file(&self, path: &Path) -> crate::error::Result<()> {
        let content = serde_yaml::to_string(self)
            .map_err(|e| crate::error::Error::Config(e.to_string()))?;
        
        std::fs::write(path, content)
            .map_err(|e| crate::error::Error::Config(e.to_string()))?;
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.service.listen_port, 9092);
    }
    
    #[test]
    fn test_from_env() {
        std::env::set_var("CGBASE_LISTEN_PORT", "8080");
        let config = Config::from_env().unwrap();
        assert_eq!(config.service.listen_port, 8080);
    }
}