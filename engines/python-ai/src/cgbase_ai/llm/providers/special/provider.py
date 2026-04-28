"""非 OpenAI 兼容格式提供商实现

包含：Anthropic Claude、文心一言、讯飞星火等
"""

import uuid
from datetime import datetime
from typing import Any, Dict, List, Optional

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
    StreamChunk,
)


class AnthropicProvider:
    """
    Anthropic Claude 接入

    API 格式不同于 OpenAI，需要单独处理
    """

    provider_type = LLMProvider.ANTHROPIC

    def __init__(self, config: Optional[ProviderConfig] = None):
        settings = get_llm_settings()
        self.config = config or settings.get_provider_config(self.provider_type)
        self.api_key = self.config.api_key
        self.base_url = self.config.base_url or "https://api.anthropic.com"
        self.default_model = self.config.default_model
        logger.info(f"Anthropic Provider 初始化: {self.default_model}")

    async def chat(self, request: ChatRequest) -> ChatResponse:
        """调用 Claude API"""
        request_id = str(uuid.uuid4())
        start_time = datetime.utcnow()

        headers = {
            "x-api-key": self.api_key,
            "anthropic-version": "2023-06-01",
            "Content-Type": "application/json",
        }

        # Claude API 格式
        system_msg = ""
        messages = []

        for msg in request.messages:
            if msg.role == MessageRole.SYSTEM:
                system_msg = msg.content
            else:
                messages.append({
                    "role": msg.role.value,
                    "content": msg.content,
                })

        payload = {
            "model": request.model or self.default_model,
            "max_tokens": request.max_tokens,
            "messages": messages,
            "temperature": request.temperature,
        }

        if system_msg:
            payload["system"] = system_msg

        if request.tools and self.config.supports_tools:
            payload["tools"] = [self._convert_tool(t) for t in request.tools]

        url = f"{self.base_url}/messages"

        try:
            async with httpx.AsyncClient(timeout=self.config.timeout_seconds) as client:
                resp = await client.post(url, headers=headers, json=payload)

                if resp.status_code != 200:
                    return self._error_response(request_id, f"API错误 {resp.status_code}", start_time)

                data = resp.json()
                return self._parse_response(request_id, data, request.model or self.default_model, start_time)

        except Exception as e:
            logger.error(f"Anthropic API 调用失败: {e}")
            return self._error_response(request_id, str(e), start_time)

    def _convert_tool(self, tool) -> Dict[str, Any]:
        """转换工具定义为 Claude 格式"""
        func = tool.function
        return {
            "name": func.get("name"),
            "description": func.get("description", ""),
            "input_schema": func.get("parameters", {}),
        }

    def _parse_response(
        self,
        request_id: str,
        data: Dict[str, Any],
        model: str,
        start_time: datetime,
    ) -> ChatResponse:
        """解析 Claude 响应"""
        content_blocks = data.get("content", [])
        text_content = ""
        tool_calls = []

        for block in content_blocks:
            if block.get("type") == "text":
                text_content = block.get("text", "")
            elif block.get("type") == "tool_use":
                tool_calls.append({
                    "id": block.get("id"),
                    "type": "tool_use",
                    "function": {
                        "name": block.get("name"),
                        "arguments": block.get("input"),
                    },
                })

        message = ChatMessage(
            role=MessageRole.ASSISTANT,
            content=text_content,
            tool_calls=tool_calls if tool_calls else None,
        )

        usage = data.get("usage", {})
        latency = (datetime.utcnow() - start_time).total_seconds() * 1000

        return ChatResponse(
            request_id=request_id,
            provider=self.provider_type,
            model=model,
            message=message,
            usage={
                "prompt_tokens": usage.get("input_tokens", 0),
                "completion_tokens": usage.get("output_tokens", 0),
                "total_tokens": usage.get("input_tokens", 0) + usage.get("output_tokens", 0),
            },
            latency_ms=latency,
            finish_reason=data.get("stop_reason"),
        )

    def _error_response(self, request_id: str, error: str, start_time: datetime) -> ChatResponse:
        """错误响应"""
        return ChatResponse(
            request_id=request_id,
            provider=self.provider_type,
            model=self.default_model,
            message=ChatMessage(role=MessageRole.ASSISTANT, content=f"调用失败: {error}"),
            usage={},
            latency_ms=(datetime.utcnow() - start_time).total_seconds() * 1000,
        )


