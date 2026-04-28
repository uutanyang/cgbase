"""LLM 提供商导出"""

from cgbase_ai.llm.config import LLMProvider, ProviderConfig, get_llm_settings
from cgbase_ai.llm.models import ChatRequest, ChatResponse

# OpenAI 兼容格式提供商
from cgbase_ai.llm.providers.openai_compat.provider import (
    OpenAICompatProvider,
    OpenAIProvider,
    DeepSeekProvider,
    MoonshotProvider,
    BaichuanProvider,
    MiniMaxProvider,
    LocalLLMProvider,
)

# 特殊格式提供商
from cgbase_ai.llm.providers.special.provider import (
    AnthropicProvider,
    WenxinProvider,
    GoogleProvider,
    AzureOpenAIProvider,
)

# 通义千问（保持原有实现）
from cgbase_ai.llm.providers.base import QwenProvider, GLMProvider

__all__ = [
    # 配置
    "LLMProvider",
    "ProviderConfig",
    "get_llm_settings",
    # 基类
    "OpenAICompatProvider",
    # OpenAI 兼容
    "OpenAIProvider",
    "DeepSeekProvider",
    "MoonshotProvider",
    "BaichuanProvider",
    "MiniMaxProvider",
    "LocalLLMProvider",
    # 特殊格式
    "AnthropicProvider",
    "WenxinProvider",
    "GoogleProvider",
    "AzureOpenAIProvider",
    # 原有
    "QwenProvider",
    "GLMProvider",
]


# Provider 注册表
PROVIDER_REGISTRY = {
    LLMProvider.OPENAI: OpenAIProvider,
    LLMProvider.DEEPSEEK: DeepSeekProvider,
    LLMProvider.MOONSHOT: MoonshotProvider,
    LLMProvider.BAICHUAN: BaichuanProvider,
    LLMProvider.MINIMAX: MiniMaxProvider,
    LLMProvider.LOCAL: LocalLLMProvider,
    LLMProvider.ANTHROPIC: AnthropicProvider,
    LLMProvider.WENXIN: WenxinProvider,
    LLMProvider.GOOGLE: GoogleProvider,
    LLMProvider.AZURE: AzureOpenAIProvider,
    LLMProvider.QWEN: QwenProvider,
    LLMProvider.GLM: GLMProvider,
}


def create_provider(
    provider: LLMProvider,
    config: ProviderConfig = None,
) -> OpenAICompatProvider:
    """创建 Provider 实例"""
    cls = PROVIDER_REGISTRY.get(provider)
    if cls is None:
        raise ValueError(f"未支持的提供商: {provider}")
    return cls(config)