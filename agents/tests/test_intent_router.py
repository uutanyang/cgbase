"""测试意图路由"""

import pytest

from intent_router import IntentRouter, IntentParser, ApiMapper
from intent_router.core import Intent, ApiEndpoint


@pytest.fixture
def intent_router():
    """创建意图路由器"""
    router = IntentRouter()
    
    # 注册示例 API
    router.register_semantic_api(
        path="/api/users",
        method="GET",
        description="获取用户列表",
        semantic_tags=["用户", "查询"],
    )
    
    return router


class TestIntentParser:
    """意图解析器测试"""
    
    @pytest.mark.asyncio
    async def test_parse_query_intent(self):
        """测试解析查询意图"""
        parser = IntentParser()
        intent = await parser.parse("查询所有用户")
        
        assert intent.intent_type == "query"
        assert intent.target_entity == "user"
    
    def test_detect_intent_type(self):
        """测试检测意图类型"""
        parser = IntentParser()
        assert parser._detect_intent_type("查询数据") == "query"
        assert parser._detect_intent_type("创建记录") == "create"


class TestIntentRouter:
    """意图路由器测试"""
    
    @pytest.mark.asyncio
    async def test_route_intent(self, intent_router):
        """测试路由意图"""
        result = await intent_router.route("查询用户")
        
        assert result.intent is not None
        assert result.routing_confidence > 0
    
    def test_register_semantic_api(self, intent_router):
        """测试注册语义化 API"""
        intent_router.register_semantic_api(
            path="/api/new",
            method="POST",
            description="新 API",
            semantic_tags=["新", "测试"],
        )
        
        assert "/api/new" in intent_router.mapper.endpoints