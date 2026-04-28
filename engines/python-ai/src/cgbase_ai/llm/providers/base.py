"""PY-09 多模态大模型统一接入"""

import asyncio
import uuid
from datetime import datetime
from typing import Any, Dict, List, Optional, Union

from loguru import logger

try:
    import httpx
    HTTPX_AVAILABLE = True
except ImportError:
    HTTPX_AVAILABLE = False

from cgbase_ai.config import get_settings
from cgbase_ai.llm.models import (
    ChatMessage,
    ChatRequest,
    ChatResponse,
    ChatResponse,
    LLMProvider,
    MessageRole,
    ModelConfig,
    StreamChunk,
    ToolDefinition,
)


class BaseLLMProvider:
    """LLM 提供商基类"""

    def __init__(self, config: ModelConfig):
        self.config = config

    async def chat(self, request: ChatRequest) -> ChatResponse:
        """聊天请求"""
        raise NotImplementedError

    async def stream_chat(self, request: ChatRequest) -> List[StreamChunk]:
        """流式聊天"""
        raise NotImplementedError


class QwenProvider(BaseLLMProvider):
    """
    PY-09-002: 通义千问 (Qwen) 接入
    """

    BASE_URL = "https://dashscope.aliyuncs.com/api/v1/services/aigc/text-generation/generation"

    def __init__(self, config: ModelConfig = None):
        if config is None:
            settings = get_settings()
            config = ModelConfig(
                provider=LLMProvider.QWEN,
                model_name="qwen-plus",
                api_key=settings.llm_api_key,
                base_url=settings.llm_base_url or self.BASE_URL,
            )
        super().__init__(config)
        logger.info(f"Qwen Provider 初始化: {config.model_name}")

    async def chat(self, request: ChatRequest) -> ChatResponse:
        """调用 Qwen API"""
        request_id = str(uuid.uuid4())
        start_time = datetime.utcnow()

        headers = {
            "Authorization": f"Bearer {self.config.api_key}",
            "Content-Type": "application/json",
        }

        # 构建 Qwen 格式请求
        payload = {
            "model": request.model or self.config.model_name,
            "input": {
                "messages": [msg.model_dump() for msg in request.messages],
            },
            "parameters": {
                "temperature": request.temperature,
                "max_tokens": request.max_tokens,
                "result_format": "message",
            },
        }

        # 添加工具调用
        if request.tools:
            payload["input"]["tools"] = [t.model_dump() for t in request.tools]
            if request.tool_choice:
                payload["parameters"]["tool_choice"] = request.tool_choice

        try:
            async with httpx.AsyncClient(timeout=60.0) as client:
                resp = await client.post(
                    self.config.base_url or self.BASE_URL,
                    headers=headers,
                    json=payload,
                )

                data = resp.json()

                # 解析响应
                output = data.get("output", {})
                choices = output.get("choices", [])

                if choices:
                    choice = choices[0]
                    message = ChatMessage(
                        role=MessageRole.ASSISTANT,
                        content=choice.get("message", {}).get("content", ""),
                    )

                    # 工具调用
                    if "tool_calls" in choice.get("message", {}):
                        message.tool_calls = choice["message"]["tool_calls"]

                else:
                    message = ChatMessage(
                        role=MessageRole.ASSISTANT,
                        content=output.get("text", ""),
                    )

                usage = data.get("usage", {})
                latency = (datetime.utcnow() - start_time).total_seconds() * 1000

                return ChatResponse(
                    request_id=request_id,
                    provider=LLMProvider.QWEN,
                    model=request.model or self.config.model_name,
                    message=message,
                    usage={
                        "prompt_tokens": usage.get("input_tokens", 0),
                        "completion_tokens": usage.get("output_tokens", 0),
                        "total_tokens": usage.get("total_tokens", 0),
                    },
                    latency_ms=latency,
                )

        except Exception as e:
            logger.error(f"Qwen API 调用失败: {e}")
            return ChatResponse(
                request_id=request_id,
                provider=LLMProvider.QWEN,
                model=self.config.model_name,
                message=ChatMessage(role=MessageRole.ASSISTANT, content=f"调用失败: {str(e)}"),
                usage={},
                latency_ms=(datetime.utcnow() - start_time).total_seconds() * 1000,
            )

    async def stream_chat(self, request: ChatRequest) -> List[StreamChunk]:
        """流式输出"""
        # TODO: 实现 SSE 流式调用
        return []


