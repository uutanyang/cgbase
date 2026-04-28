"""PY-02 GPU 资源池化 API 路由"""

import asyncio
from datetime import datetime
from typing import Dict, List, Optional

from fastapi import APIRouter, HTTPException, status
from loguru import logger

from cgbase_ai.config import get_settings
from cgbase_ai.gpu_pool.models import (
    GPUPoolConfig,
    GPUDevice,
    InferenceRequest,
    InferenceResponse,
    ModelConfig,
    ModelFormat,
    ModelLoadRequest,
    ModelMeta,
    ModelStats,
    ModelUnloadRequest,
)
from cgbase_ai.gpu_pool.triton_client import GPUResourcePool, TritonClient

router = APIRouter()

# 全局实例
_triton: Optional[TritonClient] = None
_gpu_pool: Optional[GPUResourcePool] = None


async def get_triton_client() -> TritonClient:
    """获取 Triton 客户端"""
    global _triton
    if _triton is None:
        settings = get_settings()
        _triton = TritonClient(
            grpc_url=settings.triton_url.replace("grpc://", ""),
            http_url=settings.triton_http_url.replace("http://", ""),
        )
        await _triton.connect()
    return _triton


async def get_gpu_pool() -> GPUResourcePool:
    """获取 GPU 池"""
    global _gpu_pool
    if _gpu_pool is None:
        client = await get_triton_client()
        _gpu_pool = GPUResourcePool(client)
        await _gpu_pool.initialize()
    return _gpu_pool


@router.on_event("startup")
async def startup():
    """启动时初始化"""
    await get_triton_client()
    await get_gpu_pool()


@router.on_event("shutdown")
async def shutdown():
    """关闭时清理"""
    global _triton
    if _triton:
        await _triton.disconnect()


# ==================== GPU 设备 ====================


@router.get("/devices", response_model=List[GPUDevice])
async def list_gpu_devices():
    """
    PY-02-007: 查询 GPU 设备列表
    """
    client = await get_triton_client()
    return await client.get_gpu_devices()


@router.get("/pool/status")
async def get_pool_status():
    """
    PY-02-006: 查询 GPU 池状态
    """
    pool = await get_gpu_pool()
    return await pool.get_pool_status()


# ==================== 模型管理 ====================


@router.get("/models", response_model=List[ModelMeta])
async def list_models():
    """
    PY-02-002: 查询已加载模型列表
    """
    client = await get_triton_client()
    return await client.list_models()


@router.get("/models/{model_name}", response_model=ModelMeta)
async def get_model(model_name: str):
    """
    PY-02-002: 查询模型详情
    """
    client = await get_triton_client()
    models = await client.list_models()

    for model in models:
        if model.model_name == model_name:
            return model

    raise HTTPException(status_code=404, detail=f"模型不存在: {model_name}")


@router.post("/models/load", response_model=ModelMeta, status_code=status.HTTP_201_CREATED)
async def load_model(request: ModelLoadRequest):
    """
    PY-02-005: 加载模型

    支持:
    - PyTorch 模型热加载
    - ONNX 模型热加载
    - 零停机更新
    """
    client = await get_triton_client()

    try:
        config = request.config or ModelConfig(
            model_name=request.model_name,
            model_version=request.model_version,
            format=request.format,
        )

        model = await client.load_model(
            model_name=request.model_name,
            model_version=request.model_version,
            file_path=request.file_path,
            config=config,
        )

        # 分配 GPU 设备
        pool = await get_gpu_pool()
        await pool.assign_model(request.model_name)

        return model

    except Exception as e:
        logger.error(f"模型加载失败: {e}")
        raise HTTPException(status_code=500, detail=str(e))


@router.post("/models/unload", status_code=status.HTTP_204_NO_CONTENT)
async def unload_model(request: ModelUnloadRequest):
    """
    PY-02-005: 卸载模型

    支持热卸载，零停机
    """
    client = await get_triton_client()
    success = await client.unload_model(request.model_name, request.model_version)

    if not success:
        raise HTTPException(status_code=500, detail=f"卸载失败: {request.model_name}")


@router.post("/models/hot-reload", response_model=ModelMeta)
async def hot_reload_model(model_name: str, new_file_path: str, new_version: str):
    """
    PY-02-005: 热替换模型

    流程:
    1. 加载新版本
    2. 新版本就绪后卸载旧版本
    3. 实现零停机更新
    """
    client = await get_triton_client()
    pool = await get_gpu_pool()

    try:
        # 获取旧版本信息
        old_model = None
        models = await client.list_models()
        for m in models:
            if m.model_name == model_name:
                old_model = m
                break

        # 加载新版本
        new_model = await client.load_model(
            model_name=model_name,
            model_version=new_version,
            file_path=new_file_path,
        )

        # 新版本就绪后卸载旧版本
        if old_model and old_model.model_version != new_version:
            await asyncio.sleep(2)  # 等待新版本稳定
            await client.unload_model(model_name, old_model.model_version)

        logger.info(f"模型热替换完成: {model_name} -> {new_version}")
        return new_model

    except Exception as e:
        logger.error(f"热替换失败: {e}")
        raise HTTPException(status_code=500, detail=str(e))


# ==================== 推理 ====================


@router.post("/infer", response_model=InferenceResponse)
async def inference(request: InferenceRequest):
    """
    PY-02-003~004: 执行推理

    支持:
    - PyTorch 模型推理
    - ONNX 模型推理
    - 动态 batching
    """
    client = await get_triton_client()
    return await client.infer(request)


@router.get("/models/{model_name}/stats", response_model=ModelStats)
async def get_model_stats(model_name: str):
    """
    PY-02-007: 查询模型性能统计

    包括:
    - 推理延迟
    - GPU 使用率
    - 队列长度
    """
    client = await get_triton_client()
    stats = await client.get_stats(model_name)

    if not stats:
        raise HTTPException(status_code=404, detail=f"统计不存在: {model_name}")

    return stats


# ==================== 模型转换 ====================


@router.post("/convert/pytorch-to-onnx")
async def convert_pytorch_to_onnx(
    model_name: str,
    pytorch_path: str,
    onnx_path: str,
    input_shapes: Dict[str, List[int]],
):
    """
    PY-02-004: PyTorch 转 ONNX
    """
    try:
        import torch

        # 加载 PyTorch 模型
        model = torch.load(pytorch_path)

        # 创建输入示例
        inputs = {}
        for name, shape in input_shapes.items():
            inputs[name] = torch.randn(*shape)

        # 导出 ONNX
        torch.onnx.export(
            model,
            tuple(inputs.values()),
            onnx_path,
            input_names=list(inputs.keys()),
            output_names=["output"],
            dynamic_axes={name: {0: "batch"} for name in inputs.keys()},
        )

        logger.info(f"模型转换完成: {model_name}")
        return {"status": "success", "onnx_path": onnx_path}

    except Exception as e:
        logger.error(f"模型转换失败: {e}")
        raise HTTPException(status_code=500, detail=str(e))