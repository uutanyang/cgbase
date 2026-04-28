//! 多态存储路由引擎 (RS-01)
//!
//! 根据元数据自动路由数据到合适的存储后端：
//! - 关系型：PostgreSQL、达梦、人大金仓、TiDB
//! - 时序：TDengine
//! - 空间：PostGIS
//! - 文件：MinIO

//! 存储类型枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageType {
    /// 关系型数据库
    Relational,
    /// 时序数据库
    Timeseries,
    /// 空间数据库
    Spatial,
    /// 文件存储
    File,
}

/// 存储路由配置
#[derive(Debug, Clone)]
pub struct StorageRouterConfig {
    /// 存储类型
    storage_type: StorageType,
    /// 连接字符串
    connection_string: String,
}

impl Default for StorageRouterConfig {
    fn default() -> Self {
        Self {
            storage_type: StorageType::Relational,
            connection_string: String::new(),
        }
    }
}

/// 存储路由器（占位实现）
pub struct StorageRouter {
    config: StorageRouterConfig,
}

impl StorageRouter {
    /// 创建存储路由器
    pub fn new(config: StorageRouterConfig) -> Self {
        Self { config }
    }

    /// 获取存储类型
    pub fn storage_type(&self) -> StorageType {
        self.config.storage_type
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_storage_router_creation() {
        let config = StorageRouterConfig::default();
        let router = StorageRouter::new(config);
        assert_eq!(router.storage_type(), StorageType::Relational);
    }
}