class DeepSeekProvider(BaseLLMProvider):
    """
    PY-09-003: DeepSeek 接入
    """

    BASE_URL = "https://api.deepseek.com/v1/chat/completions"

    def __init__(self, config: ModelConfig = None):
        if config is None:
            settings = get_settings()
            config = ModelConfig(
                provider=LLMProvider.DEEPSEEK,
                model_name="deepseek-chat",
                api_key=settings.llm_api_key,
                base_url=settings.llm_base_url or self.BASE_URL,
            )
        super().__init__(config)

    async def chat(self, request: ChatRequest) -> ChatResponse:
        """调用 DeepSeek API (OpenAI 兼容格式)"""
        request_id = str(uuid.uuid4())
        start_time = datetime.utcnow()

        headers = {
            "Authorization": f"Bearer {self.config.api_key}",
            "Content-Type": "application/json",
        }

        payload = {
            "model": request.model or self.config.model_name,
            "messages": [msg.model_dump() for msg in request.messages],
            "temperature": request.temperature,
            "max_tokens": request.max_tokens,
            "stream": False,
        }

        if request.tools:
            payload["tools"] = [t.model_dump() for t in request.tools]

        try:
            async with httpx.AsyncClient(timeout=60.0) as client:
                resp = await client.post(
                    self.config.base_url or self.BASE_URL,
                    headers=headers,
                    json=payload,
                )

                data = resp.json()
                choice = data.get("choices", [{}])[0]
                message_data = choice.get("message", {})

                message = ChatMessage(
                    role=MessageRole.ASSISTANT,
                    content=message_data.get("content", ""),
                    tool_calls=message_data.get("tool_calls"),
                )

                usage = data.get("usage", {})
                latency = (datetime.utcnow() - start_time).total_seconds() * 1000

                return ChatResponse(
                    request_id=request_id,
                    provider=LLMProvider.DEEPSEEK,
                    model=request.model or self.config.model_name,
                    message=message,
                    usage={
                        "prompt_tokens": usage.get("prompt_tokens", 0),
                        "completion_tokens": usage.get("completion_tokens", 0),
                        "total_tokens": usage.get("total_tokens", 0),
                    },
                    latency_ms=latency,
                )

        except Exception as e:
            logger.error(f"DeepSeek API 调用失败: {e}")
            return ChatResponse(
                request_id=request_id,
                provider=LLMProvider.DEEPSEEK,
                model=self.config.model_name,
                message=ChatMessage(role=MessageRole.ASSISTANT, content=f"调用失败: {str(e)}"),
                usage={},
                latency_ms=(datetime.utcnow() - start_time).total_seconds() * 1000,
            )


class GLMProvider(BaseLLMProvider):
    """
    PY-09-004: 智谱 GLM 接入
    """

    BASE_URL = "https://open.bigmodel.cn/api/paas/v4/chat/completions"

    def __init__(self, config: ModelConfig = None):
        if config is None:
            settings = get_settings()
            config = ModelConfig(
                provider=LLMProvider.GLM,
                model_name="glm-4",
                api_key=settings.llm_api_key,
                base_url=settings.llm_base_url or self.BASE_URL,
            )
        super().__init__(config)

    async def chat(self, request: ChatRequest) -> ChatResponse:
        """调用 GLM API"""
        request_id = str(uuid.uuid4())
        start_time = datetime.utcnow()

        headers = {
            "Authorization": f"Bearer {self.config.api_key}",
            "Content-Type": "application/json",
        }

        payload = {
            "model": request.model or self.config.model_name,
            "messages": [msg.model_dump() for msg in request.messages],
            "temperature": request.temperature,
            "max_tokens": request.max_tokens,
        }

        try:
            async with httpx.AsyncClient(timeout=60.0) as client:
                resp = await client.post(
                    self.config.base_url or self.BASE_URL,
                    headers=headers,
                    json=payload,
                )

                data = resp.json()
                choice = data.get("choices", [{}])[0]
                content = choice.get("content", "") or choice.get("message", {}).get("content", "")

                usage = data.get("usage", {})
                latency = (datetime.utcnow() - start_time).total_seconds() * 1000

                return ChatResponse(
                    request_id=request_id,
                    provider=LLMProvider.GLM,
                    model=request.model or self.config.model_name,
                    message=ChatMessage(role=MessageRole.ASSISTANT, content=content),
                    usage={
                        "prompt_tokens": usage.get("prompt_tokens", 0),
                        "completion_tokens": usage.get("completion_tokens", 0),
                        "total_tokens": usage.get("total_tokens", 0),
                    },
                    latency_ms=latency,
                )

        except Exception as e:
            logger.error(f"GLM API 调用失败: {e}")
            return ChatResponse(
                request_id=request_id,
                provider=LLMProvider.GLM,
                model=self.config.model_name,
                message=ChatMessage(role=MessageRole.ASSISTANT, content=f"调用失败: {str(e)}"),
                usage={},
                latency_ms=(datetime.utcnow() - start_time).total_seconds() * 1000,
            )


