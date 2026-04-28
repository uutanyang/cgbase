//! 字段加密配置

use crate::crypto::Sm4Mode;
use crate::tde::{KeyId, KeyVersion};
use serde::{Deserialize, Serialize};

/// 加密策略
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EncryptionPolicy {
    /// 必须加密
    Required,
    /// 可选加密
    Optional,
    /// 条件加密 (根据字段值判断)
    Conditional,
}

/// 字段加密配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldEncryptionConfig {
    /// 密钥 ID
    pub key_id: KeyId,
    /// 密钥版本
    pub key_version: KeyVersion,
    /// 加密模式
    pub mode: Sm4Mode,
    /// 加密策略
    pub policy: EncryptionPolicy,
    /// 条件表达式 (用于 Conditional 策略)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
    /// 是否启用审计日志
    pub audit_enabled: bool,
}

impl FieldEncryptionConfig {
    /// 创建新的字段加密配置
    pub fn new(key_id: KeyId, key_version: KeyVersion, mode: Sm4Mode) -> Self {
        Self {
            key_id,
            key_version,
            mode,
            policy: EncryptionPolicy::Required,
            condition: None,
            audit_enabled: true,
        }
    }

    /// 设置加密策略
    pub fn with_policy(self, policy: EncryptionPolicy) -> Self {
        Self { policy, ..self }
    }

    /// 设置条件表达式
    pub fn with_condition(self, condition: String) -> Self {
        Self {
            policy: EncryptionPolicy::Conditional,
            condition: Some(condition),
            ..self
        }
    }

    /// 禁用审计
    pub fn without_audit(self) -> Self {
        Self { audit_enabled: false, ..self }
    }

    /// 判断是否需要加密
    pub fn should_encrypt(&self, field_value: &[u8]) -> bool {
        match self.policy {
            EncryptionPolicy::Required => true,
            EncryptionPolicy::Optional => !field_value.is_empty(),
            EncryptionPolicy::Conditional => {
                // TODO: 实现条件表达式解析
                self.condition.is_some()
            }
        }
    }
}

/// 表加密配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableEncryptionConfig {
    /// 表名称
    pub table_name: String,
    /// 字段配置列表
    pub fields: Vec<FieldEncryptionConfig>,
    /// 全表加密标志
    pub full_table_encryption: bool,
}

impl TableEncryptionConfig {
    /// 创建表加密配置
    pub fn new(table_name: String) -> Self {
        Self {
            table_name,
            fields: Vec::new(),
            full_table_encryption: false,
        }
    }

    /// 添加字段配置
    pub fn add_field(&mut self, config: FieldEncryptionConfig) {
        self.fields.push(config);
    }

    /// 获取字段配置
    pub fn get_field(&self, field_name: &str) -> Option<&FieldEncryptionConfig> {
        self.fields.iter().find(|f| f.key_id.contains(field_name))
    }
}

/// 加密配置管理器
pub struct EncryptionConfigManager {
    /// 表配置缓存
    tables: std::collections::HashMap<String, TableEncryptionConfig>,
}

impl EncryptionConfigManager {
    /// 创建配置管理器
    pub fn new() -> Self {
        Self {
            tables: std::collections::HashMap::new(),
        }
    }

    /// 注册表配置
    pub fn register_table(&mut self, config: TableEncryptionConfig) {
        self.tables.insert(config.table_name.clone(), config);
    }

    /// 获取表配置
    pub fn get_table(&self, table_name: &str) -> Option<&TableEncryptionConfig> {
        self.tables.get(table_name)
    }

    /// 从 JSON 加载配置
    pub fn load_from_json(&mut self, json: &str) -> crate::Result<()> {
        let config: Vec<TableEncryptionConfig> = serde_json::from_str(json)
            .map_err(|e| crate::Error::Deserialization(e.to_string()))?;

        for table_config in config {
            self.register_table(table_config);
        }

        Ok(())
    }

    /// 导出为 JSON
    pub fn export_to_json(&self) -> crate::Result<String> {
        let config: Vec<_> = self.tables.values().collect();
        serde_json::to_string(&config)
            .map_err(|e| crate::Error::Serialization(e.to_string()))
    }
}

impl Default for EncryptionConfigManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_field_config_creation() {
        let config = FieldEncryptionConfig::new("key-001".to_string(), 1, Sm4Mode::Cbc);

        assert_eq!(config.key_id, "key-001");
        assert_eq!(config.key_version, 1);
        assert_eq!(config.mode, Sm4Mode::Cbc);
        assert_eq!(config.policy, EncryptionPolicy::Required);
    }

    #[test]
    fn test_should_encrypt() {
        let required = FieldEncryptionConfig::new("key-001".to_string(), 1, Sm4Mode::Cbc);
        assert!(required.should_encrypt(b"data"));

        let optional = FieldEncryptionConfig::new("key-001".to_string(), 1, Sm4Mode::Cbc)
            .with_policy(EncryptionPolicy::Optional);
        assert!(optional.should_encrypt(b"data"));
        assert!(!optional.should_encrypt(b""));
    }

    #[test]
    fn test_table_config() {
        let mut table_config = TableEncryptionConfig::new("users".to_string());
        table_config.add_field(FieldEncryptionConfig::new("key-001".to_string(), 1, Sm4Mode::Cbc));

        assert_eq!(table_config.fields.len(), 1);
    }

    #[test]
    fn test_config_manager() {
        let mut manager = EncryptionConfigManager::new();
        let table_config = TableEncryptionConfig::new("users".to_string());
        manager.register_table(table_config);

        assert!(manager.get_table("users").is_some());
    }
}