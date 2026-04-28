"""PY-01 算法服务总线数据模型"""

from datetime import datetime
from enum import Enum
from typing import Any, Dict, List, Optional

from pydantic import BaseModel, Field


class AlgorithmStatus(str, Enum):
    """算法状态"""

    ACTIVE = "active"
    INACTIVE = "inactive"
    DEPRECATED = "deprecated"


class TrafficStrategy(str, Enum):
    """流量分流策略"""

    ROUND_ROBIN = "round_robin"
    WEIGHTED = "weighted"
    STICKY = "sticky"
    A_B_TEST = "a_b_test"
    CANARY = "canary"


class AlgorithmMeta(BaseModel):
    """算法元数据"""

    algo_id: str = Field(..., description="算法唯一标识")
    name: str = Field(..., description="算法名称")
    description: str = Field(default="", description="算法描述")
    version: str = Field(default="1.0.0", description="算法版本")
    status: AlgorithmStatus = Field(default=AlgorithmStatus.ACTIVE, description="算法状态")
    tags: List[str] = Field(default_factory=list, description="标签列表")
    input_schema: Dict[str, Any] = Field(default_factory=dict, description="输入参数 Schema")
    output_schema: Dict[str, Any] = Field(default_factory=dict, description="输出参数 Schema")
    timeout: int = Field(default=30, description="超时时间(秒)")
    max_concurrent: int = Field(default=10, description="最大并发数")
    created_at: datetime = Field(default_factory=datetime.utcnow, description="创建时间")
    updated_at: datetime = Field(default_factory=datetime.utcnow, description="更新时间")

    class Config:
        use_enum_values = True


class AlgorithmVersion(BaseModel):
    """算法版本"""

    algo_id: str
    version: str
    status: AlgorithmStatus
    weight: int = Field(default=100, ge=0, le=100, description="流量权重")
    canary_percent: int = Field(default=0, ge=0, le=100, description="灰度百分比")
    metadata: Dict[str, Any] = Field(default_factory=dict)
    created_at: datetime = Field(default_factory=datetime.utcnow)


class AlgorithmEndpoint(BaseModel):
    """算法服务端点"""

    endpoint_id: str
    algo_id: str
    version: str
    url: str = Field(..., description="服务 URL")
    health_url: str = Field(default="", description="健康检查 URL")
    weight: int = Field(default=100, description="权重")
    is_healthy: bool = Field(default=True, description="是否健康")
    last_check: datetime = Field(default_factory=datetime.utcnow)


class TrafficConfig(BaseModel):
    """流量配置"""

    algo_id: str
    strategy: TrafficStrategy = TrafficStrategy.ROUND_ROBIN
    versions: List[AlgorithmVersion] = Field(default_factory=list)
    sticky_key: str = Field(default="user_id", description="Sticky 会话键")
    rules: List[Dict[str, Any]] = Field(default_factory=list, description="分流规则")


class AlgoRequest(BaseModel):
    """算法请求"""

    algo_id: str = Field(..., description="算法 ID")
    version: Optional[str] = Field(default=None, description="指定版本，为空则自动路由")
    params: Dict[str, Any] = Field(default_factory=dict, description="请求参数")
    metadata: Dict[str, Any] = Field(default_factory=dict, description="请求元数据")
    timeout: Optional[int] = Field(default=None, description="超时时间")

    class Config:
        json_schema_extra = {
            "example": {
                "algo_id": "carbon_calculate",
                "version": "1.0.0",
                "params": {"energy_type": "electricity", "consumption": 1000},
                "metadata": {"user_id": "user_123"},
            }
        }


class AlgoResponse(BaseModel):
    """算法响应"""

    request_id: str = Field(..., description="请求 ID")
    algo_id: str
    version: str
    status: str = Field(default="success", description="执行状态: success, failed, timeout")
    result: Dict[str, Any] = Field(default_factory=dict, description="执行结果")
    error: Optional[str] = Field(default=None, description="错误信息")
    latency_ms: float = Field(..., description="耗时(毫秒)")
    timestamp: datetime = Field(default_factory=datetime.utcnow)


class AlgoRegisterRequest(BaseModel):
    """算法注册请求"""

    algo_id: str
    name: str
    description: str = ""
    version: str = "1.0.0"
    endpoint_url: str
    input_schema: Dict[str, Any] = Field(default_factory=dict)
    output_schema: Dict[str, Any] = Field(default_factory=dict)
    tags: List[str] = Field(default_factory=list)
    timeout: int = 30
    max_concurrent: int = 10


class TrafficRuleRequest(BaseModel):
    """流量规则请求"""

    algo_id: str
    strategy: TrafficStrategy
    versions: List[Dict[str, Any]] = Field(default_factory=list)
    sticky_key: str = "user_id"
    rules: List[Dict[str, Any]] = Field(default_factory=list)