"""PY-02 GPU 资源池化数据模型"""

from datetime import datetime
from enum import Enum
from typing import Any, Dict, List, Optional

from pydantic import BaseModel, Field


class ModelFormat(str, Enum):
    """模型格式"""

    PYTORCH = "pytorch"
    ONNX = "onnx"
    TENSORRT = "tensorrt"
    TORCHSCRIPT = "torchscript"


class ModelStatus(str, Enum):
    """模型状态"""

    READY = "ready"
    LOADING = "loading"
    UNLOADING = "unloading"
    ERROR = "error"
    NOT_FOUND = "not_found"


class GPUDevice(BaseModel):
    """GPU 设备信息"""

    device_id: int
    name: str
    memory_total: int  # MB
    memory_used: int  # MB
    memory_free: int  # MB
    utilization: float  # 0-100
    temperature: float  # 摄氏度


class ModelConfig(BaseModel):
    """模型配置"""

    model_name: str = Field(..., description="模型名称")
    model_version: str = Field(default="1", description="模型版本")
    format: ModelFormat = Field(..., description="模型格式")
    max_batch_size: int = Field(default=32, description="最大批次大小")
    input_names: List[str] = Field(default_factory=list, description="输入名称")
    output_names: List[str] = Field(default_factory=list, description="输出名称")
    dynamic_batching: bool = Field(default=True, description="动态批次")
    preferred_batch_size: List[int] = Field(default_factory=lambda: [4, 8, 16], description="偏好批次")
    max_queue_delay_ms: int = Field(default=100, description="最大队列延迟")
    instance_count: int = Field(default=1, description="实例数")
    gpu_device_ids: List[int] = Field(default_factory=lambda: [0], description="GPU 设备 ID")
    memory_limit_mb: Optional[int] = Field(default=None, description="内存限制")


class ModelMeta(BaseModel):
    """模型元数据"""

    model_id: str
    model_name: str
    model_version: str
    format: ModelFormat
    status: ModelStatus
    config: ModelConfig
    file_path: str = Field(default="", description="模型文件路径")
    checksum: str = Field(default="", description="文件校验和")
    created_at: datetime = Field(default_factory=datetime.utcnow)
    updated_at: datetime = Field(default_factory=datetime.utcnow)
    loaded_at: Optional[datetime] = Field(default=None, description="加载时间")
    load_duration_ms: Optional[float] = Field(default=None, description="加载耗时")


class ModelLoadRequest(BaseModel):
    """模型加载请求"""

    model_name: str
    model_version: str = "1"
    format: ModelFormat
    file_path: str
    config: Optional[ModelConfig] = None


class ModelUnloadRequest(BaseModel):
    """模型卸载请求"""

    model_name: str
    model_version: str = "1"


class InferenceRequest(BaseModel):
    """推理请求"""

    model_name: str
    model_version: str = ""
    inputs: Dict[str, Any] = Field(default_factory=dict)
    parameters: Dict[str, Any] = Field(default_factory=dict)
    timeout_ms: int = 5000


class InferenceResponse(BaseModel):
    """推理响应"""

    request_id: str
    model_name: str
    model_version: str
    outputs: Dict[str, Any] = Field(default_factory=dict)
    latency_ms: float
    status: str
    error: Optional[str] = None


class ModelStats(BaseModel):
    """模型统计"""

    model_name: str
    model_version: str
    total_requests: int = 0
    success_requests: int = 0
    failed_requests: int = 0
    avg_latency_ms: float = 0.0
    p50_latency_ms: float = 0.0
    p95_latency_ms: float = 0.0
    p99_latency_ms: float = 0.0
    queue_length: int = 0
    batch_size_avg: float = 0.0
    gpu_memory_used_mb: float = 0.0
    gpu_utilization: float = 0.0


class GPUPoolConfig(BaseModel):
    """GPU 池配置"""

    devices: List[GPUDevice] = Field(default_factory=list)
    total_memory_mb: int = 0
    reserved_memory_mb: int = 1000  # 预留内存
    max_models_per_device: int = 5
    load_balance_strategy: str = "memory_first"  # memory_first, utilization_first