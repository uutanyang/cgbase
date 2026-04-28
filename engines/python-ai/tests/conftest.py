"""测试配置"""

import pytest
import asyncio


@pytest.fixture(scope="session")
def event_loop():
    """创建事件循环"""
    loop = asyncio.get_event_loop_policy().new_event_loop()
    yield loop
    loop.close()


@pytest.fixture(scope="session")
def app():
    """创建应用"""
    from cgbase_ai.main import create_app
    return create_app()


@pytest.fixture(scope="session")
def client(app):
    """创建测试客户端"""
    from fastapi.testclient import TestClient
    return TestClient(app)