class WenxinProvider:
    """
    百度文心一言接入

    需要 API Key + Secret Key
    """

    provider_type = LLMProvider.WENXIN

    def __init__(self, config: Optional[ProviderConfig] = None):
        settings = get_llm_settings()
        self.config = config or settings.get_provider_config(self.provider_type)
        self.api_key = self.config.api_key or settings.wenxin_api_key
        self.secret_key = settings.wenxin_secret_key
        self.base_url = self.config.base_url
        self.default_model = self.config.default_model
        logger.info(f"文心一言 Provider 初始化: {self.default_model}")

    async def _get_access_token(self) -> str:
        """获取百度 AccessToken"""
        url = "https://aip.baidubce.com/oauth/2.0/token"
        params = {
            "grant_type": "client_credentials",
            "client_id": self.api_key,
            "client_secret": self.secret_key,
        }

        async with httpx.AsyncClient(timeout=30) as client:
            resp = await client.post(url, params=params)
            data = resp.json()
            return data.get("access_token")

    async def chat(self, request: ChatRequest) -> ChatResponse:
        """调用文心一言 API"""
        request_id = str(uuid.uuid4())
        start_time = datetime.utcnow()

        try:
            access_token = await self._get_access_token()

            # 文心 API 格式
            messages = []
            for msg in request.messages:
                messages.append({
                    "role": msg.role.value,
                    "content": msg.content,
                })

            payload = {
                "messages": messages,
                "temperature": request.temperature,
                "max_output_tokens": request.max_tokens,
            }

            # 根据模型选择 endpoint
            model = request.model or self.default_model
            endpoint = self._get_endpoint(model)

            url = f"{self.base_url}/{endpoint}?access_token={access_token}"

            async with httpx.AsyncClient(timeout=self.config.timeout_seconds) as client:
                resp = await client.post(url, json=payload)

                if resp.status_code != 200:
                    return self._error_response(request_id, f"API错误 {resp.status_code}", start_time)

                data = resp.json()
                return self._parse_response(request_id, data, model, start_time)

        except Exception as e:
            logger.error(f"文心一言 API 调用失败: {e}")
            return self._error_response(request_id, str(e), start_time)

    def _get_endpoint(self, model: str) -> str:
        """获取模型 endpoint"""
        endpoint_map = {
            "ernie-4.0-8k": "completions_pro",
            "ernie-3.5-8k": "completions",
            "ernie-bot-4": "completions_pro",
        }
        return endpoint_map.get(model, "completions_pro")

    def _parse_response(
        self,
        request_id: str,
        data: Dict[str, Any],
        model: str,
        start_time: datetime,
    ) -> ChatResponse:
        """解析文心响应"""
        result = data.get("result", "")
        usage = data.get("usage", {})

        return ChatResponse(
            request_id=request_id,
            provider=self.provider_type,
            model=model,
            message=ChatMessage(role=MessageRole.ASSISTANT, content=result),
            usage={
                "prompt_tokens": usage.get("prompt_tokens", 0),
                "completion_tokens": usage.get("completion_tokens", 0),
                "total_tokens": usage.get("total_tokens", 0),
            },
            latency_ms=(datetime.utcnow() - start_time).total_seconds() * 1000,
        )

    def _error_response(self, request_id: str, error: str, start_time: datetime) -> ChatResponse:
        """错误响应"""
        return ChatResponse(
            request_id=request_id,
            provider=self.provider_type,
            model=self.default_model,
            message=ChatMessage(role=MessageRole.ASSISTANT, content=f"调用失败: {error}"),
            usage={},
            latency_ms=(datetime.utcnow() - start_time).total_seconds() * 1000,
        )


