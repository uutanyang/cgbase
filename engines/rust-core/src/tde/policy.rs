//! 加密策略配置模块
//!
//! 定义字段加密策略、敏感级别、加密配置等。

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 敏感级别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SensitivityLevel {
    /// 高敏感（需要 HSM）
    High = 3,
    
    /// 中敏感（需要 KMS）
    Medium = 2,
    
    /// 低敏感（本地密钥）
    Low = 1,
    
    /// 不加密
    None = 0,
}

impl Default for SensitivityLevel {
    fn default() -> Self {
        Self::Medium
    }
}

impl SensitivityLevel {
    /// 是否需要 HSM
    pub fn requires_hsm(&self) -> bool {
        *self == SensitivityLevel::High
    }
    
    /// 是否需要 KMS
    pub fn requires_kms(&self) -> bool {
        *self == SensitivityLevel::Medium || *self == SensitivityLevel::High
    }
    
    /// 从整数创建
    pub fn from_int(value: u8) -> Self {
        match value {
            3 => SensitivityLevel::High,
            2 => SensitivityLevel::Medium,
            1 => SensitivityLevel::Low,
            _ => SensitivityLevel::None,
        }
    }
}

/// 加密策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptionPolicy {
    /// 敏感级别
    sensitivity_level: SensitivityLevel,
    
    /// 加密算法
    algorithm: String,
    
    /// 密钥轮换周期（天）
    key_rotation_days: u32,
    
    /// 是否启用审计
    audit_enabled: bool,
    
    /// 是否支持懒解密
    lazy_decryption: bool,
    
    /// 加密元数据存储位置
    metadata_storage: MetadataStorage,
}

impl EncryptionPolicy {
    /// 创建默认策略
    pub fn new() -> Self {
        Self {
            sensitivity_level: SensitivityLevel::Medium,
            algorithm: crate::tde::ENCRYPTION_ALGORITHM.to_string(),
            key_rotation_days: 90,
            audit_enabled: true,
            lazy_decryption: true,
            metadata_storage: MetadataStorage::Database,
        }
    }
    
    /// 创建高敏感策略
    pub fn high_security() -> Self {
        Self {
            sensitivity_level: SensitivityLevel::High,
            algorithm: crate::tde::ENCRYPTION_ALGORITHM.to_string(),
            key_rotation_days: 30,
            audit_enabled: true,
            lazy_decryption: false,
            metadata_storage: MetadataStorage::Hsm,
        }
    }
    
    /// 创建低敏感策略
    pub fn low_security() -> Self {
        Self {
            sensitivity_level: SensitivityLevel::Low,
            algorithm: crate::tde::ENCRYPTION_ALGORITHM.to_string(),
            key_rotation_days: 365,
            audit_enabled: true,
            lazy_decryption: true,
            metadata_storage: MetadataStorage::Local,
        }
    }
    
    /// 设置敏感级别
    pub fn with_sensitivity(mut self, level: SensitivityLevel) -> Self {
        self.sensitivity_level = level;
        self
    }
    
    /// 设置密钥轮换周期
    pub fn with_rotation_days(mut self, days: u32) -> Self {
        self.key_rotation_days = days;
        self
    }
    
    /// 获取敏感级别
    pub fn sensitivity_level(&self) -> SensitivityLevel {
        self.sensitivity_level
    }
    
    /// 获取加密算法
    pub fn algorithm(&self) -> &str {
        &self.algorithm
    }
    
    /// 获取密钥轮换周期
    pub fn key_rotation_days(&self) -> u32 {
        self.key_rotation_days
    }
    
    /// 是否启用审计
    pub fn audit_enabled(&self) -> bool {
        self.audit_enabled
    }
    
    /// 是否支持懒解密
    pub fn lazy_decryption(&self) -> bool {
        self.lazy_decryption
    }
}

impl Default for EncryptionPolicy {
    fn default() -> Self {
        Self::new()
    }
}

/// 元数据存储位置
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MetadataStorage {
    /// 数据库存储
    Database,
    
    /// 本地文件存储
    Local,
    
    /// HSM 存储
    Hsm,
    
    /// KMS 存储
    Kms,
}

/// 字段加密配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldEncryptionConfig {
    /// 表名
    table_name: String,
    
    /// 字段名
    field_name: String,
    
    /// 加密策略
    policy: EncryptionPolicy,
    
    /// 密钥 ID
    key_id: String,
    
    /// 当前密钥版本
    key_version: String,
    
    /// 创建时间
    created_at: i64,
    
    /// 最后更新时间
    updated_at: i64,
    
    /// 是否启用
    enabled: bool,
}

