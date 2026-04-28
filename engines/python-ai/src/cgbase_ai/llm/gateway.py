"""PY-09-006 统一 LLM 网关

支持：
1. 动态加载所有提供商
2. 运行时切换默认提供商
3. 多提供商并发测试
4. 健康检查
"""

import asyncio
from datetime import datetime
from typing import Dict, List, Optional

from loguru import logger

from cgbase_ai.llm.config import (
    LLMProvider,
    LLMSettings,
    ProviderConfig,
    get_llm_settings,
    reload_llm_settings,
)
from cgbase_ai.llm.models import (
    ChatRequest,
    ChatResponse,
    ChatMessage,
    MessageRole,
    ProviderStatus,
)
from cgbase_ai.llm.providers import (
    PROVIDER_REGISTRY,
    create_provider,
)


class LLMGateway:
    """
    统一 LLM 网关

    屏蔽各模型提供商 API 差异，支持动态切换
    """

    _instance: Optional[LLMGateway] = None

    def __new__(cls):
        """单例模式"""
        if cls._instance is None:
            cls._instance = super().__new__(cls)
            cls._instance._initialized = False
        return cls._instance

    def __init__(self):
        if self._initialized:
            return

        self._providers: Dict[LLMProvider, any] = {}
        self._configs: Dict[LLMProvider, ProviderConfig] = {}
        self._default_provider: LLMProvider = LLMProvider.QWEN
        self._enabled_providers: List[LLMProvider] = []

        # 初始化
        self._init_from_settings()

        self._initialized = True
        logger.info(f"LLM Gateway 初始化完成，默认提供商: {self._default_provider}")

    def _init_from_settings(self):
        """从配置初始化"""
        settings = get_llm_settings()

        # 获取默认提供商
        self._default_provider = settings.get_default_provider()

        # 初始化所有已配置的提供商
        for provider in PROVIDER_REGISTRY.keys():
            config = settings.get_provider_config(provider)

            # 检查是否有有效配置
            if self._is_config_valid(provider, config, settings):
                try:
                    instance = create_provider(provider, config)
                    self._providers[provider] = instance
                    self._configs[provider] = config
                    self._enabled_providers.append(provider)
                    logger.info(f"✓ {provider.value} 提供商已加载")
                except Exception as e:
                    logger.warning(f"✗ {provider.value} 提供商加载失败: {e}")

    def _is_config_valid(
        self,
        provider: LLMProvider,
        config: ProviderConfig,
        settings: LLMSettings,
    ) -> bool:
        """检查配置是否有效"""
        # 本地模型和 Triton 不需要 API Key
        if provider in [LLMProvider.LOCAL, LLMProvider.TRITON]:
            return bool(config.base_url)

        # 其他提供商需要 API Key
        return bool(config.api_key) or bool(settings.llm_api_key)

    async def chat(
        self,
        request: ChatRequest,
        provider: Optional[LLMProvider] = None,
    ) -> ChatResponse:
        """
        统一聊天接口

        Args:
            request: 聊天请求
            provider: 指定提供商（可选，默认使用全局默认）

        Returns:
            ChatResponse: 聊天响应
        """
        # 选择提供商
        selected = provider or request.provider or self._default_provider

        # 检查是否可用
        if selected not in self._providers:
            logger.warning(f"提供商 {selected} 未启用，使用默认 {self._default_provider}")
            selected = self._default_provider

        if selected not in self._providers:
            # 没有可用提供商
            return ChatResponse(
                request_id="error",
                provider=selected,
                model="",
                message=ChatMessage(role=MessageRole.ASSISTANT, content="没有可用的 LLM 提供商"),
                usage={},
                latency_ms=0,
            )

        # 调用提供商
        instance = self._providers[selected]
        return await instance.chat(request)

    async def stream_chat(
        self,
        request: ChatRequest,
        provider: Optional[LLMProvider] = None,
    ):
        """流式聊天"""
        selected = provider or request.provider or self._default_provider

        if selected not in self._providers:
            selected = self._default_provider

        if selected not in self._providers:
            return []

        instance = self._providers[selected]
        return await instance.stream_chat(request)

    def set_default_provider(self, provider: LLMProvider) -> bool:
        """
        设置默认提供商

        Args:
            provider: 提供商类型

        Returns:
            bool: 是否成功
        """
        if provider in self._providers:
            self._default_provider = provider
            logger.info(f"默认提供商切换为: {provider}")
            return True

        logger.warning(f"提供商 {provider} 未启用")
        return False

    def get_default_provider(self) -> LLMProvider:
        """获取当前默认提供商"""
        return self._default_provider

    def list_providers(self) -> List[LLMProvider]:
        """列出所有启用的提供商"""
        return self._enabled_providers

    def list_all_providers(self) -> Dict[LLMProvider, str]:
        """列出所有支持的提供商及其状态"""
        result = {}
        for provider in PROVIDER_REGISTRY.keys():
            if provider in self._providers:
                result[provider] = "enabled"
            else:
                result[provider] = "disabled"
        return result

    def get_provider_config(self, provider: LLMProvider) -> Optional[ProviderConfig]:
        """获取提供商配置"""
        return self._configs.get(provider)

    def reload(self) -> None:
        """重新加载配置"""
        logger.info("重新加载 LLM 配置...")

        # 重新加载配置
        settings = reload_llm_settings()

        # 清空现有实例
        self._providers.clear()
        self._configs.clear()
        self._enabled_providers.clear()

        # 重新初始化
        self._init_from_settings()

        logger.info(f"LLM Gateway 配置已刷新，当前启用: {self._enabled_providers}")

    async def health_check(self) -> Dict[LLMProvider, ProviderStatus]:
        """
        健康检查所有提供商

        Returns:
            Dict[LLMProvider, ProviderStatus]: 各提供商状态
        """
        results = {}

        for provider in self._providers.keys():
            instance = self._providers[provider]
            config = self._configs[provider]

            start_time = datetime.utcnow()

            try:
                # 发送简单测试请求
                test_request = ChatRequest(
                    messages=[ChatMessage(role=MessageRole.USER, content="Hi")],
                    max_tokens=10,
                )
                response = await instance.chat(test_request)

                results[provider] = ProviderStatus(
                    provider=provider,
                    available=True,
                    latency_ms=response.latency_ms,
                    error=None,
                    models=[config.default_model],
                )

            except Exception as e:
                results[provider] = ProviderStatus(
                    provider=provider,
                    available=False,
                    latency_ms=(datetime.utcnow() - start_time).total_seconds() * 1000,
                    error=str(e),
                )

        return results

    async def compare_providers(
        self,
        request: ChatRequest,
        providers: List[LLMProvider] = None,
    ) -> Dict[LLMProvider, ChatResponse]:
        """
        多提供商对比测试

        同时向多个提供商发送相同请求，对比响应

        Args:
            request: 聊天请求
            providers: 要测试的提供商列表

        Returns:
            Dict[LLMProvider, ChatResponse]: 各提供商响应
        """
        test_providers = providers or self._enabled_providers[:3]

        tasks = []
        for provider in test_providers:
            if provider in self._providers:
                tasks.append((provider, self._providers[provider].chat(request)))

        results = {}
        for provider, task in tasks:
            try:
                results[provider] = await task
            except Exception as e:
                results[provider] = ChatResponse(
                    request_id="error",
                    provider=provider,
                    model=self._configs[provider].default_model,
                    message=ChatMessage(role=MessageRole.ASSISTANT, content=f"调用失败: {e}"),
                    usage={},
                    latency_ms=0,
                )

        return results


# 全局单例获取函数
def get_gateway() -> LLMGateway:
    """获取 LLM 网关单例"""
    return LLMGateway()