class LocalLLMProvider(BaseLLMProvider):
    """
    PY-09-005: 本地部署模型接入

    支持 vLLM, Ollama
    """

    def __init__(self, config: ModelConfig = None):
        if config is None:
            settings = get_settings()
            config = ModelConfig(
                provider=LLMProvider.LOCAL,
                model_name="local-model",
                base_url=settings.llm_base_url or "http://localhost:8000/v1",
            )
        super().__init__(config)

    async def chat(self, request: ChatRequest) -> ChatResponse:
        """调用本地模型 (OpenAI 兼容)"""
        request_id = str(uuid.uuid4())
        start_time = datetime.utcnow()

        headers = {"Content-Type": "application/json"}

        payload = {
            "model": request.model or self.config.model_name,
            "messages": [msg.model_dump() for msg in request.messages],
            "temperature": request.temperature,
            "max_tokens": request.max_tokens,
        }

        url = f"{self.config.base_url}/chat/completions"

        try:
            async with httpx.AsyncClient(timeout=120.0) as client:
                resp = await client.post(url, headers=headers, json=payload)

                data = resp.json()
                choice = data.get("choices", [{}])[0]
                message_data = choice.get("message", {})

                usage = data.get("usage", {})
                latency = (datetime.utcnow() - start_time).total_seconds() * 1000

                return ChatResponse(
                    request_id=request_id,
                    provider=LLMProvider.LOCAL,
                    model=request.model or self.config.model_name,
                    message=ChatMessage(
                        role=MessageRole.ASSISTANT,
                        content=message_data.get("content", ""),
                    ),
                    usage={
                        "prompt_tokens": usage.get("prompt_tokens", 0),
                        "completion_tokens": usage.get("completion_tokens", 0),
                        "total_tokens": usage.get("total_tokens", 0),
                    },
                    latency_ms=latency,
                )

        except Exception as e:
            logger.error(f"本地模型调用失败: {e}")
            return ChatResponse(
                request_id=request_id,
                provider=LLMProvider.LOCAL,
                model=self.config.model_name,
                message=ChatMessage(role=MessageRole.ASSISTANT, content=f"调用失败: {str(e)}"),
                usage={},
                latency_ms=(datetime.utcnow() - start_time).total_seconds() * 1000,
            )


class LLMGateway:
    """
    PY-09-006: 统一 API 网关

    屏蔽各模型提供商 API 差异
    """

    def __init__(self):
        self._providers: Dict[LLMProvider, BaseLLMProvider] = {}
        self._default_provider = LLMProvider.QWEN

        # 初始化提供商
        self._init_providers()

        logger.info("LLM Gateway 初始化完成")

    def _init_providers(self):
        """初始化所有提供商"""
        settings = get_settings()

        # 根据配置初始化
        provider = settings.llm_provider.lower()
        if provider == "qwen":
            self._providers[LLMProvider.QWEN] = QwenProvider()
            self._default_provider = LLMProvider.QWEN
        elif provider == "deepseek":
            self._providers[LLMProvider.DEEPSEEK] = DeepSeekProvider()
            self._default_provider = LLMProvider.DEEPSEEK
        elif provider == "glm":
            self._providers[LLMProvider.GLM] = GLMProvider()
            self._default_provider = LLMProvider.GLM
        elif provider == "local":
            self._providers[LLMProvider.LOCAL] = LocalLLMProvider()
            self._default_provider = LLMProvider.LOCAL
        else:
            # 默认初始化所有
            self._providers[LLMProvider.QWEN] = QwenProvider()
            self._providers[LLMProvider.DEEPSEEK] = DeepSeekProvider()
            self._providers[LLMProvider.GLM] = GLMProvider()
            self._providers[LLMProvider.LOCAL] = LocalLLMProvider()

    async def chat(
        self,
        request: ChatRequest,
        provider: Optional[LLMProvider] = None,
    ) -> ChatResponse:
        """
        PY-09-006: 统一聊天接口

        自动路由到指定或默认提供商
        """
        # 选择提供商
        selected_provider = provider or request.provider or self._default_provider

        if selected_provider not in self._providers:
            logger.warning(f"提供商 {selected_provider} 未初始化，使用默认")
            selected_provider = self._default_provider

        provider_instance = self._providers[selected_provider]

        # 调用
        return await provider_instance.chat(request)

    def get_provider(self, provider: LLMProvider) -> Optional[BaseLLMProvider]:
        """获取提供商实例"""
        return self._providers.get(provider)

    def list_providers(self) -> List[LLMProvider]:
        """列出可用提供商"""
        return list(self._providers.keys())

    def set_default_provider(self, provider: LLMProvider) -> None:
        """PY-09-007: 设置默认提供商"""
        if provider in self._providers:
            self._default_provider = provider
            logger.info(f"默认提供商切换为: {provider}")
        else:
            logger.warning(f"提供商 {provider} 不可用")