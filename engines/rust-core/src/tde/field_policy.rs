//! 字段加密策略定义

use serde::{Deserialize, Serialize};

/// 加密级别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EncryptionLevel {
    /// 不加密
    None,
    /// 普通加密
    Standard,
    /// 敏感数据加密 (更严格)
    Sensitive,
    /// 最高级别加密
    Critical,
}

/// 字段数据类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FieldType {
    /// 字符串
    String,
    /// 整数
    Integer,
    /// 浮点数
    Float,
    /// 日期时间
    DateTime,
    /// 二进制
    Binary,
    /// JSON
    Json,
    /// Boolean
    Boolean,
}

/// 字段加密策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldEncryptionPolicy {
    /// 字段名称
    pub field_name: String,
    /// 加密级别
    pub encryption_level: EncryptionLevel,
    /// 字段类型
    pub field_type: FieldType,
    /// 密钥标识 (KMS key ID)
    pub key_id: String,
    /// 表名 (可选)
    pub table_name: Option<String>,
    /// 是否允许搜索 (加密后通常不可搜索)
    pub searchable: bool,
    /// 是否允许索引
    pub indexable: bool,
    /// 自定义加密算法 (默认 SM4-GCM)
    pub algorithm: Option<String>,
    /// 创建时间
    pub created_at: u64,
    /// 更新时间
    pub updated_at: u64,
}

impl FieldEncryptionPolicy {
    /// 创建新的字段加密策略
    pub fn new(
        field_name: impl Into<String>,
        encryption_level: EncryptionLevel,
        field_type: FieldType,
        key_id: impl Into<String>,
    ) -> Self {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Self {
            field_name: field_name.into(),
            encryption_level,
            field_type,
            key_id: key_id.into(),
            table_name: None,
            searchable: false,
            indexable: false,
            algorithm: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// 设置表名
    pub fn with_table(mut self, table_name: impl Into<String>) -> Self {
        self.table_name = Some(table_name.into());
        self
    }

    /// 设置是否可搜索
    pub fn with_searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    /// 设置是否可索引
    pub fn with_indexable(mut self, indexable: bool) -> Self {
        self.indexable = indexable;
        self
    }

    /// 设置自定义算法
    pub fn with_algorithm(mut self, algorithm: impl Into<String>) -> Self {
        self.algorithm = Some(algorithm.into());
        self
    }

    /// 更新策略
    pub fn update(&mut self, encryption_level: EncryptionLevel) {
        self.encryption_level = encryption_level;
        self.updated_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
    }

    /// 检查是否需要加密
    pub fn needs_encryption(&self) -> bool {
        self.encryption_level != EncryptionLevel::None
    }

    /// 获取加密算法
    pub fn get_algorithm(&self) -> &str {
        self.algorithm.as_deref().unwrap_or("SM4-GCM")
    }

    /// 生成策略 ID (用于缓存)
    pub fn policy_id(&self) -> String {
        if let Some(table) = &self.table_name {
            format!("{}:{}", table, self.field_name)
        } else {
            self.field_name.clone()
        }
    }
}

/// 加密策略集合
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptionPolicySet {
    /// 策略列表
    policies: Vec<FieldEncryptionPolicy>,
    /// 默认加密级别
    default_level: EncryptionLevel,
    /// 全局密钥 ID
    global_key_id: Option<String>,
}

impl Default for EncryptionPolicySet {
    fn default() -> Self {
        Self {
            policies: Vec::new(),
            default_level: EncryptionLevel::None,
            global_key_id: None,
        }
    }
}

impl EncryptionPolicySet {
    /// 创建空策略集
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加策略
    pub fn add(&mut self, policy: FieldEncryptionPolicy) {
        self.policies.push(policy);
    }

    /// 移除策略
    pub fn remove(&mut self, field_name: &str) {
        self.policies.retain(|p| p.field_name != field_name);
    }

    /// 查找策略
    pub fn find(&self, field_name: &str) -> Option<&FieldEncryptionPolicy> {
        self.policies.iter().find(|p| p.field_name == field_name)
    }

    /// 查找表字段策略
    pub fn find_table_field(&self, table: &str, field: &str) -> Option<&FieldEncryptionPolicy> {
        self.policies.iter().find(|p| {
            p.table_name.as_deref() == Some(table) && p.field_name == field
        })
    }

    /// 获取所有加密字段
    pub fn encrypted_fields(&self) -> Vec<&FieldEncryptionPolicy> {
        self.policies.iter().filter(|p| p.needs_encryption()).collect()
    }

    /// 设置默认加密级别
    pub fn set_default_level(&mut self, level: EncryptionLevel) {
        self.default_level = level;
    }

    /// 设置全局密钥
    pub fn set_global_key(&mut self, key_id: impl Into<String>) {
        self.global_key_id = Some(key_id.into());
    }

    /// 序列化为 JSON
    pub fn to_json(&self) -> crate::Result<String> {
        serde_json::to_string(self)
            .map_err(|e| crate::Error::Serialization(e.to_string()))
    }

    /// 从 JSON 解析
    pub fn from_json(json: &str) -> crate::Result<Self> {
        serde_json::from_str(json)
            .map_err(|e| crate::Error::Deserialization(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_policy_creation() {
        let policy = FieldEncryptionPolicy::new(
            "password",
            EncryptionLevel::Sensitive,
            FieldType::String,
            "key_001",
        );

        assert_eq!(policy.field_name, "password");
        assert_eq!(policy.encryption_level, EncryptionLevel::Sensitive);
        assert!(policy.needs_encryption());
        assert!(!policy.searchable);
    }

    #[test]
    fn test_policy_with_options() {
        let policy = FieldEncryptionPolicy::new(
            "credit_card",
            EncryptionLevel::Critical,
            FieldType::String,
            "key_002",
        )
        .with_table("users")
        .with_searchable(false)
        .with_indexable(false);

        assert_eq!(policy.table_name, Some("users".to_string()));
        assert_eq!(policy.policy_id(), "users:credit_card");
    }

    #[test]
    fn test_policy_set() {
        let mut set = EncryptionPolicySet::new();
        
        let p1 = FieldEncryptionPolicy::new(
            "field1",
            EncryptionLevel::Standard,
            FieldType::String,
            "key_001",
        );
        let p2 = FieldEncryptionPolicy::new(
            "field2",
            EncryptionLevel::None,
            FieldType::Integer,
            "key_002",
        );

        set.add(p1);
        set.add(p2);

        assert_eq!(set.policies.len(), 2);
        assert_eq!(set.encrypted_fields().len(), 1);
        assert!(set.find("field1").is_some());
    }

    #[test]
    fn test_policy_serialization() {
        let policy = FieldEncryptionPolicy::new(
            "secret",
            EncryptionLevel::Sensitive,
            FieldType::String,
            "key_001",
        );

        let json = serde_json::to_string(&policy).unwrap();
        let parsed: FieldEncryptionPolicy = serde_json::from_str(&json).unwrap();

        assert_eq!(policy.field_name, parsed.field_name);
        assert_eq!(policy.encryption_level, parsed.encryption_level);
    }
}