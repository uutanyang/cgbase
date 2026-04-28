"""PY-09~12 大模型与智能交互数据模型"""

from datetime import datetime
from enum import Enum
from typing import Any, Dict, List, Optional, Union

from pydantic import BaseModel, Field


class LLMProvider(str, Enum):
    """大模型提供商"""

    # 国内模型
    QWEN = "qwen"           # 通义千问 (阿里云)
    DEEPSEEK = "deepseek"   # DeepSeek
    GLM = "glm"             # 智谱 GLM
    WENXIN = "wenxin"       # 文心一言 (百度)
    SPARK = "spark"         # 讯飞星火
    BAICHUAN = "baichuan"   # 百川
    MINIMAX = "minimax"     # MiniMax
    MOONSHOT = "moonshot"   # Moonshot (Kimi)
    DOUBAO = "doubao"       # 豆包 (字节)
    
    # 国际模型
    OPENAI = "openai"       # OpenAI (GPT-4)
    AZURE = "azure"         # Azure OpenAI
    ANTHROPIC = "anthropic" # Anthropic (Claude)
    GOOGLE = "google"       # Google (Gemini)
    COHERE = "cohere"       # Cohere
    
    # 本地部署
    LOCAL = "local"         # 本地 vLLM/Ollama
    TRITON = "triton"       # NVIDIA Triton


class MessageRole(str, Enum):
    """消息角色"""

    SYSTEM = "system"
    USER = "user"
    ASSISTANT = "assistant"
    FUNCTION = "function"
    TOOL = "tool"


class ChatMessage(BaseModel):
    """聊天消息"""

    role: MessageRole
    content: Union[str, List[Dict[str, Any]]]  # 支持多模态
    name: Optional[str] = None
    function_call: Optional[Dict[str, Any]] = None
    tool_calls: Optional[List[Dict[str, Any]]] = None
    tool_call_id: Optional[str] = None


class ToolDefinition(BaseModel):
    """工具定义 (Function Calling)"""

    type: str = "function"
    function: Dict[str, Any] = Field(
        ...,
        description="函数定义，包含 name, description, parameters",
    )


class ImageContent(BaseModel):
    """图片内容 (多模态)"""

    type: str = "image_url"
    image_url: Dict[str, str] = Field(
        ...,
        description="图片URL或base64",
    )


class AudioContent(BaseModel):
    """音频内容 (多模态)"""

    type: str = "input_audio"
    input_audio: Dict[str, str] = Field(
        ...,
        description="音频数据",
    )


class ChatRequest(BaseModel):
    """聊天请求"""

    messages: List[ChatMessage]
    model: Optional[str] = None
    provider: Optional[LLMProvider] = None
    temperature: float = Field(default=0.7, ge=0, le=2)
    max_tokens: int = Field(default=2000, ge=1)
    top_p: float = Field(default=1.0, ge=0, le=1)
    stream: bool = False
    tools: Optional[List[ToolDefinition]] = None
    tool_choice: Optional[str] = None  # auto, none, required, 或函数名
    response_format: Optional[Dict[str, str]] = None  # {"type": "json_object"}
    stop: Optional[List[str]] = None
    presence_penalty: float = Field(default=0, ge=-2, le=2)
    frequency_penalty: float = Field(default=0, ge=-2, le=2)
    user: Optional[str] = None  # 用户标识
    metadata: Optional[Dict[str, Any]] = None


class ChatResponse(BaseModel):
    """聊天响应"""

    request_id: str
    provider: LLMProvider
    model: str
    message: ChatMessage
    usage: Dict[str, int] = Field(default_factory=dict)
    latency_ms: float
    cost: Optional[float] = None  # API调用成本
    created_at: datetime = Field(default_factory=datetime.utcnow)
    finish_reason: Optional[str] = None


class StreamChunk(BaseModel):
    """流式输出块"""

    request_id: str
    content: str
    finish_reason: Optional[str] = None
    delta: Dict[str, Any] = Field(default_factory=dict)


class ModelConfig(BaseModel):
    """模型配置"""

    provider: LLMProvider
    model_name: str
    api_key: Optional[str] = None
    base_url: Optional[str] = None
    api_version: Optional[str] = None  # Azure API版本
    deployment_name: Optional[str] = None  # Azure deployment
    default_params: Dict[str, Any] = Field(default_factory=dict)
    supports_streaming: bool = True
    supports_tools: bool = True
    supports_vision: bool = False
    supports_audio: bool = False
    max_context_tokens: int = 4096
    cost_per_1k_tokens: Dict[str, float] = Field(default_factory=dict)  # prompt/completion


class ProviderStatus(BaseModel):
    """提供商状态"""

    provider: LLMProvider
    available: bool
    latency_ms: Optional[float] = None
    error: Optional[str] = None
    models: List[str] = Field(default_factory=list)
    last_check: datetime = Field(default_factory=datetime.utcnow)


class RateLimitConfig(BaseModel):
    """速率限制配置"""

    requests_per_minute: int = 60
    tokens_per_minute: int = 100000
    retry_attempts: int = 3
    retry_delay_ms: int = 1000
    timeout_ms: int = 60000


class CostTracker(BaseModel):
    """成本追踪"""

    provider: LLMProvider
    total_prompt_tokens: int = 0
    total_completion_tokens: int = 0
    total_cost: float = 0.0
    requests_count: int = 0
    period_start: datetime = Field(default_factory=datetime.utcnow)


class EmbeddingRequest(BaseModel):
    """向量嵌入请求"""

    input: Union[str, List[str]]
    model: Optional[str] = None
    encoding_format: str = "float"  # float, base64


class EmbeddingResponse(BaseModel):
    """向量嵌入响应"""

    request_id: str
    embeddings: List[List[float]]
    model: str
    usage: Dict[str, int]


class ModerationRequest(BaseModel):
    """内容审核请求"""

    input: Union[str, List[str]]
    model: Optional[str] = None


class ModerationResponse(BaseModel):
    """内容审核响应"""

    request_id: str
    results: List[Dict[str, Any]]
    flagged: bool


class ModelInfo(BaseModel):
    """模型信息"""

    model_id: str
    provider: LLMProvider
    display_name: str
    context_window: int
    max_output_tokens: int
    supports_vision: bool
    supports_tools: bool
    pricing: Dict[str, float] = Field(default_factory=dict)
    available: bool


class ModelListResponse(BaseModel):
    """模型列表响应"""

    provider: LLMProvider
    models: List[ModelInfo]
    default_model: Optional[str] = None