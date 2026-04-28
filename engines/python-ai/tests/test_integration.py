"""CGBase Python AI Engine 集成测试"""

import pytest
from fastapi.testclient import TestClient


class TestAppIntegration:
    """应用集成测试"""

    def test_health_check(self):
        """测试健康检查"""
        from cgbase_ai.main import app

        client = TestClient(app)
        response = client.get("/health")

        assert response.status_code == 200
        assert response.json()["status"] == "healthy"

    def test_api_docs_available(self):
        """测试 API 文档可用"""
        from cgbase_ai.main import app

        client = TestClient(app)
        response = client.get("/docs")

        assert response.status_code == 200


class TestAlgoBusIntegration:
    """算法服务总线集成测试"""

    def test_register_and_invoke(self):
        """测试算法注册和调用"""
        from cgbase_ai.main import app

        client = TestClient(app)

        # 注册算法
        register_data = {
            "algo_id": "test_algo",
            "name": "测试算法",
            "version": "1.0.0",
            "endpoint_url": "http://localhost:8080/invoke",
        }

        response = client.post("/api/v1/algo/register", json=register_data)
        assert response.status_code == 201

        # 查询算法
        response = client.get("/api/v1/algo/test_algo")
        assert response.status_code == 200


class TestFormulaIntegration:
    """公式编排引擎集成测试"""

    def test_validate_and_execute(self):
        """测试公式验证和执行"""
        from cgbase_ai.main import app

        client = TestClient(app)

        # 验证公式
        validate_data = {"expression": "result = a + b"}
        response = client.post("/api/v1/formula/validate", json=validate_data)
        assert response.status_code == 200
        assert response.json()["is_valid"] is True

        # 执行公式
        execute_data = {
            "expression": "result = a + b",
            "variables": {"a": 10, "b": 20},
        }
        response = client.post("/api/v1/formula/execute", json=execute_data)
        assert response.status_code == 200
        assert response.json()["status"] == "completed"


class TestCarbonIntegration:
    """碳核算集成测试"""

    def test_factor_list(self):
        """测试因子列表"""
        from cgbase_ai.main import app

        client = TestClient(app)

        response = client.get("/api/v1/carbon/factors")
        assert response.status_code == 200


class TestLLMIntegration:
    """大模型集成测试"""

    def test_provider_list(self):
        """测试提供商列表"""
        from cgbase_ai.main import app

        client = TestClient(app)

        response = client.get("/api/v1/llm/providers")
        assert response.status_code == 200


class TestRAGIntegration:
    """RAG 集成测试"""

    def test_rag_stats(self):
        """测试 RAG 统计"""
        from cgbase_ai.main import app

        client = TestClient(app)

        response = client.get("/api/v1/rag/stats")
        assert response.status_code == 200


# 性能测试
class TestPerformance:
    """性能测试"""

    def test_formula_execution_speed(self):
        """测试公式执行速度"""
        import time

        from cgbase_ai.formula.safe_executor import SafeFormulaExecutor

        executor = SafeFormulaExecutor()

        # 复杂公式
        request = SafeFormulaExecutor.execute.__self__.__class__.__bases__[0].__bases__[0](
            expression="""
total = 0
for i in range(100):
    total = total + i
result = total
""",
            variables={},
        )

        from cgbase_ai.formula.models import FormulaExecuteRequest
        request = FormulaExecuteRequest(
            expression="""
total = 0
for i in range(100):
    total = total + i
result = total
""",
            variables={},
        )

        start = time.time()
        result = executor.execute(request)
        elapsed = time.time() - start

        assert elapsed < 1.0  # 应在 1 秒内完成


# 运行测试
if __name__ == "__main__":
    pytest.main([__file__, "-v"])