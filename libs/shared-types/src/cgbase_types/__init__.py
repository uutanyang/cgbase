"""CGBase 跨语言共享类型定义"""

from enum import Enum
from typing import Any, Dict, List, Optional, Union
from pydantic import BaseModel, Field
from datetime import datetime


# ==================== 枚举类型 ====================

class ServiceLayer(str, Enum):
    """服务层级"""
    RUST_CORE = "rust_core"           # 核心底座层
    JAVA_BIZ = "java_biz"              # 业务中枢层
    GO_CLOUD = "go_cloud"              # 云原生层
    PYTHON_AI = "python_ai"            # AI算法层
    TS_WEB = "ts_web"                  # 全栈交互层
    AGENT = "agent"                    # 智能体层


class ProtocolType(str, Enum):
    """通信协议类型"""
    GRPC = "grpc"
    HTTP = "http"
    WEBSOCKET = "websocket"
    MQTT = "mqtt"


class DataType(str, Enum):
    """数据类型"""
    STRING = "string"
    INTEGER = "integer"
    FLOAT = "float"
    BOOLEAN = "boolean"
    ARRAY = "array"
    OBJECT = "object"
    BINARY = "binary"
    GEOJSON = "geojson"


class ErrorCode(str, Enum):
    """错误码"""
    SUCCESS = "SUCCESS"
    INVALID_REQUEST = "INVALID_REQUEST"
    UNAUTHORIZED = "UNAUTHORIZED"
    FORBIDDEN = "FORBIDDEN"
    NOT_FOUND = "NOT_FOUND"
    INTERNAL_ERROR = "INTERNAL_ERROR"
    TIMEOUT = "TIMEOUT"
    RATE_LIMITED = "RATE_LIMITED"
    SERVICE_UNAVAILABLE = "SERVICE_UNAVAILABLE"


# ==================== 基础请求响应类型 ====================

class BaseRequest(BaseModel):
    """基础请求"""
    request_id: str = Field(default="", description="请求ID")
    timestamp: datetime = Field(default_factory=datetime.utcnow, description="请求时间")
    user_id: Optional[str] = Field(default=None, description="用户ID")
    tenant_id: Optional[str] = Field(default=None, description="租户ID")


class BaseResponse(BaseModel):
    """基础响应"""
    request_id: str = Field(..., description="请求ID")
    status: str = Field(default="success", description="状态")
    code: ErrorCode = Field(default=ErrorCode.SUCCESS, description="错误码")
    message: str = Field(default="", description="消息")
    latency_ms: float = Field(default=0.0, description="延迟毫秒")


class ErrorResponse(BaseResponse):
    """错误响应"""
    status: str = Field(default="error")
    code: ErrorCode = Field(..., description="错误码")
    message: str = Field(..., description="错误消息")
    details: Dict[str, Any] = Field(default_factory=dict, description="详细信息")


# ==================== 分页类型 ====================

class PaginationRequest(BaseModel):
    """分页请求"""
    page: int = Field(default=1, ge=1, description="页码")
    page_size: int = Field(default=20, ge=1, le=100, description="每页大小")
    sort_by: Optional[str] = Field(default=None, description="排序字段")
    sort_order: str = Field(default="desc", description="排序方向")


class PaginationResponse(BaseModel):
    """分页响应"""
    page: int = Field(..., description="当前页码")
    page_size: int = Field(..., description="每页大小")
    total: int = Field(..., description="总数")
    total_pages: int = Field(..., description="总页数")
    has_next: bool = Field(..., description="是否有下一页")
    has_prev: bool = Field(..., description="是否有上一页")


# ==================== ID 类型 ====================

class IDRequest(BaseModel):
    """ID请求"""
    id: str = Field(..., description="ID")


class MultiIDRequest(BaseModel):
    """多ID请求"""
    ids: List[str] = Field(..., description="ID列表")


# ==================== 时间范围类型 ====================

class TimeRange(BaseModel):
    """时间范围"""
    start_time: datetime = Field(..., description="开始时间")
    end_time: datetime = Field(..., description="结束时间")

    def duration_seconds(self) -> float:
        """计算时长(秒)"""
        return (self.end_time - self.start_time).total_seconds()


class TimeRangeRequest(BaseModel):
    """时间范围请求"""
    time_range: TimeRange = Field(..., description="时间范围")
    interval: Optional[str] = Field(default=None, description="时间间隔")


# ==================== 空间范围类型 ====================

