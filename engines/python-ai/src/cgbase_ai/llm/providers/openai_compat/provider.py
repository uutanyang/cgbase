"""OpenAI 兼容格式提供商基类

适用于：OpenAI、DeepSeek、Moonshot、百川、MiniMax、本地 vLLM 等
"""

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

from cgbase_ai.llm.config import (
    LLMProvider,
    LLMSettings,
    ProviderConfig,
    get_llm_settings,
)
from cgbase_ai.llm.models import (
    ChatMessage,
    ChatRequest,
    ChatResponse,
    MessageRole,
    ModelConfig,
    StreamChunk,
)


class OpenAICompatProvider:
    """
    OpenAI 兼容格式提供商基类

    支持 OpenAI API 格式的所有模型：
    - OpenAI GPT-4
    - DeepSeek
    - Moonshot (Kimi)
    - 百川
    - MiniMax
    - 本地 vLLM/Ollama
    """

    provider_type: LLMProvider

    def __init__(self, config: Optional[ProviderConfig] = None):
        settings = get_llm_settings()
        self.config = config or settings.get_provider_config(self.provider_type)
        self.api_key = self.config.api_key
        self.base_url = self.config.base_url
        self.default_model = self.config.default_model
        logger.info(f"{self.provider_type.value} Provider 初始化: {self.default_model}")

    async def chat(self, request: ChatRequest) -> ChatResponse:
        """调用 OpenAI 兼容 API"""
        request_id = str(uuid.uuid4())
        start_time = datetime.utcnow()

        headers = {
            "Authorization": f"Bearer {self.api_key}",
            "Content-Type": "application/json",
        }

        # 构建请求体
        payload = self._build_payload(request)

        url = f"{self.base_url}/chat/completions"

        try:
            async with httpx.AsyncClient(timeout=self.config.timeout_seconds) as client:
                resp = await client.post(url, headers=headers, json=payload)

                if resp.status_code != 200:
                    error_msg = resp.text
                    logger.error(f"{self.provider_type.value} API 错误: {resp.status_code} - {error_msg}")
                    return self._error_response(request_id, f"API错误 {resp.status_code}: {error_msg}", start_time)

                data = resp.json()
                return self._parse_response(request_id, data, request.model or self.default_model, start_time)

        except httpx.TimeoutException:
            logger.error(f"{self.provider_type.value} API 超时")
            return self._error_response(request_id, "请求超时", start_time)
        except Exception as e:
            logger.error(f"{self.provider_type.value} API 调用失败: {e}")
            return self._error_response(request_id, str(e), start_time)

    async def stream_chat(self, request: ChatRequest) -> List[StreamChunk]:
        """流式输出"""
        request_id = str(uuid.uuid4())

        headers = {
            "Authorization": f"Bearer {self.api_key}",
            "Content-Type": "application/json",
        }

        payload = self._build_payload(request)
        payload["stream"] = True

        url = f"{self.base_url}/chat/completions"

        chunks = []
        try:
            async with httpx.AsyncClient(timeout=self.config.timeout_seconds) as client:
                async with client.stream("POST", url, headers=headers, json=payload) as resp:
                    for line in resp.aiter_lines():
                        if line.startswith("data: "):
                            data_str = line[6:]
                            if data_str == "[DONE]":
                                chunks.append(StreamChunk(
                                    request_id=request_id,
                                    content="",
                                    finish_reason="stop",
                                ))
                                break
                            try:
                                import json
                                data = json.loads(data_str)
                                delta = data.get("choices", [{}])[0].get("delta", {})
                                content = delta.get("content", "")
                                finish_reason = data.get("choices", [{}])[0].get("finish_reason")

                                if content:
                                    chunks.append(StreamChunk(
                                        request_id=request_id,
                                        content=content,
                                        finish_reason=finish_reason,
                                    ))
                            except json.JSONDecodeError:
                                continue

        except Exception as e:
            logger.error(f"{self.provider_type.value} 流式输出失败: {e}")

        return chunks

    def _build_payload(self, request: ChatRequest) -> Dict[str, Any]:
        """构建请求体"""
        payload = {
            "model": request.model or self.default_model,
            "messages": [self._convert_message(msg) for msg in request.messages],
            "temperature": request.temperature,
            "max_tokens": request.max_tokens,
            "top_p": request.top_p,
            "stream": False,
        }

        if request.tools and self.config.supports_tools:
            payload["tools"] = [t.model_dump() for t in request.tools]
            if request.tool_choice:
                payload["tool_choice"] = request.tool_choice

        if request.response_format:
            payload["response_format"] = request.response_format

        if request.stop:
            payload["stop"] = request.stop

        if request.presence_penalty:
            payload["presence_penalty"] = request.presence_penalty

        if request.frequency_penalty:
            payload["frequency_penalty"] = request.frequency_penalty

        return payload

    def _convert_message(self, msg: ChatMessage) -> Dict[str, Any]:
        """转换消息格式"""
        result = {
            "role": msg.role.value,
            "content": msg.content,
        }
        if msg.name:
            result["name"] = msg.name
        if msg.tool_calls:
            result["tool_calls"] = msg.tool_calls
        if msg.tool_call_id:
            result["tool_call_id"] = msg.tool_call_id
        return result

    def _parse_response(
        self,
        request_id: str,
        data: Dict[str, Any],
        model: str,
        start_time: datetime,
    ) -> ChatResponse:
        """解析响应"""
        choices = data.get("choices", [])
        if choices:
            choice = choices[0]
            message_data = choice.get("message", {})
            message = ChatMessage(
                role=MessageRole.ASSISTANT,
                content=message_data.get("content", ""),
                tool_calls=message_data.get("tool_calls"),
            )
            finish_reason = choice.get("finish_reason")
        else:
            message = ChatMessage(role=MessageRole.ASSISTANT, content="")
            finish_reason = None

        usage = data.get("usage", {})
        latency = (datetime.utcnow() - start_time).total_seconds() * 1000

        return ChatResponse(
            request_id=request_id,
            provider=self.provider_type,
            model=model,
            message=message,
            usage={
                "prompt_tokens": usage.get("prompt_tokens", 0),
                "completion_tokens": usage.get("completion_tokens", 0),
                "total_tokens": usage.get("total_tokens", 0),
            },
            latency_ms=latency,
            finish_reason=finish_reason,
        )

    def _error_response(
        self,
        request_id: str,
        error: str,
        start_time: datetime,
    ) -> ChatResponse:
        """错误响应"""
        return ChatResponse(
            request_id=request_id,
            provider=self.provider_type,
            model=self.default_model,
            message=ChatMessage(role=MessageRole.ASSISTANT, content=f"调用失败: {error}"),
            usage={},
            latency_ms=(datetime.utcnow() - start_time).total_seconds() * 1000,
        )


class OpenAIProvider(OpenAICompatProvider):
    """OpenAI GPT-4 接入"""

    provider_type = LLMProvider.OPENAI


class DeepSeekProvider(OpenAICompatProvider):
    """DeepSeek 接入"""

    provider_type = LLMProvider.DEEPSEEK


class MoonshotProvider(OpenAICompatProvider):
    """Moonshot (Kimi) 接入"""

    provider_type = LLMProvider.MOONSHOT


class BaichuanProvider(OpenAICompatProvider):
    """百川接入"""

    provider_type = LLMProvider.BAICHUAN


class MiniMaxProvider(OpenAICompatProvider):
    """MiniMax 接入"""

    provider_type = LLMProvider.MINIMAX


class LocalLLMProvider(OpenAICompatProvider):
    """本地模型接入 (vLLM/Ollama)"""

    provider_type = LLMProvider.LOCAL

    def __init__(self, config: Optional[ProviderConfig] = None):
        super().__init__(config)
        # 本地模型可能不需要 API Key
        if not self.api_key:
            self.api_key = "none"  # 占位符