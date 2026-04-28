//! CGBase 跨语言共享类型定义
//!
//! 提供各语言引擎间共享的类型定义

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 服务层级
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ServiceLayer {
    RustCore,
    JavaBiz,
    GoCloud,
    PythonAi,
    TsWeb,
    Agent,
}

/// 通信协议类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ProtocolType {
    Grpc,
    Http,
    WebSocket,
    Mqtt,
}

/// 错误码
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ErrorCode {
    SUCCESS,
    INVALID_REQUEST,
    UNAUTHORIZED,
    FORBIDDEN,
    NOT_FOUND,
    INTERNAL_ERROR,
    TIMEOUT,
    RATE_LIMITED,
    SERVICE_UNAVAILABLE,
}

/// 基础请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseRequest {
    pub request_id: String,
    pub timestamp: DateTime<Utc>,
    pub user_id: Option<String>,
    pub tenant_id: Option<String>,
}

impl Default for BaseRequest {
    fn default() -> Self {
        Self {
            request_id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            user_id: None,
            tenant_id: None,
        }
    }
}

/// 基础响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseResponse {
    pub request_id: String,
    pub status: String,
    pub code: ErrorCode,
    pub message: String,
    pub latency_ms: f64,
}

impl BaseResponse {
    pub fn success(request_id: String, latency_ms: f64) -> Self {
        Self {
            request_id,
            status: "success".to_string(),
            code: ErrorCode::SUCCESS,
            message: String::new(),
            latency_ms,
        }
    }

    pub fn error(request_id: String, code: ErrorCode, message: String, latency_ms: f64) -> Self {
        Self {
            request_id,
            status: "error".to_string(),
            code,
            message,
            latency_ms,
        }
    }
}

/// 分页请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationRequest {
    pub page: u32,
    pub page_size: u32,
    pub sort_by: Option<String>,
    pub sort_order: String,
}

impl Default for PaginationRequest {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 20,
            sort_by: None,
            sort_order: "desc".to_string(),
        }
    }
}

/// 分页响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationResponse {
    pub page: u32,
    pub page_size: u32,
    pub total: u64,
    pub total_pages: u32,
    pub has_next: bool,
    pub has_prev: bool,
}

impl PaginationResponse {
    pub fn new(page: u32, page_size: u32, total: u64) -> Self {
        let total_pages = ((total as f64) / (page_size as f64)).ceil() as u32;
        Self {
            page,
            page_size,
            total,
            total_pages,
            has_next: page < total_pages,
            has_prev: page > 1,
        }
    }
}

/// 时间范围
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    pub start_time: DateTime<Utc>,
    pub end_time: DateTime<Utc>,
}

impl TimeRange {
    pub fn duration_seconds(&self) -> f64 {
        (self.end_time - self.start_time).num_seconds() as f64
    }
}

/// 地理边界
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoBounds {
    pub min_lon: f64,
    pub min_lat: f64,
    pub max_lon: f64,
    pub max_lat: f64,
}

impl GeoBounds {
    pub fn center(&self) -> (f64, f64) {
        ((self.min_lon + self.max_lon) / 2.0, (self.min_lat + self.max_lat) / 2.0)
    }
}

/// 地理点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoPoint {
    pub lon: f64,
    pub lat: f64,
}

/// 服务间调用
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceCall {
    pub from_service: ServiceLayer,
    pub to_service: ServiceLayer,
    pub protocol: ProtocolType,
    pub endpoint: String,
    pub payload: serde_json::Value,
    pub timeout_ms: u32,
}

impl Default for ServiceCall {
    fn default() -> Self {
        Self {
            from_service: ServiceLayer::RustCore,
            to_service: ServiceLayer::PythonAi,
            protocol: ProtocolType::Grpc,
            endpoint: String::new(),
            payload: serde_json::json!({}),
            timeout_ms: 30000,
        }
    }
}

/// 服务间调用结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceResult {
    pub call: ServiceCall,
    pub success: bool,
    pub data: Option<serde_json::Value>,
    pub error: Option<String>,
    pub latency_ms: f64,
}

/// 文件信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub file_id: String,
    pub filename: String,
    pub content_type: String,
    pub size_bytes: u64,
    pub checksum: String,
    pub created_at: DateTime<Utc>,
}

/// 审计日志
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub log_id: String,
    pub event_type: String,
    pub user_id: String,
    pub operation: String,
    pub resource_type: String,
    pub resource_id: String,
    pub timestamp: DateTime<Utc>,
    pub ip_address: Option<String>,
    pub details: serde_json::Value,
}

impl AuditLog {
    pub fn new(
        event_type: String,
        user_id: String,
        operation: String,
        resource_type: String,
        resource_id: String,
    ) -> Self {
        Self {
            log_id: Uuid::new_v4().to_string(),
            event_type,
            user_id,
            operation,
            resource_type,
            resource_id,
            timestamp: Utc::now(),
            ip_address: None,
            details: serde_json::json!({}),
        }
    }
}

/// 指标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metric {
    pub name: String,
    pub value: f64,
    pub unit: String,
    pub timestamp: DateTime<Utc>,
    pub tags: std::collections::HashMap<String, String>,
}

/// 权限
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permission {
    pub permission_id: String,
    pub name: String,
    pub description: String,
    pub resource: String,
    pub action: String,
}

/// 角色
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Role {
    pub role_id: String,
    pub name: String,
    pub permissions: Vec<Permission>,
}

/// 用户上下文
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserContext {
    pub user_id: String,
    pub tenant_id: String,
    pub roles: Vec<Role>,
    pub permissions: Vec<String>,
    pub session_id: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base_request_default() {
        let req = BaseRequest::default();
        assert!(!req.request_id.is_empty());
    }

    #[test]
    fn test_geo_bounds_center() {
        let bounds = GeoBounds {
            min_lon: 0.0,
            min_lat: 0.0,
            max_lon: 10.0,
            max_lat: 10.0,
        };
        let (lon, lat) = bounds.center();
        assert_eq!(lon, 5.0);
        assert_eq!(lat, 5.0);
    }

    #[test]
    fn test_pagination_response() {
        let resp = PaginationResponse::new(1, 20, 100);
        assert_eq!(resp.total_pages, 5);
        assert!(resp.has_next);
        assert!(!resp.has_prev);
    }

    #[test]
    fn test_serde() {
        let req = BaseRequest::default();
        let json = serde_json::to_string(&req).unwrap();
        let decoded: BaseRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(req.request_id, decoded.request_id);
    }
}