class GeoBounds(BaseModel):
    """地理边界"""
    min_lon: float = Field(..., ge=-180, le=180, description="最小经度")
    min_lat: float = Field(..., ge=-90, le=90, description="最小纬度")
    max_lon: float = Field(..., ge=-180, le=180, description="最大经度")
    max_lat: float = Field(..., ge=-90, le=90, description="最大纬度")

    def center(self) -> tuple:
        """计算中心点"""
        return ((self.min_lon + self.max_lon) / 2, (self.min_lat + self.max_lat) / 2)


class GeoPoint(BaseModel):
    """地理点"""
    lon: float = Field(..., ge=-180, le=180, description="经度")
    lat: float = Field(..., ge=-90, le=90, description="纬度")


class SpatialQuery(BaseModel):
    """空间查询"""
    bounds: Optional[GeoBounds] = Field(default=None, description="边界范围")
    point: Optional[GeoPoint] = Field(default=None, description="中心点")
    radius: Optional[float] = Field(default=None, description="半径(米)")
    geometry: Optional[Dict[str, Any]] = Field(default=None, description="GeoJSON几何")


# ==================== 服务间通信类型 ====================

class ServiceCall(BaseModel):
    """服务间调用"""
    from_service: ServiceLayer = Field(..., description="调用方服务")
    to_service: ServiceLayer = Field(..., description="被调用方服务")
    protocol: ProtocolType = Field(default=ProtocolType.GRPC, description="协议类型")
    endpoint: str = Field(..., description="端点")
    payload: Dict[str, Any] = Field(default_factory=dict, description="载荷")
    timeout_ms: int = Field(default=30000, description="超时时间")


class ServiceResult(BaseModel):
    """服务间调用结果"""
    call: ServiceCall = Field(..., description="原始调用")
    success: bool = Field(..., description="是否成功")
    data: Optional[Dict[str, Any]] = Field(default=None, description="返回数据")
    error: Optional[str] = Field(default=None, description="错误信息")
    latency_ms: float = Field(..., description="延迟")


# ==================== 文件类型 ====================

class FileInfo(BaseModel):
    """文件信息"""
    file_id: str = Field(..., description="文件ID")
    filename: str = Field(..., description="文件名")
    content_type: str = Field(..., description="内容类型")
    size_bytes: int = Field(..., description="文件大小")
    checksum: str = Field(..., description="校验和")
    created_at: datetime = Field(default_factory=datetime.utcnow)


class FileUploadRequest(BaseModel):
    """文件上传请求"""
    filename: str = Field(..., description="文件名")
    content_type: str = Field(..., description="内容类型")
    size_bytes: int = Field(..., description="文件大小")


# ==================== 审计类型 ====================

class AuditLog(BaseModel):
    """审计日志"""
    log_id: str = Field(..., description="日志ID")
    event_type: str = Field(..., description="事件类型")
    user_id: str = Field(..., description="用户ID")
    operation: str = Field(..., description="操作")
    resource_type: str = Field(..., description="资源类型")
    resource_id: str = Field(..., description="资源ID")
    timestamp: datetime = Field(default_factory=datetime.utcnow)
    ip_address: Optional[str] = Field(default=None)
    details: Dict[str, Any] = Field(default_factory=dict)


# ==================== 指标类型 ====================

class Metric(BaseModel):
    """指标"""
    name: str = Field(..., description="指标名称")
    value: float = Field(..., description="指标值")
    unit: str = Field(..., description="单位")
    timestamp: datetime = Field(default_factory=datetime.utcnow)
    tags: Dict[str, str] = Field(default_factory=dict)


class MetricSeries(BaseModel):
    """指标序列"""
    metric_name: str = Field(..., description="指标名称")
    points: List[Metric] = Field(default_factory=list, description="数据点")
    aggregation: Optional[str] = Field(default=None, description="聚合方式")


# ==================== 权限类型 ====================

class Permission(BaseModel):
    """权限"""
    permission_id: str = Field(..., description="权限ID")
    name: str = Field(..., description="权限名称")
    description: str = Field(default="", description="权限描述")
    resource: str = Field(..., description="资源")
    action: str = Field(..., description="动作")


class Role(BaseModel):
    """角色"""
    role_id: str = Field(..., description="角色ID")
    name: str = Field(..., description="角色名称")
    permissions: List[Permission] = Field(default_factory=list)


class UserContext(BaseModel):
    """用户上下文"""
    user_id: str = Field(..., description="用户ID")
    tenant_id: str = Field(..., description="租户ID")
    roles: List[Role] = Field(default_factory=list)
    permissions: List[str] = Field(default_factory=list)
    session_id: Optional[str] = Field(default=None)