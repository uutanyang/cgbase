//! 审计日志条目定义

use crate::crypto::sm3::Sm3;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 审计级别
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditLevel {
    /// 调试信息
    Debug,
    /// 一般信息
    Info,
    /// 警告
    Warning,
    /// 错误
    Error,
    /// 严重错误
    Critical,
    /// 安全事件
    Security,
}

impl AuditLevel {
    /// 获取级别数值
    pub fn level_value(&self) -> u8 {
        match self {
            Self::Debug => 0,
            Self::Info => 1,
            Self::Warning => 2,
            Self::Error => 3,
            Self::Critical => 4,
            Self::Security => 5,
        }
    }
}

/// 审计事件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditEventType {
    // 用户操作
    /// 用户登录
    UserLogin,
    /// 用户登出
    UserLogout,
    /// 用户创建
    UserCreate,
    /// 用户删除
    UserDelete,
    /// 用户修改
    UserUpdate,
    /// 权限变更
    PermissionChange,

    // 数据操作
    /// 数据读取
    DataRead,
    /// 数据写入
    DataWrite,
    /// 数据删除
    DataDelete,
    /// 数据修改
    DataModify,
    /// 数据导出
    DataExport,

    // 安全操作
    /// 密钥轮换
    KeyRotation,
    /// 加密操作
    EncryptionOperation,
    /// 解密操作
    DecryptionOperation,
    /// 篡改检测
    TamperingDetected,
    /// SQL注入检测
    SqlInjectionDetected,
    /// WASM逃逸检测
    WasmEscapeDetected,

    // 系统操作
    /// 系统启动
    SystemStart,
    /// 系统停止
    SystemStop,
    /// 配置变更
    ConfigChange,
    /// 模块加载
    ModuleLoad,
    /// 模块卸载
    ModuleUnload,

    // 其他
    /// 自定义事件
    Custom,
}

/// 审计日志条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogEntry {
    /// 事件类型
    pub event_type: AuditEventType,
    /// 审计级别
    pub level: AuditLevel,
    /// 事件名称
    pub event_name: String,
    /// 模块名称
    pub module: String,
    /// 操作描述
    pub action: String,
    /// 操作者
    pub operator: Option<String>,
    /// 操作者 ID
    pub operator_id: Option<String>,
    /// 目标资源
    pub target: Option<String>,
    /// 目标类型
    pub target_type: Option<String>,
    /// IP 地址
    pub ip_address: Option<String>,
    /// 时间戳
    pub timestamp: u64,
    /// 结果状态
    pub result: AuditResult,
    /// 附加信息
    pub details: HashMap<String, String>,
    /// 请求 ID (用于追踪)
    pub request_id: Option<String>,
    /// 会话 ID
    pub session_id: Option<String>,
}

/// 审计结果
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditResult {
    /// 成功
    Success,
    /// 失败
    Failure,
    /// 部分成功
    Partial,
    /// 跳过
    Skipped,
}

impl AuditLogEntry {
    /// 创建审计日志条目
    pub fn new(
        level: AuditLevel,
        event_name: impl Into<String>,
        module: impl Into<String>,
        action: impl Into<String>,
    ) -> Self {
        Self {
            event_type: AuditEventType::Custom,
            level,
            event_name: event_name.into(),
            module: module.into(),
            action: action.into(),
            operator: None,
            operator_id: None,
            target: None,
            target_type: None,
            ip_address: None,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            result: AuditResult::Success,
            details: HashMap::new(),
            request_id: None,
            session_id: None,
        }
    }

    /// 创建带事件类型的审计日志
    pub fn with_event_type(
        event_type: AuditEventType,
        level: AuditLevel,
        module: impl Into<String>,
        action: impl Into<String>,
    ) -> Self {
        Self {
            event_type,
            level,
            event_name: Self::event_type_name(event_type),
            module: module.into(),
            action: action.into(),
            operator: None,
            operator_id: None,
            target: None,
            target_type: None,
            ip_address: None,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            result: AuditResult::Success,
            details: HashMap::new(),
            request_id: None,
            session_id: None,
        }
    }

    /// 获取事件类型名称
    fn event_type_name(event_type: AuditEventType) -> String {
        match event_type {
            AuditEventType::UserLogin => "user_login",
            AuditEventType::UserLogout => "user_logout",
            AuditEventType::UserCreate => "user_create",
            AuditEventType::UserDelete => "user_delete",
            AuditEventType::UserUpdate => "user_update",
            AuditEventType::PermissionChange => "permission_change",
            AuditEventType::DataRead => "data_read",
            AuditEventType::DataWrite => "data_write",
            AuditEventType::DataDelete => "data_delete",
            AuditEventType::DataModify => "data_modify",
            AuditEventType::DataExport => "data_export",
            AuditEventType::KeyRotation => "key_rotation",
            AuditEventType::EncryptionOperation => "encryption_operation",
            AuditEventType::DecryptionOperation => "decryption_operation",
            AuditEventType::TamperingDetected => "tampering_detected",
            AuditEventType::SqlInjectionDetected => "sql_injection_detected",
            AuditEventType::WasmEscapeDetected => "wasm_escape_detected",
            AuditEventType::SystemStart => "system_start",
            AuditEventType::SystemStop => "system_stop",
            AuditEventType::ConfigChange => "config_change",
            AuditEventType::ModuleLoad => "module_load",
            AuditEventType::ModuleUnload => "module_unload",
            AuditEventType::Custom => "custom",
        }.to_string()
    }

