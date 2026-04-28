"""PY-01 算法服务总线单元测试"""

import pytest
from cgbase_ai.algo_bus.models import (
    AlgorithmMeta,
    AlgorithmStatus,
    AlgorithmVersion,
    TrafficConfig,
    TrafficStrategy,
)
from cgbase_ai.algo_bus.registry import AlgorithmRegistry
from cgbase_ai.algo_bus.traffic import TrafficRouter, TrafficStats


@pytest.fixture
async def registry():
    """算法注册中心 fixture"""
    reg = AlgorithmRegistry.get_instance()
    await reg.initialize()
    yield reg
    await reg.shutdown()


@pytest.fixture
def traffic_router():
    """流量路由器 fixture"""
    return TrafficRouter()


@pytest.fixture
def traffic_stats():
    """流量统计 fixture"""
    return TrafficStats()


class TestAlgorithmRegistry:
    """算法注册中心测试"""

    @pytest.mark.asyncio
    async def test_register_algorithm(self, registry):
        """PY-01-003: 测试算法注册"""
        algo = await registry.register_algorithm(
            algo_id="test_algo",
            name="测试算法",
            version="1.0.0",
            endpoint_url="http://localhost:8080/invoke",
        )

        assert algo.algo_id == "test_algo"
        assert algo.name == "测试算法"
        assert algo.version == "1.0.0"
        assert algo.status == AlgorithmStatus.ACTIVE

    @pytest.mark.asyncio
    async def test_list_algorithms(self, registry):
        """PY-01-003: 测试查询算法列表"""
        await registry.register_algorithm(
            algo_id="algo_a",
            name="算法A",
            tags=["carbon"],
        )
        await registry.register_algorithm(
            algo_id="algo_b",
            name="算法B",
            tags=["remote-sensing"],
        )

        all_algos = registry.list_algorithms()
        assert len(all_algos) >= 2

        carbon_algos = registry.list_algorithms(tags=["carbon"])
        assert len(carbon_algos) == 1

    @pytest.mark.asyncio
    async def test_add_version(self, registry):
        """PY-01-004: 测试添加版本"""
        await registry.register_algorithm(
            algo_id="multi_version_algo",
            name="多版本算法",
            version="1.0.0",
            endpoint_url="http://localhost:8080/v1",
        )

        v2 = await registry.add_version(
            algo_id="multi_version_algo",
            version="2.0.0",
            endpoint_url="http://localhost:8080/v2",
            weight=50,
        )

        assert v2.version == "2.0.0"
        assert v2.weight == 50

        versions = registry.get_versions("multi_version_algo")
        assert len(versions) == 2

    @pytest.mark.asyncio
    async def test_set_traffic_config(self, registry):
        """PY-01-005: 测试设置流量配置"""
        await registry.register_algorithm(
            algo_id="traffic_algo",
            name="流量测试算法",
            version="1.0.0",
            endpoint_url="http://localhost:8080",
        )

        config = await registry.set_traffic_config(
            algo_id="traffic_algo",
            strategy=TrafficStrategy.WEIGHTED,
            versions=[{"version": "1.0.0", "weight": 80}],
        )

        assert config.strategy == TrafficStrategy.WEIGHTED
        assert len(config.versions) == 1


class TestTrafficRouter:
    """流量路由器测试"""

    def test_round_robin_strategy(self, traffic_router):
        """PY-01-005: 测试轮询策略"""
        versions = [
            AlgorithmVersion(algo_id="test", version="v1", weight=100),
            AlgorithmVersion(algo_id="test", version="v2", weight=100),
        ]

        config = TrafficConfig(algo_id="test", strategy=TrafficStrategy.ROUND_ROBIN)

        # 多次路由测试分布
        results = []
        for _ in range(10):
            selected, _ = traffic_router.route(config, {})
            if selected:
                results.append(selected.version)

        assert len(results) == 10

    def test_weighted_strategy(self, traffic_router):
        """PY-01-005: 测试加权策略"""
        versions = [
            AlgorithmVersion(algo_id="test", version="v1", weight=80),
            AlgorithmVersion(algo_id="test", version="v2", weight=20),
        ]

        config = TrafficConfig(
            algo_id="test",
            strategy=TrafficStrategy.WEIGHTED,
            versions=versions,
        )

        # 大量测试，验证分布接近权重比例
        v1_count = 0
        v2_count = 0

        for _ in range(1000):
            selected, _ = traffic_router.route(config, {})
            if selected:
                if selected.version == "v1":
                    v1_count += 1
                else:
                    v2_count += 1

        # v1 应约占 80%
        assert v1_count > 600  # 允许一定波动
        assert v2_count < 400

    def test_canary_strategy(self, traffic_router):
        """PY-01-006: 测试灰度发布策略"""
        versions = [
            AlgorithmVersion(algo_id="test", version="stable", weight=100, canary_percent=0),
            AlgorithmVersion(algo_id="test", version="canary", weight=100, canary_percent=10),
        ]

        config = TrafficConfig(
            algo_id="test",
            strategy=TrafficStrategy.CANARY,
            versions=versions,
        )

        # 测试灰度比例
        canary_count = 0
        for _ in range(1000):
            selected, _ = traffic_router.route(config, {})
            if selected and selected.version == "canary":
                canary_count += 1

        # 灰度应约 10%
        assert canary_count < 150  # 允许波动

    def test_sticky_strategy(self, traffic_router):
        """PY-01-005: 测试会话保持策略"""
        versions = [
            AlgorithmVersion(algo_id="test", version="v1", weight=50),
            AlgorithmVersion(algo_id="test", version="v2", weight=50),
        ]

        config = TrafficConfig(
            algo_id="test",
            strategy=TrafficStrategy.STICKY,
            versions=versions,
            sticky_key="user_id",
        )

        # 同一用户应始终路由到同一版本
        user_id = "user_123"
        first_version = None

        for _ in range(10):
            selected, _ = traffic_router.route(config, {}, {"user_id": user_id})
            if selected:
                if first_version is None:
                    first_version = selected.version
                else:
                    assert selected.version == first_version


class TestTrafficStats:
    """流量统计测试"""

    def test_record_request(self, traffic_stats):
        """PY-01-005: 测试记录请求"""
        traffic_stats.record_request("test_algo", "v1", True, 100.0)
        traffic_stats.record_request("test_algo", "v1", False, 50.0)
        traffic_stats.record_request("test_algo", "v2", True, 200.0)

        stats = traffic_stats.get_stats("test_algo")

        assert stats["v1"]["total_requests"] == 2
        assert stats["v1"]["success_requests"] == 1
        assert stats["v1"]["failed_requests"] == 1
        assert stats["v2"]["total_requests"] == 1


# 运行测试
if __name__ == "__main__":
    pytest.main([__file__, "-v"])