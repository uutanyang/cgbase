"""LLM 多提供商配置管理

支持：
1. 环境变量配置
2. 运行时动态切换
3. 多提供商同时配置
4. 配置热更新
"""

from enum import Enum
from typing import Dict, List, Optional

from pydantic import BaseModel, Field
from pydantic_settings import BaseSettings, SettingsConfigDict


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


class ProviderConfig(BaseModel):
    """单个提供商配置"""

    provider: LLMProvider
    api_key: Optional[str] = None
    base_url: Optional[str] = None
    default_model: str
    api_version: Optional[str] = None  # Azure API 版本
    deployment_name: Optional[str] = None  # Azure deployment

    # 模型能力
    supports_streaming: bool = True
    supports_tools: bool = True
    supports_vision: bool = False
    supports_audio: bool = False

    # 速率限制
    requests_per_minute: int = 60
    tokens_per_minute: int = 100000

    # 超时设置
    timeout_seconds: int = 60

    # 是否启用
    enabled: bool = True


# 各提供商默认配置
PROVIDER_DEFAULTS: Dict[LLMProvider, Dict] = {
    # 国内模型
    LLMProvider.QWEN: {
        "default_model": "qwen-plus",
        "base_url": "https://dashscope.aliyuncs.com/api/v1",
        "supports_vision": True,
    },
    LLMProvider.DEEPSEEK: {
        "default_model": "deepseek-chat",
        "base_url": "https://api.deepseek.com/v1",
        "supports_tools": True,
    },
    LLMProvider.GLM: {
        "default_model": "glm-4",
        "base_url": "https://open.bigmodel.cn/api/paas/v4",
        "supports_vision": True,
    },
    LLMProvider.WENXIN: {
        "default_model": "ernie-4.0-8k",
        "base_url": "https://aip.baidubce.com/rpc/2.0/ai_custom/v1/wenxinworkshop/chat",
        "supports_tools": True,
    },
    LLMProvider.SPARK: {
        "default_model": "spark-v3.5",
        "base_url": "wss://spark-api.xf-yun.com/v3.5/chat",
        "supports_tools": True,
    },
    LLMProvider.BAICHUAN: {
        "default_model": "Baichuan2-Turbo",
        "base_url": "https://api.baichuan-ai.com/v1",
        "supports_tools": True,
    },
    LLMProvider.MINIMAX: {
        "default_model": "abab5.5-chat",
        "base_url": "https://api.minimax.chat/v1",
        "supports_tools": True,
    },
    LLMProvider.MOONSHOT: {
        "default_model": "moonshot-v1-8k",
        "base_url": "https://api.moonshot.cn/v1",
    },
    LLMProvider.DOUBAO: {
        "default_model": "doubao-pro-4k",
        "base_url": "https://ark.cn-beijing.volces.com/api/v3",
        "supports_tools": True,
    },
    # 国际模型
    LLMProvider.OPENAI: {
        "default_model": "gpt-4o",
        "base_url": "https://api.openai.com/v1",
        "supports_vision": True,
        "supports_tools": True,
    },
    LLMProvider.AZURE: {
        "default_model": "gpt-4o",
        "supports_vision": True,
        "supports_tools": True,
    },
    LLMProvider.ANTHROPIC: {
        "default_model": "claude-3-opus-20240229",
        "base_url": "https://api.anthropic.com/v1",
        "supports_vision": True,
        "supports_tools": True,
    },
    LLMProvider.GOOGLE: {
        "default_model": "gemini-pro",
        "base_url": "https://generativelanguage.googleapis.com/v1",
        "supports_vision": True,
    },
    LLMProvider.COHERE: {
        "default_model": "command-r-plus",
        "base_url": "https://api.cohere.ai/v1",
        "supports_tools": True,
    },
    # 本地部署
    LLMProvider.LOCAL: {
        "default_model": "local-model",
        "base_url": "http://localhost:8000/v1",
        "supports_tools": True,
    },
    LLMProvider.TRITON: {
        "default_model": "triton-model",
        "base_url": "grpc://localhost:8001",
    },
}