    /// 设置操作者
    pub fn with_operator(mut self, operator: impl Into<String>) -> Self {
        self.operator = Some(operator.into());
        self
    }

    /// 设置操作者 ID
    pub fn with_operator_id(mut self, id: impl Into<String>) -> Self {
        self.operator_id = Some(id.into());
        self
    }

    /// 设置目标
    pub fn with_target(mut self, target: impl Into<String>, target_type: impl Into<String>) -> Self {
        self.target = Some(target.into());
        self.target_type = Some(target_type.into());
        self
    }

    /// 设置 IP 地址
    pub fn with_ip(mut self, ip: impl Into<String>) -> Self {
        self.ip_address = Some(ip.into());
        self
    }

    /// 设置结果
    pub fn with_result(mut self, result: AuditResult) -> Self {
        self.result = result;
        self
    }

    /// 设置请求 ID
    pub fn with_request_id(mut self, id: impl Into<String>) -> Self {
        self.request_id = Some(id.into());
        self
    }

    /// 设置会话 ID
    pub fn with_session_id(mut self, id: impl Into<String>) -> Self {
        self.session_id = Some(id.into());
        self
    }

    /// 添加详情
    pub fn add_detail(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.details.insert(key.into(), value.into());
        self
    }

    /// 序列化为字节
    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }

    /// 从字节解析
    pub fn from_bytes(bytes: &[u8]) -> crate::Result<Self> {
        serde_json::from_slice(bytes)
            .map_err(|e| crate::Error::Deserialization(e.to_string()))
    }

    /// 计算条目哈希
    pub fn compute_hash(&self) -> [u8; 32] {
        Sm3::hash(&self.to_bytes())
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

/// 审计日志构建器
pub struct AuditLogBuilder {
    entry: AuditLogEntry,
}

impl AuditLogBuilder {
    /// 创建构建器
    pub fn new(
        level: AuditLevel,
        event_name: impl Into<String>,
        module: impl Into<String>,
        action: impl Into<String>,
    ) -> Self {
        Self {
            entry: AuditLogEntry::new(level, event_name, module, action),
        }
    }

    /// 创建带事件类型的构建器
    pub fn with_type(
        event_type: AuditEventType,
        level: AuditLevel,
        module: impl Into<String>,
        action: impl Into<String>,
    ) -> Self {
        Self {
            entry: AuditLogEntry::with_event_type(event_type, level, module, action),
        }
    }

    /// 设置操作者
    pub fn operator(mut self, operator: impl Into<String>) -> Self {
        self.entry.operator = Some(operator.into());
        self
    }

    /// 设置目标
    pub fn target(mut self, target: impl Into<String>, target_type: impl Into<String>) -> Self {
        self.entry.target = Some(target.into());
        self.entry.target_type = Some(target_type.into());
        self
    }

    /// 设置结果
    pub fn result(mut self, result: AuditResult) -> Self {
        self.entry.result = result;
        self
    }

    /// 设置 IP
    pub fn ip(mut self, ip: impl Into<String>) -> Self {
        self.entry.ip_address = Some(ip.into());
        self
    }

    /// 添加详情
    pub fn detail(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.entry.details.insert(key.into(), value.into());
        self
    }

    /// 构建
    pub fn build(self) -> AuditLogEntry {
        self.entry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_entry_creation() {
        let entry = AuditLogEntry::new(
            AuditLevel::Info,
            "test_event",
            "test_module",
            "test_action",
        );

        assert_eq!(entry.level, AuditLevel::Info);
        assert_eq!(entry.event_name, "test_event");
        assert_eq!(entry.module, "test_module");
    }

    #[test]
    fn test_audit_entry_with_options() {
        let entry = AuditLogEntry::new(
            AuditLevel::Security,
            "login",
            "auth",
            "user login",
        )
        .with_operator("admin")
        .with_operator_id("user_001")
        .with_target("system", "resource")
        .with_ip("192.168.1.1")
        .with_result(AuditResult::Success)
        .with_request_id("req_001");

        assert_eq!(entry.operator, Some("admin".to_string()));
        assert_eq!(entry.operator_id, Some("user_001".to_string()));
        assert_eq!(entry.ip_address, Some("192.168.1.1".to_string()));
    }

    #[test]
    fn test_audit_entry_serialization() {
        let entry = AuditLogEntry::new(
            AuditLevel::Info,
            "test",
            "module",
            "action",
        );

        let bytes = entry.to_bytes();
        assert!(!bytes.is_empty());

        let parsed = AuditLogEntry::from_bytes(&bytes).unwrap();
        assert_eq!(entry.event_name, parsed.event_name);
    }

    #[test]
    fn test_audit_builder() {
        let entry = AuditLogBuilder::new(
            AuditLevel::Warning,
            "data_access",
            "storage",
            "read data",
        )
        .operator("user_001")
        .target("table_users", "database_table")
        .result(AuditResult::Success)
        .detail("rows", "100")
        .build();

        assert_eq!(entry.operator, Some("user_001".to_string()));
        assert_eq!(entry.details.get("rows"), Some(&"100".to_string()));
    }

    #[test]
    fn test_audit_level_value() {
        assert_eq!(AuditLevel::Debug.level_value(), 0);
        assert_eq!(AuditLevel::Info.level_value(), 1);
        assert_eq!(AuditLevel::Security.level_value(), 5);
    }
}