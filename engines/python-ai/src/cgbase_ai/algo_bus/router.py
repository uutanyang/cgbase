"""PY-01 算法服务总线 API 路由"""

import time
import uuid
from typing import Any, Dict, List, Optional

import httpx
from fastapi import APIRouter, HTTPException, status
from loguru import logger

from cgbase_ai.algo_bus.models import (
    AlgoRegisterRequest,
    AlgoRequest,
    AlgoResponse,
    AlgorithmMeta,
    AlgorithmVersion,
    TrafficConfig,
    TrafficRuleRequest,
    TrafficStrategy,
)
from cgbase_ai.algo_bus.registry import AlgorithmRegistry
from cgbase_ai.algo_bus.traffic import TrafficRouter, TrafficStats

router = APIRouter()

# 全局实例
_registry = AlgorithmRegistry.get_instance()
_router = TrafficRouter()
_stats = TrafficStats()


@router.post("/register", response_model=AlgorithmMeta, status_code=status.HTTP_201_CREATED)
async def register_algorithm(request: AlgoRegisterRequest):
    """
    PY-01-003: 注册算法服务

    - 支持多版本共存
    - 自动创建端点和流量配置
    """
    try:
        algo = await _registry.register_algorithm(
            algo_id=request.algo_id,
            name=request.name,
            description=request.description,
            version=request.version,
            endpoint_url=request.endpoint_url,
            input_schema=request.input_schema,
            output_schema=request.output_schema,
            tags=request.tags,
            timeout=request.timeout,
            max_concurrent=request.max_concurrent,
        )
        return algo
    except Exception as e:
        logger.error(f"算法注册失败: {e}")
        raise HTTPException(status_code=500, detail=str(e))


@router.delete("/{algo_id}", status_code=status.HTTP_204_NO_CONTENT)
async def unregister_algorithm(algo_id: str):
    """
    PY-01-003: 注销算法服务
    """
    success = await _registry.unregister_algorithm(algo_id)
    if not success:
        raise HTTPException(status_code=404, detail=f"算法不存在: {algo_id}")


@router.get("/list", response_model=List[AlgorithmMeta])
async def list_algorithms(
    status: Optional[str] = None,
    tags: Optional[str] = None,
):
    """
    PY-01-003: 查询已注册算法列表
    """
    from cgbase_ai.algo_bus.models import AlgorithmStatus

    status_enum = AlgorithmStatus(status) if status else None
    tag_list = tags.split(",") if tags else None
    return _registry.list_algorithms(status_enum, tag_list)


@router.get("/{algo_id}", response_model=AlgorithmMeta)
async def get_algorithm(algo_id: str):
    """
    PY-01-003: 查询算法详情
    """
    algo = _registry.get_algorithm(algo_id)
    if not algo:
        raise HTTPException(status_code=404, detail=f"算法不存在: {algo_id}")
    return algo


@router.post("/{algo_id}/versions", response_model=AlgorithmVersion)
async def add_version(algo_id: str, version: str, endpoint_url: str, weight: int = 100):
    """
    PY-01-004: 添加算法版本

    - 支持多版本共存
    - 可配置权重
    """
    try:
        v = await _registry.add_version(
            algo_id=algo_id,
            version=version,
            endpoint_url=endpoint_url,
            weight=weight,
        )
        return v
    except ValueError as e:
        raise HTTPException(status_code=404, detail=str(e))


@router.get("/{algo_id}/versions", response_model=List[AlgorithmVersion])
async def list_versions(algo_id: str):
    """
    PY-01-004: 查询算法版本列表
    """
    return _registry.get_versions(algo_id)


@router.post("/{algo_id}/traffic", response_model=TrafficConfig)
async def set_traffic_config(algo_id: str, request: TrafficRuleRequest):
    """
    PY-01-005~006: 设置流量分流策略

    支持:
    - round_robin: 轮询
    - weighted: 加权随机
    - sticky: 会话保持
    - a_b_test: A/B 测试
    - canary: 灰度发布
    """
    try:
        config = await _registry.set_traffic_config(
            algo_id=algo_id,
            strategy=request.strategy,
            versions=request.versions,
            sticky_key=request.sticky_key,
            rules=request.rules,
        )
        return config
    except ValueError as e:
        raise HTTPException(status_code=404, detail=str(e))


@router.get("/{algo_id}/traffic", response_model=TrafficConfig)
async def get_traffic_config(algo_id: str):
    """
    PY-01-005: 查询流量配置
    """
    config = _registry.get_traffic_config(algo_id)
    if not config:
        raise HTTPException(status_code=404, detail=f"流量配置不存在: {algo_id}")
    return config


@router.post("/invoke", response_model=AlgoResponse)
async def invoke_algorithm(request: AlgoRequest):
    """
    PY-01-007: 调用算法服务

    - 自动路由到最优版本
    - 支持指定版本调用
    - 记录执行统计
    """
    request_id = str(uuid.uuid4())
    algo = _registry.get_algorithm(request.algo_id)

    if not algo:
        raise HTTPException(status_code=404, detail=f"算法不存在: {request.algo_id}")

    # 获取流量配置和端点
    config = _registry.get_traffic_config(request.algo_id)
    endpoints = _registry._endpoints.get(request.algo_id, {})

    if not config or not endpoints:
        raise HTTPException(status_code=503, detail=f"算法无可用端点: {request.algo_id}")

    # 路由选择
    if request.version:
        # 指定版本
        selected_version = None
        for v in config.versions:
            if v.version == request.version:
                selected_version = v
                break
        endpoint = endpoints.get(request.version)
    else:
        # 自动路由
        selected_version, endpoint = _router.route(config, endpoints, request.metadata)

    if not endpoint:
        raise HTTPException(status_code=503, detail=f"无可用端点: {request.algo_id}")

    # 执行调用
    start_time = time.time()
    success = True
    error_msg = None
    result = {}

    try:
        timeout = request.timeout or algo.timeout
        async with httpx.AsyncClient(timeout=timeout) as client:
            resp = await client.post(
                endpoint.url,
                json={"params": request.params, "metadata": request.metadata},
            )

            if resp.status_code == 200:
                result = resp.json()
            else:
                success = False
                error_msg = f"算法执行失败: HTTP {resp.status_code}"
                result = {"error": resp.text}

    except httpx.TimeoutException:
        success = False
        error_msg = "算法执行超时"
    except Exception as e:
        success = False
        error_msg = str(e)

    latency_ms = (time.time() - start_time) * 1000

    # 记录统计
    version = selected_version.version if selected_version else request.version or "unknown"
    _stats.record_request(request.algo_id, version, success, latency_ms)

    return AlgoResponse(
        request_id=request_id,
        algo_id=request.algo_id,
        version=version,
        status="success" if success else "failed",
        result=result,
        error=error_msg,
        latency_ms=latency_ms,
    )


@router.get("/{algo_id}/stats")
async def get_stats(algo_id: str):
    """
    PY-01-005: 查询流量统计

    - 各版本请求次数
    - 成功/失败统计
    - 平均延迟
    """
    return _stats.get_stats(algo_id)


@router.post("/{algo_id}/health-check")
async def health_check(algo_id: str, version: Optional[str] = None):
    """
    健康检查
    """
    versions_to_check = [version] if version else list(_registry._endpoints.get(algo_id, {}).keys())

    results = {}
    for v in versions_to_check:
        results[v] = await _registry.health_check(algo_id, v)

    return results