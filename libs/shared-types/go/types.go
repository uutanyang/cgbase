# CGBase 跨语言共享类型 - Go 版本

package cgbase_types

import (
	"time"
)

// ServiceLayer 服务层级
type ServiceLayer string

const (
	ServiceLayerRustCore  ServiceLayer = "rust_core"
	ServiceLayerJavaBiz   ServiceLayer = "java_biz"
	ServiceLayerGoCloud   ServiceLayer = "go_cloud"
	ServiceLayerPythonAi  ServiceLayer = "python_ai"
	ServiceLayerTsWeb     ServiceLayer = "ts_web"
	ServiceLayerAgent     ServiceLayer = "agent"
)

// ProtocolType 通信协议类型
type ProtocolType string

const (
	ProtocolTypeGrpc      ProtocolType = "grpc"
	ProtocolTypeHttp      ProtocolType = "http"
	ProtocolTypeWebSocket ProtocolType = "websocket"
	ProtocolTypeMqtt      ProtocolType = "mqtt"
)

// ErrorCode 错误码
type ErrorCode string

const (
	ErrorCodeSuccess            ErrorCode = "SUCCESS"
	ErrorCodeInvalidRequest     ErrorCode = "INVALID_REQUEST"
	ErrorCodeUnauthorized       ErrorCode = "UNAUTHORIZED"
	ErrorCodeForbidden          ErrorCode = "FORBIDDEN"
	ErrorCodeNotFound           ErrorCode = "NOT_FOUND"
	ErrorCodeInternalError      ErrorCode = "INTERNAL_ERROR"
	ErrorCodeTimeout            ErrorCode = "TIMEOUT"
	ErrorCodeRateLimited        ErrorCode = "RATE_LIMITED"
	ErrorCodeServiceUnavailable ErrorCode = "SERVICE_UNAVAILABLE"
)

// BaseRequest 基础请求
type BaseRequest struct {
	RequestID string     `json:"request_id"`
	Timestamp time.Time  `json:"timestamp"`
	UserID    *string    `json:"user_id,omitempty"`
	TenantID  *string    `json:"tenant_id,omitempty"`
}

// NewBaseRequest 创建基础请求
func NewBaseRequest() *BaseRequest {
	return &BaseRequest{
		RequestID: generateUUID(),
		Timestamp: time.Now().UTC(),
	}
}

// BaseResponse 基础响应
type BaseResponse struct {
	RequestID string    `json:"request_id"`
	Status    string    `json:"status"`
	Code      ErrorCode `json:"code"`
	Message   string    `json:"message"`
	LatencyMs float64   `json:"latency_ms"`
}

// SuccessResponse 创建成功响应
func SuccessResponse(requestID string, latencyMs float64) *BaseResponse {
	return &BaseResponse{
		RequestID: requestID,
		Status:    "success",
		Code:      ErrorCodeSuccess,
		Message:   "",
		LatencyMs: latencyMs,
	}
}

// ErrorResponse 创建错误响应
func ErrorResponse(requestID string, code ErrorCode, message string, latencyMs float64) *BaseResponse {
	return &BaseResponse{
		RequestID: requestID,
		Status:    "error",
		Code:      code,
		Message:   message,
		LatencyMs: latencyMs,
	}
}

// PaginationRequest 分页请求
type PaginationRequest struct {
	Page      int    `json:"page"`
	PageSize  int    `json:"page_size"`
	SortBy    string `json:"sort_by,omitempty"`
	SortOrder string `json:"sort_order"`
}

// NewPaginationRequest 创建分页请求
func NewPaginationRequest() *PaginationRequest {
	return &PaginationRequest{
		Page:      1,
		PageSize:  20,
		SortOrder: "desc",
	}
}

// PaginationResponse 分页响应
type PaginationResponse struct {
	Page       int  `json:"page"`
	PageSize   int  `json:"page_size"`
	Total      int64 `json:"total"`
	TotalPages int  `json:"total_pages"`
	HasNext    bool `json:"has_next"`
	HasPrev    bool `json:"has_prev"`
}

