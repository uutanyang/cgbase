"""PY-02 Triton Inference Server 集成"""

import asyncio
import json
import time
import uuid
from datetime import datetime
from pathlib import Path
from typing import Any, Dict, List, Optional

import numpy as np
from loguru import logger

try:
    import tritonclient.grpc as grpcclient
    import tritonclient.http as httpclient
    TRITON_AVAILABLE = True
except ImportError:
    TRITON_AVAILABLE = False
    logger.warning("tritonclient 未安装，GPU 池化功能受限")

from cgbase_ai.algo_bus.models import AlgorithmMeta, AlgorithmStatus
from cgbase_ai.config import get_settings
from cgbase_ai.gpu_pool.models import (
    GPUDevice,
    InferenceRequest,
    InferenceResponse,
    ModelConfig,
    ModelFormat,
    ModelMeta,
    ModelStats,
    ModelStatus,
)


class TritonClient:
    """Triton Inference Server 客户端"""

    def __init__(
        self,
        grpc_url: str = None,
        http_url: str = None,
    ):
        settings = get_settings()
        self.grpc_url = grpc_url or settings.triton_url.replace("grpc://", "")
        self.http_url = http_url or settings.triton_http_url.replace("http://", "")

        self._grpc_client = None
        self._http_client = None
        self._models: Dict[str, ModelMeta] = {}
        self._stats: Dict[str, ModelStats] = {}

        logger.info(f"Triton 客户端初始化: grpc={self.grpc_url}, http={self.http_url}")

    async def connect(self) -> bool:
        """连接 Triton Server"""
        if not TRITON_AVAILABLE:
            logger.warning("Triton 不可用，使用模拟模式")
            return True

        try:
            # 创建 gRPC 客户端
            self._grpc_client = grpcclient.InferenceServerClient(
                url=self.grpc_url,
                verbose=False,
            )

            # 创建 HTTP 客户端
            self._http_client = httpclient.InferenceServerClient(
                url=self.http_url,
                verbose=False,
            )

            # 检查服务是否就绪
            is_live = await asyncio.to_thread(self._grpc_client.is_server_live)
            is_ready = await asyncio.to_thread(self._grpc_client.is_server_ready)

            logger.info(f"Triton Server 状态: live={is_live}, ready={is_ready}")
            return is_live and is_ready

        except Exception as e:
            logger.error(f"Triton 连接失败: {e}")
            return False

    async def disconnect(self) -> None:
        """断开连接"""
        if self._grpc_client:
            self._grpc_client.close()
        if self._http_client:
            self._http_client.close()
        logger.info("Triton 连接已关闭")

    # ==================== 模型管理 ====================

    async def list_models(self) -> List[ModelMeta]:
        """列出所有已加载模型"""
        if not TRITON_AVAILABLE:
            return []

        try:
            model_index = await asyncio.to_thread(self._grpc_client.get_model_repository_index)

            models = []
            for model in model_index.models:
                meta = ModelMeta(
                    model_id=f"{model.name}:{model.version}",
                    model_name=model.name,
                    model_version=model.version,
                    format=ModelFormat.PYTORCH,  # 需要查询实际格式
                    status=ModelStatus(model.state.lower()) if model.state else ModelStatus.NOT_FOUND,
                    config=ModelConfig(model_name=model.name),
                )
                models.append(meta)

            return models

        except Exception as e:
            logger.error(f"列出模型失败: {e}")
            return []

    async def get_model_config(self, model_name: str) -> Optional[ModelConfig]:
        """获取模型配置"""
        if not TRITON_AVAILABLE:
            return None

        try:
            config = await asyncio.to_thread(
                self._grpc_client.get_model_config,
                model_name,
            )

            return ModelConfig(
                model_name=config.config.name,
                model_version=config.config.version,
                max_batch_size=config.config.max_batch_size,
                dynamic_batching=config.config.dynamic_batching is not None,
                instance_count=len(config.config.instance_group),
            )

        except Exception as e:
            logger.warning(f"获取模型配置失败: {model_name} - {e}")
            return None

    async def load_model(
        self,
        model_name: str,
        model_version: str = "1",
        file_path: str = "",
        config: Optional[ModelConfig] = None,
    ) -> ModelMeta:
        """
        PY-02-005: 加载模型到 Triton

        支持热加载，无需重启服务
        """
        if not TRITON_AVAILABLE:
            # 模拟模式
            return ModelMeta(
                model_id=f"{model_name}:{model_version}",
                model_name=model_name,
                model_version=model_version,
                format=ModelFormat.PYTORCH,
                status=ModelStatus.READY,
                config=config or ModelConfig(model_name=model_name),
                file_path=file_path,
            )

        try:
            start_time = time.time()

            # 生成模型配置文件
            if config and file_path:
                await self._generate_model_config(file_path, config)

            # 调用 Triton 加载
            await asyncio.to_thread(
                self._grpc_client.load_model,
                model_name,
            )

            # 等待模型就绪
            is_ready = await self._wait_model_ready(model_name, timeout=60)

            load_duration = (time.time() - start_time) * 1000

            if is_ready:
                meta = ModelMeta(
                    model_id=f"{model_name}:{model_version}",
                    model_name=model_name,
                    model_version=model_version,
                    format=config.format if config else ModelFormat.PYTORCH,
                    status=ModelStatus.READY,
                    config=config or await self.get_model_config(model_name),
                    file_path=file_path,
                    loaded_at=datetime.utcnow(),
                    load_duration_ms=load_duration,
                )

                self._models[meta.model_id] = meta
                logger.info(f"模型加载成功: {model_name}@{model_version}, 耗时 {load_duration:.2f}ms")
                return meta
            else:
                raise RuntimeError(f"模型加载超时: {model_name}")

        except Exception as e:
            logger.error(f"模型加载失败: {model_name} - {e}")
            raise

    async def unload_model(self, model_name: str, model_version: str = "1") -> bool:
        """
        PY-02-005: 卸载模型

        支持热卸载
        """
        if not TRITON_AVAILABLE:
            return True

        try:
            await asyncio.to_thread(self._grpc_client.unload_model, model_name)

            model_id = f"{model_name}:{model_version}"
            self._models.pop(model_id, None)

            logger.info(f"模型卸载成功: {model_name}")
            return True

        except Exception as e:
            logger.error(f"模型卸载失败: {model_name} - {e}")
            return False

    async def _wait_model_ready(self, model_name: str, timeout: int = 60) -> bool:
        """等待模型就绪"""
        start = time.time()
        while time.time() - start < timeout:
            try:
                is_ready = await asyncio.to_thread(
                    self._grpc_client.is_model_ready,
                    model_name,
                )
                if is_ready:
                    return True
                await asyncio.sleep(1)
            except Exception:
                await asyncio.sleep(1)

        return False

    async def _generate_model_config(self, model_path: str, config: ModelConfig) -> None:
        """生成 Triton 模型配置文件"""
        config_path = Path(model_path) / "config.pbtxt"

        config_content = f"""
name: "{config.model_name}"
max_batch_size: {config.max_batch_size}
"""

        if config.dynamic_batching:
            config_content += f"""
dynamic_batching {{
    preferred_batch_size: {config.preferred_batch_size}
    max_queue_delay_microseconds: {config.max_queue_delay_ms * 1000}
}}
"""

        # 根据格式添加平台配置
        if config.format == ModelFormat.PYTORCH:
            config_content += """
backend: "pytorch"
"""
        elif config.format == ModelFormat.ONNX:
            config_content += """
platform: "onnxruntime_onnx"
"""
        elif config.format == ModelFormat.TENSORRT:
            config_content += """
platform: "tensorrt_plan"
"""

        config_path.write_text(config_content)

    # ==================== 推理执行 ====================

    async def infer(
        self,
        request: InferenceRequest,
    ) -> InferenceResponse:
        """执行推理"""
        request_id = str(uuid.uuid4())
        start_time = time.time()

        if not TRITON_AVAILABLE:
            # 模拟推理
            latency = 50.0
            return InferenceResponse(
                request_id=request_id,
                model_name=request.model_name,
                model_version=request.model_version or "1",
                outputs={"result": np.zeros((1, 10))},
                latency_ms=latency,
                status="success",
            )

        try:
            # 构建 Triton 输入
            inputs = []
            for name, data in request.inputs.items():
                if isinstance(data, np.ndarray):
                    input_tensor = grpcclient.InferInput(name, data.shape, "FP32")
                    input_tensor.set_data_from_numpy(data)
                    inputs.append(input_tensor)
                else:
                    # 转换为 numpy
                    arr = np.array(data, dtype=np.float32)
                    input_tensor = grpcclient.InferInput(name, arr.shape, "FP32")
                    input_tensor.set_data_from_numpy(arr)
                    inputs.append(input_tensor)

            # 构建输出
            model_config = await self.get_model_config(request.model_name)
            outputs = []
            if model_config and model_config.output_names:
                for name in model_config.output_names:
                    outputs.append(grpcclient.InferRequestedOutput(name))
            else:
                # 默认输出
                outputs.append(grpcclient.InferRequestedOutput("output"))

            # 执行推理
            result = await asyncio.to_thread(
                self._grpc_client.infer,
                request.model_name,
                inputs,
                outputs=outputs,
                model_version=request.model_version,
                timeout=request.timeout_ms / 1000,
            )

            latency_ms = (time.time() - start_time) * 1000

            # 解析输出
            output_data = {}
            for output in result:
                output_data[output.name] = output.as_numpy()

            # 记录统计
            self._record_stats(request.model_name, request.model_version, True, latency_ms)

            return InferenceResponse(
                request_id=request_id,
                model_name=request.model_name,
                model_version=request.model_version or result.model_version,
                outputs=output_data,
                latency_ms=latency_ms,
                status="success",
            )

        except Exception as e:
            latency_ms = (time.time() - start_time) * 1000
            self._record_stats(request.model_name, request.model_version, False, latency_ms)

            return InferenceResponse(
                request_id=request_id,
                model_name=request.model_name,
                model_version=request.model_version,
                outputs={},
                latency_ms=latency_ms,
                status="error",
                error=str(e),
            )

    def _record_stats(self, model_name: str, version: str, success: bool, latency: float) -> None:
        """记录推理统计"""
        key = f"{model_name}:{version}"
        if key not in self._stats:
            self._stats[key] = ModelStats(model_name=model_name, model_version=version)

        stats = self._stats[key]
        stats.total_requests += 1
        if success:
            stats.success_requests += 1
        else:
            stats.failed_requests += 1

        # 更新平均延迟
        stats.avg_latency_ms = (
            stats.avg_latency_ms * (stats.total_requests - 1) + latency
        ) / stats.total_requests

    async def get_stats(self, model_name: str) -> Optional[ModelStats]:
        """获取模型统计"""
        return self._stats.get(f"{model_name}:1")

    # ==================== GPU 资源 ====================

    async def get_gpu_devices(self) -> List[GPUDevice]:
        """PY-02-007: 获取 GPU 设备信息"""
        if not TRITON_AVAILABLE:
            return []

        try:
            # Triton 通过 HTTP 获取系统信息
            system_info = await asyncio.to_thread(self._http_client.get_system_info)

            devices = []
            # 解析 GPU 信息
            if hasattr(system_info, "gpu_devices"):
                for i, gpu in enumerate(system_info.gpu_devices):
                    devices.append(
                        GPUDevice(
                            device_id=i,
                            name=gpu.name,
                            memory_total=gpu.memory_total,
                            memory_used=gpu.memory_used,
                            memory_free=gpu.memory_total - gpu.memory_used,
                            utilization=gpu.utilization,
                        )
                    )

            return devices

        except Exception as e:
            logger.warning(f"获取 GPU 信息失败: {e}")
            return []


