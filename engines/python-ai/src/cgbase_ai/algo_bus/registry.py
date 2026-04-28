"""PY-01 算法注册中心"""

import asyncio
from datetime import datetime
from typing import Any, Dict, List, Optional

from loguru import logger

from cgbase_ai.algo_bus.models import (
    AlgorithmEndpoint,
    AlgorithmMeta,
    AlgorithmStatus,
    AlgorithmVersion,
    TrafficConfig,
    TrafficStrategy,
)


class AlgorithmRegistry:
    """算法注册中心 - 单例模式"""

    _instance: Optional["AlgorithmRegistry"] = None
    _lock = asyncio.Lock()

    def __new__(cls):
        if cls._instance is None:
            cls._instance = super().__new__(cls)
            cls._instance._initialized = False
        return cls._instance

    @classmethod
    def get_instance(cls) -> "AlgorithmRegistry":
        """获取单例实例"""
        if cls._instance is None:
            cls._instance = cls()
        return cls._instance

    def __init__(self):
        if self._initialized:
            return
        self._algorithms: Dict[str, AlgorithmMeta] = {}
        self._versions: Dict[str, Dict[str, AlgorithmVersion]] = {}  # algo_id -> version -> Version
        self._endpoints: Dict[str, Dict[str, AlgorithmEndpoint]] = {}  # algo_id -> version -> Endpoint
        self._traffic_configs: Dict[str, TrafficConfig] = {}
        self._initialized = True
        logger.info("算法注册中心初始化")

    async def initialize(self) -> None:
        """初始化注册中心"""
        # TODO: 从持久化存储加载已注册算法
        logger.info("算法注册中心初始化完成")

    async def shutdown(self) -> None:
        """关闭注册中心"""
        self._algorithms.clear()
        self._versions.clear()
        self._endpoints.clear()
        self._traffic_configs.clear()
        logger.info("算法注册中心已关闭")

    # ==================== 算法管理 ====================

    async def register_algorithm(
        self,
        algo_id: str,
        name: str,
        description: str = "",
        version: str = "1.0.0",
        endpoint_url: str = "",
        input_schema: Optional[Dict[str, Any]] = None,
        output_schema: Optional[Dict[str, Any]] = None,
        tags: Optional[List[str]] = None,
        timeout: int = 30,
        max_concurrent: int = 10,
    ) -> AlgorithmMeta:
        """注册算法"""
        async with self._lock:
            now = datetime.utcnow()

            # 创建算法元数据
            meta = AlgorithmMeta(
                algo_id=algo_id,
                name=name,
                description=description,
                version=version,
                status=AlgorithmStatus.ACTIVE,
                tags=tags or [],
                input_schema=input_schema or {},
                output_schema=output_schema or {},
                timeout=timeout,
                max_concurrent=max_concurrent,
                created_at=now,
                updated_at=now,
            )

            # 创建版本信息
            algo_version = AlgorithmVersion(
                algo_id=algo_id,
                version=version,
                status=AlgorithmStatus.ACTIVE,
                weight=100,
                created_at=now,
            )

            # 创建端点
            if endpoint_url:
                endpoint = AlgorithmEndpoint(
                    endpoint_id=f"{algo_id}:{version}:0",
                    algo_id=algo_id,
                    version=version,
                    url=endpoint_url,
                    health_url=f"{endpoint_url.rstrip('/')}/health",
                    created_at=now,
                )

                if algo_id not in self._endpoints:
                    self._endpoints[algo_id] = {}
                self._endpoints[algo_id][version] = endpoint

            # 存储
            self._algorithms[algo_id] = meta
            if algo_id not in self._versions:
                self._versions[algo_id] = {}
            self._versions[algo_id][version] = algo_version

            # 初始化流量配置
            if algo_id not in self._traffic_configs:
                self._traffic_configs[algo_id] = TrafficConfig(
                    algo_id=algo_id,
                    strategy=TrafficStrategy.ROUND_ROBIN,
                    versions=[algo_version],
                )

            logger.info(f"算法注册成功: {algo_id}@{version}")
            return meta

    async def unregister_algorithm(self, algo_id: str) -> bool:
        """注销算法"""
        async with self._lock:
            if algo_id not in self._algorithms:
                return False

            del self._algorithms[algo_id]
            self._versions.pop(algo_id, None)
            self._endpoints.pop(algo_id, None)
            self._traffic_configs.pop(algo_id, None)

            logger.info(f"算法已注销: {algo_id}")
            return True

    def get_algorithm(self, algo_id: str) -> Optional[AlgorithmMeta]:
        """获取算法元数据"""
        return self._algorithms.get(algo_id)

    def list_algorithms(
        self,
        status: Optional[AlgorithmStatus] = None,
        tags: Optional[List[str]] = None,
    ) -> List[AlgorithmMeta]:
        """列出所有算法"""
        algorithms = list(self._algorithms.values())

        if status:
            algorithms = [a for a in algorithms if a.status == status]

        if tags:
            algorithms = [a for a in algorithms if any(t in a.tags for t in tags)]

        return algorithms

    # ==================== 版本管理 ====================

    async def add_version(
        self,
        algo_id: str,
        version: str,
        endpoint_url: str,
        weight: int = 100,
        canary_percent: int = 0,
    ) -> AlgorithmVersion:
        """添加算法版本"""
        if algo_id not in self._algorithms:
            raise ValueError(f"算法不存在: {algo_id}")

        async with self._lock:
            now = datetime.utcnow()
            algo_version = AlgorithmVersion(
                algo_id=algo_id,
                version=version,
                status=AlgorithmStatus.ACTIVE,
                weight=weight,
                canary_percent=canary_percent,
                created_at=now,
            )

            # 添加端点
            endpoint = AlgorithmEndpoint(
                endpoint_id=f"{algo_id}:{version}:0",
                algo_id=algo_id,
                version=version,
                url=endpoint_url,
                health_url=f"{endpoint_url.rstrip('/')}/health",
                created_at=now,
            )

            if algo_id not in self._endpoints:
                self._endpoints[algo_id] = {}
            self._endpoints[algo_id][version] = endpoint

            if algo_id not in self._versions:
                self._versions[algo_id] = {}
            self._versions[algo_id][version] = algo_version

            # 更新流量配置
            if algo_id in self._traffic_configs:
                self._traffic_configs[algo_id].versions.append(algo_version)

            logger.info(f"算法版本添加成功: {algo_id}@{version}")
            return algo_version

    def get_versions(self, algo_id: str) -> List[AlgorithmVersion]:
        """获取算法所有版本"""
        return list(self._versions.get(algo_id, {}).values())

    async def set_version_status(
        self,
        algo_id: str,
        version: str,
        status: AlgorithmStatus,
    ) -> bool:
        """设置版本状态"""
        if algo_id not in self._versions:
            return False
        if version not in self._versions[algo_id]:
            return False

        self._versions[algo_id][version].status = status
        logger.info(f"算法版本状态更新: {algo_id}@{version} -> {status}")
        return True

    # ==================== 端点管理 ====================

    def get_endpoint(self, algo_id: str, version: str) -> Optional[AlgorithmEndpoint]:
        """获取算法端点"""
        return self._endpoints.get(algo_id, {}).get(version)

    async def health_check(self, algo_id: str, version: str) -> bool:
        """健康检查"""
        endpoint = self.get_endpoint(algo_id, version)
        if not endpoint:
            return False

        # TODO: 实际健康检查逻辑
        import httpx

        try:
            async with httpx.AsyncClient() as client:
                resp = await client.get(endpoint.health_url, timeout=5.0)
                endpoint.is_healthy = resp.status_code == 200
                endpoint.last_check = datetime.utcnow()
                return endpoint.is_healthy
        except Exception as e:
            logger.warning(f"健康检查失败: {algo_id}@{version} - {e}")
            endpoint.is_healthy = False
            return False

    # ==================== 流量配置 ====================

    def get_traffic_config(self, algo_id: str) -> Optional[TrafficConfig]:
        """获取流量配置"""
        return self._traffic_configs.get(algo_id)

    async def set_traffic_config(
        self,
        algo_id: str,
        strategy: TrafficStrategy,
        versions: Optional[List[Dict[str, Any]]] = None,
        sticky_key: str = "user_id",
        rules: Optional[List[Dict[str, Any]]] = None,
    ) -> TrafficConfig:
        """设置流量配置"""
        if algo_id not in self._algorithms:
            raise ValueError(f"算法不存在: {algo_id}")

        async with self._lock:
            # 构建版本列表
            version_list = []
            if versions:
                for v in versions:
                    version_list.append(
                        AlgorithmVersion(
                            algo_id=algo_id,
                            version=v["version"],
                            status=AlgorithmStatus.ACTIVE,
                            weight=v.get("weight", 100),
                            canary_percent=v.get("canary_percent", 0),
                        )
                    )
            else:
                version_list = self.get_versions(algo_id)

            config = TrafficConfig(
                algo_id=algo_id,
                strategy=strategy,
                versions=version_list,
                sticky_key=sticky_key,
                rules=rules or [],
            )

            self._traffic_configs[algo_id] = config
            logger.info(f"流量配置更新: {algo_id} - {strategy}")
            return config