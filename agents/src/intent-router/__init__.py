"""AG-06 意图到 API 动态映射

将自然语言意图自动路由到对应的 API。
"""

from intent_router.core import IntentRouter, IntentParser, ApiMapper

__all__ = ["IntentRouter", "IntentParser", "ApiMapper"]