// NewPaginationResponse 创建分页响应
func NewPaginationResponse(page, pageSize int, total int64) *PaginationResponse {
	totalPages := int(total) / pageSize
	if int(total) % pageSize > 0 {
		totalPages++
	}

	return &PaginationResponse{
		Page:       page,
		PageSize:   pageSize,
		Total:      total,
		TotalPages: totalPages,
		HasNext:    page < totalPages,
		HasPrev:    page > 1,
	}
}

// TimeRange 时间范围
type TimeRange struct {
	StartTime time.Time `json:"start_time"`
	EndTime   time.Time `json:"end_time"`
}

// DurationSeconds 计算时长(秒)
func (t *TimeRange) DurationSeconds() float64 {
	return t.EndTime.Sub(t.StartTime).Seconds()
}

// GeoBounds 地理边界
type GeoBounds struct {
	MinLon float64 `json:"min_lon"`
	MinLat float64 `json:"min_lat"`
	MaxLon float64 `json:"max_lon"`
	MaxLat float64 `json:"max_lat"`
}

// Center 计算中心点
func (b *GeoBounds) Center() (float64, float64) {
	return (b.MinLon + b.MaxLon) / 2, (b.MinLat + b.MaxLat) / 2
}

// GeoPoint 地理点
type GeoPoint struct {
	Lon float64 `json:"lon"`
	Lat float64 `json:"lat"`
}

// ServiceCall 服务间调用
type ServiceCall struct {
	FromService ServiceLayer `json:"from_service"`
	ToService   ServiceLayer `json:"to_service"`
	Protocol    ProtocolType `json:"protocol"`
	Endpoint    string       `json:"endpoint"`
	Payload     interface{}  `json:"payload"`
	TimeoutMs   int          `json:"timeout_ms"`
}

// ServiceResult 服务间调用结果
type ServiceResult struct {
	Call      ServiceCall `json:"call"`
	Success   bool        `json:"success"`
	Data      interface{} `json:"data,omitempty"`
	Error     string      `json:"error,omitempty"`
	LatencyMs float64     `json:"latency_ms"`
}

// FileInfo 文件信息
type FileInfo struct {
	FileID      string    `json:"file_id"`
	Filename    string    `json:"filename"`
	ContentType string    `json:"content_type"`
	SizeBytes   int64     `json:"size_bytes"`
	Checksum    string    `json:"checksum"`
	CreatedAt   time.Time `json:"created_at"`
}

// AuditLog 审计日志
type AuditLog struct {
	LogID        string                 `json:"log_id"`
	EventType    string                 `json:"event_type"`
	UserID       string                 `json:"user_id"`
	Operation    string                 `json:"operation"`
	ResourceType string                 `json:"resource_type"`
	ResourceID   string                 `json:"resource_id"`
	Timestamp    time.Time              `json:"timestamp"`
	IPAddress    string                 `json:"ip_address,omitempty"`
	Details      map[string]interface{} `json:"details"`
}

// NewAuditLog 创建审计日志
func NewAuditLog(eventType, userID, operation, resourceType, resourceID string) *AuditLog {
	return &AuditLog{
		LogID:        generateUUID(),
		EventType:    eventType,
		UserID:       userID,
		Operation:    operation,
		ResourceType: resourceType,
		ResourceID:   resourceID,
		Timestamp:    time.Now().UTC(),
		Details:      make(map[string]interface{}),
	}
}

// Metric 指标
type Metric struct {
	Name      string            `json:"name"`
	Value     float64           `json:"value"`
	Unit      string            `json:"unit"`
	Timestamp time.Time         `json:"timestamp"`
	Tags      map[string]string `json:"tags"`
}

// Permission 权限
type Permission struct {
	PermissionID string `json:"permission_id"`
	Name         string `json:"name"`
	Description  string `json:"description"`
	Resource     string `json:"resource"`
	Action       string `json:"action"`
}

// Role 角色
type Role struct {
	RoleID      string       `json:"role_id"`
	Name        string       `json:"name"`
	Permissions []Permission `json:"permissions"`
}

// UserContext 用户上下文
type UserContext struct {
	UserID      string   `json:"user_id"`
	TenantID    string   `json:"tenant_id"`
	Roles       []Role   `json:"roles"`
	Permissions []string `json:"permissions"`
	SessionID   string   `json:"session_id,omitempty"`
}

// 辅助函数
func generateUUID() string {
	// 简化实现，实际应使用 uuid 库
	return time.Now().Format("20060102150405")
}