class GoogleProvider:
    """
    Google Gemini 接入
    """

    provider_type = LLMProvider.GOOGLE

    def __init__(self, config: Optional[ProviderConfig] = None):
        settings = get_llm_settings()
        self.config = config or settings.get_provider_config(self.provider_type)
        self.api_key = self.config.api_key
        self.base_url = self.config.base_url or "https://generativelanguage.googleapis.com/v1"
        self.default_model = self.config.default_model
        logger.info(f"Google Gemini Provider 初始化: {self.default_model}")

    async def chat(self, request: ChatRequest) -> ChatResponse:
        """调用 Gemini API"""
        request_id = str(uuid.uuid4())
        start_time = datetime.utcnow()

        # Gemini API 格式
        contents = []
        for msg in request.messages:
            role = "user" if msg.role == MessageRole.USER else "model"
            contents.append({
                "role": role,
                "parts": [{"text": msg.content}],
            })

        payload = {
            "contents": contents,
            "generationConfig": {
                "temperature": request.temperature,
                "maxOutputTokens": request.max_tokens,
                "topP": request.top_p,
            },
        }

        model = request.model or self.default_model
        url = f"{self.base_url}/models/{model}:generateContent?key={self.api_key}"

        try:
            async with httpx.AsyncClient(timeout=self.config.timeout_seconds) as client:
                resp = await client.post(url, json=payload)

                if resp.status_code != 200:
                    return self._error_response(request_id, f"API错误 {resp.status_code}", start_time)

                data = resp.json()
                return self._parse_response(request_id, data, model, start_time)

        except Exception as e:
            logger.error(f"Gemini API 调用失败: {e}")
            return self._error_response(request_id, str(e), start_time)

    def _parse_response(
        self,
        request_id: str,
        data: Dict[str, Any],
        model: str,
        start_time: datetime,
    ) -> ChatResponse:
        """解析 Gemini 响应"""
        candidates = data.get("candidates", [])
        if candidates:
            parts = candidates[0].get("content", {}).get("parts", [])
            text = "".join([p.get("text", "") for p in parts])
        else:
            text = ""

        usage = data.get("usageMetadata", {})

        return ChatResponse(
            request_id=request_id,
            provider=self.provider_type,
            model=model,
            message=ChatMessage(role=MessageRole.ASSISTANT, content=text),
            usage={
                "prompt_tokens": usage.get("promptTokenCount", 0),
                "completion_tokens": usage.get("candidatesTokenCount", 0),
                "total_tokens": usage.get("totalTokenCount", 0),
            },
            latency_ms=(datetime.utcnow() - start_time).total_seconds() * 1000,
        )

    def _error_response(self, request_id: str, error: str, start_time: datetime) -> ChatResponse:
        """错误响应"""
        return ChatResponse(
            request_id=request_id,
            provider=self.provider_type,
            model=self.default_model,
            message=ChatMessage(role=MessageRole.ASSISTANT, content=f"调用失败: {error}"),
            usage={},
            latency_ms=(datetime.utcnow() - start_time).total_seconds() * 1000,
        )


class AzureOpenAIProvider:
    """
    Azure OpenAI 接入

    需要 endpoint + deployment_name + api_version
    """

    provider_type = LLMProvider.AZURE

    def __init__(self, config: Optional[ProviderConfig] = None):
        settings = get_llm_settings()
        self.config = config or settings.get_provider_config(self.provider_type)
        self.api_key = self.config.api_key
        self.base_url = self.config.base_url
        self.api_version = self.config.api_version or "2024-02-15-preview"
        self.deployment_name = self.config.deployment_name or self.config.default_model
        self.default_model = self.config.default_model
        logger.info(f"Azure OpenAI Provider 初始化: {self.deployment_name}")

    async def chat(self, request: ChatRequest) -> ChatResponse:
        """调用 Azure OpenAI API"""
        request_id = str(uuid.uuid4())
        start_time = datetime.utcnow()

        headers = {
            "api-key": self.api_key,
            "Content-Type": "application/json",
        }

        payload = {
            "messages": [{"role": msg.role.value, "content": msg.content} for msg in request.messages],
            "temperature": request.temperature,
            "max_tokens": request.max_tokens,
        }

        deployment = request.model or self.deployment_name
        url = f"{self.base_url}/openai/deployments/{deployment}/chat/completions?api-version={self.api_version}"

        try:
            async with httpx.AsyncClient(timeout=self.config.timeout_seconds) as client:
                resp = await client.post(url, headers=headers, json=payload)

                if resp.status_code != 200:
                    return self._error_response(request_id, f"API错误 {resp.status_code}", start_time)

                data = resp.json()
                return self._parse_response(request_id, data, deployment, start_time)

        except Exception as e:
            logger.error(f"Azure OpenAI API 调用失败: {e}")
            return self._error_response(request_id, str(e), start_time)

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
            message_data = choices[0].get("message", {})
            message = ChatMessage(
                role=MessageRole.ASSISTANT,
                content=message_data.get("content", ""),
            )
        else:
            message = ChatMessage(role=MessageRole.ASSISTANT, content="")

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
        )

    def _error_response(self, request_id: str, error: str, start_time: datetime) -> ChatResponse:
        """错误响应"""
        return ChatResponse(
            request_id=request_id,
            provider=self.provider_type,
            model=self.default_model,
            message=ChatMessage(role=MessageRole.ASSISTANT, content=f"调用失败: {error}"),
            usage={},
            latency_ms=(datetime.utcnow() - start_time).total_seconds() * 1000,
        )