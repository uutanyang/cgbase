"""OpenAI 兼容接口提供商

适用于 OpenAI、Azure、Moonshot、本地模型等
"""

from cgbase_ai.llm.providers.base import BaseLLMProvider
from cgbase_ai.llm.models import (
    ChatRequest, ChatResponse, ChatMessage, MessageRole, 
    LLMProvider, ModelConfig, StreamChunk,
)

__all__ = ["OpenAIProvider", "AzureProvider", "LocalProvider", "MoonshotProvider"]