impl FieldEncryptionConfig {
    /// 创建字段加密配置
    pub fn new(table_name: String, field_name: String, policy: EncryptionPolicy) -> Self {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        
        Self {
            table_name,
            field_name,
            policy,
            key_id: format!("key-{}-{}", table_name, field_name),
            key_version: "v1".to_string(),
            created_at: now,
            updated_at: now,
            enabled: true,
        }
    }
    
    /// 获取表名
    pub fn table_name(&self) -> &str {
        &self.table_name
    }
    
    /// 获取字段名
    pub fn field_name(&self) -> &str {
        &self.field_name
    }
    
    /// 获取策略
    pub fn policy(&self) -> &EncryptionPolicy {
        &self.policy
    }
    
    /// 获取密钥 ID
    pub fn key_id(&self) -> &str {
        &self.key_id
    }
    
    /// 获取密钥版本
    pub fn key_version(&self) -> &str {
        &self.key_version
    }
    
    /// 更新密钥版本
    pub fn update_key_version(&mut self, version: String) {
        self.key_version = version;
        self.updated_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
    }
    
    /// 是否启用
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
    
    /// 设置启用状态
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }
    
    /// 获取唯一标识符
    pub fn unique_id(&self) -> String {
        format!("{}.{}", self.table_name, self.field_name)
    }
}

/// 加密字段注册表
#[derive(Debug, Clone, Default)]
pub struct EncryptionRegistry {
    /// 字段配置映射
    configs: HashMap<String, FieldEncryptionConfig>,
}

impl EncryptionRegistry {
    /// 创建空的注册表
    pub fn new() -> Self {
        Self {
            configs: HashMap::new(),
        }
    }
    
    /// 注册加密字段
    pub fn register(&mut self, config: FieldEncryptionConfig) {
        let key = config.unique_id();
        self.configs.insert(key, config);
    }
    
    /// 注销加密字段
    pub fn unregister(&mut self, table_name: &str, field_name: &str) {
        let key = format!("{}.{}", table_name, field_name);
        self.configs.remove(&key);
    }
    
    /// 获取字段配置
    pub fn get(&self, table_name: &str, field_name: &str) -> Option<&FieldEncryptionConfig> {
        let key = format!("{}.{}", table_name, field_name);
        self.configs.get(&key)
    }
    
    /// 检查字段是否需要加密
    pub fn is_encrypted(&self, table_name: &str, field_name: &str) -> bool {
        self.get(table_name, field_name)
            .map(|c| c.is_enabled())
            .unwrap_or(false)
    }
    
    /// 获取所有加密字段
    pub fn all_encrypted_fields(&self) -> Vec<&FieldEncryptionConfig> {
        self.configs.values().filter(|c| c.is_enabled()).collect()
    }
    
    /// 获取表的加密字段列表
    pub fn table_encrypted_fields(&self, table_name: &str) -> Vec<&FieldEncryptionConfig> {
        self.configs.values()
            .filter(|c| c.table_name() == table_name && c.is_enabled())
            .collect()
    }
    
    /// 批量更新密钥版本
    pub fn batch_update_key_version(&mut self, table_name: &str, new_version: String) {
        for config in self.configs.values_mut() {
            if config.table_name() == table_name {
                config.update_key_version(new_version.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sensitivity_level() {
        let high = SensitivityLevel::High;
        assert!(high.requires_hsm());
        assert!(high.requires_kms());
        
        let medium = SensitivityLevel::Medium;
        assert!(!medium.requires_hsm());
        assert!(medium.requires_kms());
        
        let low = SensitivityLevel::Low;
        assert!(!low.requires_hsm());
        assert!(!low.requires_kms());
    }
    
    #[test]
    fn test_encryption_policy() {
        let policy = EncryptionPolicy::high_security();
        assert_eq!(policy.sensitivity_level(), SensitivityLevel::High);
        assert_eq!(policy.key_rotation_days(), 30);
        assert!(!policy.lazy_decryption());
    }
    
    #[test]
    fn test_field_config() {
        let config = FieldEncryptionConfig::new(
            "user".to_string(),
            "phone".to_string(),
            EncryptionPolicy::default(),
        );
        
        assert_eq!(config.table_name(), "user");
        assert_eq!(config.field_name(), "phone");
        assert_eq!(config.unique_id(), "user.phone");
        assert!(config.is_enabled());
    }
    
    #[test]
    fn test_registry() {
        let mut registry = EncryptionRegistry::new();
        
        let config = FieldEncryptionConfig::new(
            "user".to_string(),
            "phone".to_string(),
            EncryptionPolicy::default(),
        );
        
        registry.register(config);
        
        assert!(registry.is_encrypted("user", "phone"));
        assert!(!registry.is_encrypted("user", "email"));
        
        registry.unregister("user", "phone");
        assert!(!registry.is_encrypted("user", "phone"));
    }
}