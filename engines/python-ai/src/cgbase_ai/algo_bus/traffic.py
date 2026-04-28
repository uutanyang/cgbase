"""PY-01 流量分流引擎"""

import hashlib
import random
from typing import Any, Dict, List, Optional

from loguru import logger

from cgbase_ai.algo_bus.models import (
    AlgorithmEndpoint,
    AlgorithmVersion,
    TrafficConfig,
    TrafficStrategy,
)


class TrafficRouter:
    """流量路由器"""

    def __init__(self):
        self._sticky_sessions: Dict[str, str] = {}  # sticky_key -> version

    def route(
        self,
        config: TrafficConfig,
        endpoints: Dict[str, AlgorithmEndpoint],
        metadata: Optional[Dict[str, Any]] = None,
    ) -> tuple[Optional[AlgorithmVersion], Optional[AlgorithmEndpoint]]:
        """
        根据流量策略路由到对应版本

        Args:
            config: 流量配置
            endpoints: 版本 -> 端点映射
            metadata: 请求元数据

        Returns:
            (选择的版本, 选择的端点)
        """
        strategy = config.strategy
        versions = [v for v in config.versions if v.status == "active"]

        if not versions:
            logger.warning(f"无可用版本: {config.algo_id}")
            return None, None

        # 过滤健康端点
        healthy_versions = []
        for v in versions:
            if v.version in endpoints and endpoints[v.version].is_healthy:
                healthy_versions.append(v)

        if not healthy_versions:
            logger.warning(f"无健康端点: {config.algo_id}")
            # 降级：使用所有版本
            healthy_versions = versions

        # 根据策略选择版本
        if strategy == TrafficStrategy.ROUND_ROBIN:
            selected = self._round_robin(healthy_versions)
        elif strategy == TrafficStrategy.WEIGHTED:
            selected = self._weighted(healthy_versions)
        elif strategy == TrafficStrategy.STICKY:
            selected = self._sticky(healthy_versions, config.sticky_key, metadata or {})
        elif strategy == TrafficStrategy.A_B_TEST:
            selected = self._a_b_test(healthy_versions, config.rules, metadata or {})
        elif strategy == TrafficStrategy.CANARY:
            selected = self._canary(healthy_versions)
        else:
            selected = healthy_versions[0]

        if not selected:
            return None, None

        endpoint = endpoints.get(selected.version)
        return selected, endpoint

    def _round_robin(self, versions: List[AlgorithmVersion]) -> AlgorithmVersion:
        """轮询策略"""
        # 简单轮询：使用时间戳取模
        import time

        idx = int(time.time() * 1000) % len(versions)
        return versions[idx]

    def _weighted(self, versions: List[AlgorithmVersion]) -> AlgorithmVersion:
        """加权随机策略"""
        total_weight = sum(v.weight for v in versions)
        if total_weight == 0:
            return versions[0]

        r = random.randint(1, total_weight)
        current = 0
        for v in versions:
            current += v.weight
            if r <= current:
                return v

        return versions[-1]

    def _sticky(
        self,
        versions: List[AlgorithmVersion],
        sticky_key: str,
        metadata: Dict[str, Any],
    ) -> AlgorithmVersion:
        """会话保持策略"""
        key_value = metadata.get(sticky_key, "")

        if key_value and key_value in self._sticky_sessions:
            version = self._sticky_sessions[key_value]
            # 检查版本是否仍然可用
            for v in versions:
                if v.version == version:
                    return v

        # 新会话：使用加权随机
        selected = self._weighted(versions)
        if key_value:
            self._sticky_sessions[key_value] = selected.version
        return selected

    def _a_b_test(
        self,
        versions: List[AlgorithmVersion],
        rules: List[Dict[str, Any]],
        metadata: Dict[str, Any],
    ) -> AlgorithmVersion:
        """A/B 测试策略"""
        # 规则匹配
        for rule in rules:
            if self._match_rule(rule, metadata):
                target_version = rule.get("version")
                for v in versions:
                    if v.version == target_version:
                        return v

        # 默认：按比例分配
        return self._weighted(versions)

    def _match_rule(self, rule: Dict[str, Any], metadata: Dict[str, Any]) -> bool:
        """匹配规则"""
        conditions = rule.get("conditions", [])
        for cond in conditions:
            key = cond.get("key")
            op = cond.get("op")
            value = cond.get("value")

            actual = metadata.get(key)
            if actual is None:
                return False

            if op == "eq" and actual != value:
                return False
            elif op == "ne" and actual == value:
                return False
            elif op == "in" and actual not in value:
                return False
            elif op == "contains" and value not in actual:
                return False

        return True

    def _canary(self, versions: List[AlgorithmVersion]) -> AlgorithmVersion:
        """灰度发布策略"""
        # 找出灰度版本和稳定版本
        canary_version = None
        stable_versions = []

        for v in versions:
            if v.canary_percent > 0:
                canary_version = v
            else:
                stable_versions.append(v)

        # 按灰度比例分配
        if canary_version:
            r = random.randint(1, 100)
            if r <= canary_version.canary_percent:
                return canary_version

        # 稳定版本加权随机
        if stable_versions:
            return self._weighted(stable_versions)

        return versions[0]

    def clear_sticky_session(self, sticky_key_value: str) -> None:
        """清除会话"""
        self._sticky_sessions.pop(sticky_key_value, None)

    def clear_all_sticky_sessions(self) -> None:
        """清除所有会话"""
        self._sticky_sessions.clear()


class TrafficStats:
    """流量统计"""

    def __init__(self):
        # algo_id -> version -> stats
        self._stats: Dict[str, Dict[str, Dict[str, int]]] = {}

    def record_request(
        self,
        algo_id: str,
        version: str,
        success: bool,
        latency_ms: float,
    ) -> None:
        """记录请求"""
        if algo_id not in self._stats:
            self._stats[algo_id] = {}
        if version not in self._stats[algo_id]:
            self._stats[algo_id][version] = {
                "total_requests": 0,
                "success_requests": 0,
                "failed_requests": 0,
                "total_latency_ms": 0.0,
            }

        stats = self._stats[algo_id][version]
        stats["total_requests"] += 1
        if success:
            stats["success_requests"] += 1
        else:
            stats["failed_requests"] += 1
        stats["total_latency_ms"] += latency_ms

    def get_stats(self, algo_id: str) -> Dict[str, Any]:
        """获取统计"""
        return self._stats.get(algo_id, {})

    def get_all_stats(self) -> Dict[str, Any]:
        """获取所有统计"""
        return self._stats