class GPUResourcePool:
    """PY-02-006: GPU 资源池化管理"""

    def __init__(self, triton_client: TritonClient):
        self.client = triton_client
        self._devices: List[GPUDevice] = []
        self._model_assignments: Dict[str, List[int]] = {}  # model_id -> device_ids

    async def initialize(self) -> None:
        """初始化 GPU 池"""
        self._devices = await self.client.get_gpu_devices()
        logger.info(f"GPU 池初始化完成，共 {len(self._devices)} 个设备")

    async def assign_model(self, model_name: str, preferred_devices: List[int] = None) -> List[int]:
        """为模型分配 GPU 设备"""
        if not self._devices:
            return []

        if preferred_devices:
            # 检查设备是否可用
            available = [d for d in preferred_devices if d < len(self._devices)]
            if available:
                return available

        # 自动选择负载最低的设备
        device_loads = []
        for device in self._devices:
            load = device.memory_used / device.memory_total
            device_loads.append((device.device_id, load))

        # 按负载排序
        device_loads.sort(key=lambda x: x[1])

        # 选择负载最低的设备
        assigned = [device_loads[0][0]]
        self._model_assignments[model_name] = assigned

        logger.info(f"模型 {model_name} 分配到 GPU {assigned}")
        return assigned

    async def get_pool_status(self) -> Dict[str, Any]:
        """获取池状态"""
        return {
            "devices": [d.model_dump() for d in self._devices],
            "model_assignments": self._model_assignments,
        }