class LLMSettings(BaseSettings):
    """LLM 配置（从环境变量加载）"""

    model_config = SettingsConfigDict(
        env_prefix="CGBASE_AI_",
        env_file=".env",
        env_file_encoding="utf-8",
        extra="ignore",
    )

    # 默认提供商
    llm_provider: str = "qwen"

    # 默认配置（兼容旧配置）
    llm_api_key: str = ""
    llm_base_url: str = ""

    # ===== 各提供商独立配置 =====
    # 国内模型
    qwen_api_key: Optional[str] = None
    qwen_base_url: Optional[str] = None
    qwen_model: str = "qwen-plus"

    deepseek_api_key: Optional[str] = None
    deepseek_base_url: Optional[str] = None
    deepseek_model: str = "deepseek-chat"

    glm_api_key: Optional[str] = None
    glm_base_url: Optional[str] = None
    glm_model: str = "glm-4"

    wenxin_api_key: Optional[str] = None
    wenxin_secret_key: Optional[str] = None  # 百度需要 secret_key
    wenxin_base_url: Optional[str] = None
    wenxin_model: str = "ernie-4.0-8k"

    spark_api_key: Optional[str] = None
    spark_api_secret: Optional[str] = None
    spark_app_id: Optional[str] = None
    spark_base_url: Optional[str] = None
    spark_model: str = "spark-v3.5"

    baichuan_api_key: Optional[str] = None
    baichuan_secret_key: Optional[str] = None
    baichuan_base_url: Optional[str] = None
    baichuan_model: str = "Baichuan2-Turbo"

    minimax_api_key: Optional[str] = None
    minimax_group_id: Optional[str] = None
    minimax_base_url: Optional[str] = None
    minimax_model: str = "abab5.5-chat"

    moonshot_api_key: Optional[str] = None
    moonshot_base_url: Optional[str] = None
    moonshot_model: str = "moonshot-v1-8k"

    doubao_api_key: Optional[str] = None
    doubao_endpoint_id: Optional[str] = None
    doubao_base_url: Optional[str] = None
    doubao_model: str = "doubao-pro-4k"

    # 国际模型
    openai_api_key: Optional[str] = None
    openai_base_url: Optional[str] = None
    openai_model: str = "gpt-4o"

    azure_api_key: Optional[str] = None
    azure_base_url: Optional[str] = None
    azure_api_version: str = "2024-02-15-preview"
    azure_deployment: Optional[str] = None
    azure_model: str = "gpt-4o"

    anthropic_api_key: Optional[str] = None
    anthropic_base_url: Optional[str] = None
    anthropic_model: str = "claude-3-opus-20240229"

    google_api_key: Optional[str] = None
    google_base_url: Optional[str] = None
    google_model: str = "gemini-pro"

    cohere_api_key: Optional[str] = None
    cohere_base_url: Optional[str] = None
    cohere_model: str = "command-r-plus"

    # 本地部署
    local_base_url: str = "http://localhost:8000/v1"
    local_model: str = "local-model"

    triton_url: str = "grpc://localhost:8001"
    triton_model: str = "triton-model"

    def get_provider_config(self, provider: LLMProvider) -> ProviderConfig:
        """获取指定提供商的配置"""
        defaults = PROVIDER_DEFAULTS.get(provider, {})

        # 根据提供商类型获取配置
        config_map = {
            LLMProvider.QWEN: {
                "api_key": self.qwen_api_key or self.llm_api_key,
                "base_url": self.qwen_base_url or self.llm_base_url or defaults.get("base_url"),
                "default_model": self.qwen_model or defaults.get("default_model"),
            },
            LLMProvider.DEEPSEEK: {
                "api_key": self.deepseek_api_key or self.llm_api_key,
                "base_url": self.deepseek_base_url or self.llm_base_url or defaults.get("base_url"),
                "default_model": self.deepseek_model or defaults.get("default_model"),
            },
            LLMProvider.GLM: {
                "api_key": self.glm_api_key or self.llm_api_key,
                "base_url": self.glm_base_url or self.llm_base_url or defaults.get("base_url"),
                "default_model": self.glm_model or defaults.get("default_model"),
            },
            LLMProvider.WENXIN: {
                "api_key": self.wenxin_api_key or self.llm_api_key,
                "base_url": self.wenxin_base_url or defaults.get("base_url"),
                "default_model": self.wenxin_model or defaults.get("default_model"),
            },
            LLMProvider.SPARK: {
                "api_key": self.spark_api_key or self.llm_api_key,
                "base_url": self.spark_base_url or defaults.get("base_url"),
                "default_model": self.spark_model or defaults.get("default_model"),
            },
            LLMProvider.BAICHUAN: {
                "api_key": self.baichuan_api_key or self.llm_api_key,
                "base_url": self.baichuan_base_url or defaults.get("base_url"),
                "default_model": self.baichuan_model or defaults.get("default_model"),
            },
            LLMProvider.MINIMAX: {
                "api_key": self.minimax_api_key or self.llm_api_key,
                "base_url": self.minimax_base_url or defaults.get("base_url"),
                "default_model": self.minimax_model or defaults.get("default_model"),
            },
            LLMProvider.MOONSHOT: {
                "api_key": self.moonshot_api_key or self.llm_api_key,
                "base_url": self.moonshot_base_url or defaults.get("base_url"),
                "default_model": self.moonshot_model or defaults.get("default_model"),
            },
            LLMProvider.DOUBAO: {
                "api_key": self.doubao_api_key or self.llm_api_key,
                "base_url": self.doubao_base_url or defaults.get("base_url"),
                "default_model": self.doubao_model or defaults.get("default_model"),
            },
            LLMProvider.OPENAI: {
                "api_key": self.openai_api_key or self.llm_api_key,
                "base_url": self.openai_base_url or defaults.get("base_url"),
                "default_model": self.openai_model or defaults.get("default_model"),
            },
            LLMProvider.AZURE: {
                "api_key": self.azure_api_key or self.llm_api_key,
                "base_url": self.azure_base_url,
                "default_model": self.azure_model or defaults.get("default_model"),
                "api_version": self.azure_api_version,
                "deployment_name": self.azure_deployment,
            },
            LLMProvider.ANTHROPIC: {
                "api_key": self.anthropic_api_key or self.llm_api_key,
                "base_url": self.anthropic_base_url or defaults.get("base_url"),
                "default_model": self.anthropic_model or defaults.get("default_model"),
            },
            LLMProvider.GOOGLE: {
                "api_key": self.google_api_key or self.llm_api_key,
                "base_url": self.google_base_url or defaults.get("base_url"),
                "default_model": self.google_model or defaults.get("default_model"),
            },
            LLMProvider.COHERE: {
                "api_key": self.cohere_api_key or self.llm_api_key,
                "base_url": self.cohere_base_url or defaults.get("base_url"),
                "default_model": self.cohere_model or defaults.get("default_model"),
            },
            LLMProvider.LOCAL: {
                "base_url": self.local_base_url or defaults.get("base_url"),
                "default_model": self.local_model or defaults.get("default_model"),
            },
            LLMProvider.TRITON: {
                "base_url": self.triton_url or defaults.get("base_url"),
                "default_model": self.triton_model or defaults.get("default_model"),
            },
        }

        config_data = config_map.get(provider, {})
        config_data["provider"] = provider

        # 合并默认配置
        for key, value in defaults.items():
            if key not in config_data or config_data.get(key) is None:
                config_data[key] = value

        return ProviderConfig(**config_data)

    def get_default_provider(self) -> LLMProvider:
        """获取默认提供商"""
        try:
            return LLMProvider(self.llm_provider.lower())
        except ValueError:
            return LLMProvider.QWEN


# 单例配置
_settings: Optional[LLMSettings] = None


def get_llm_settings() -> LLMSettings:
    """获取 LLM 配置单例"""
    global _settings
    if _settings is None:
        _settings = LLMSettings()
    return _settings


def reload_llm_settings() -> LLMSettings:
    """重新加载配置"""
    global _settings
    _settings = LLMSettings()
    return _settings