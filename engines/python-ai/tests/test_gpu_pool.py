"""PY-02 GPU 资源池化单元测试"""

import pytest
from unittest.mock import AsyncMock, MagicMock, patch

from cgbase_ai.gpu_pool.models import (
    GPUDevice,
    InferenceRequest,
    ModelConfig,
    ModelFormat,
    ModelMeta,
    ModelStats,
    ModelStatus,
)
from cgbase_ai.gpu_pool.triton_client import GPUResourcePool, TritonClient


@pytest.fixture
def mock_triton_client():
    """Mock Triton 客户端"""
    client = TritonClient(grpc_url="localhost:8001", http_url="localhost:8000")
    return client


@pytest.fixture
def mock_gpu_pool(mock_triton_client):
    """Mock GPU 池"""
    return GPUResourcePool(mock_triton_client)


class TestTritonClient:
    """Triton 客户端测试"""

    @pytest.mark.asyncio
    async def test_connect(self, mock_triton_client):
        """PY-02-001: 测试 Triton 连接"""
        # Triton 不可用时应返回 True (模拟模式)
        result = await mock_triton_client.connect()
        assert result is True

    @pytest.mark.asyncio
    async def test_list_models(self, mock_triton_client):
        """PY-02-002: 测试列出模型"""
        models = await mock_triton_client.list_models()
        # Triton 不可用时返回空列表
        assert isinstance(models, list)

    @pytest.mark.asyncio
    async def test_infer_mock(self, mock_triton_client):
        """PY-02-003: 测试推理 (模拟模式)"""
        request = InferenceRequest(
            model_name="test_model",
            inputs={"input": [[1.0, 2.0, 3.0]]},
        )

        response = await mock_triton_client.infer(request)

        assert response.status == "success"
        assert response.model_name == "test_model"
        assert response.latency_ms > 0


class TestModelConfig:
    """模型配置测试"""

    def test_model_config_creation(self):
        """PY-02-002: 测试模型配置创建"""
        config = ModelConfig(
            model_name="test_model",
            format=ModelFormat.PYTORCH,
            max_batch_size=32,
            dynamic_batching=True,
        )

        assert config.model_name == "test_model"
        assert config.format == ModelFormat.PYTORCH
        assert config.max_batch_size == 32

    def test_model_config_onnx(self):
        """PY-02-004: 测试 ONNX 配置"""
        config = ModelConfig(
            model_name="onnx_model",
            format=ModelFormat.ONNX,
            max_batch_size=16,
            gpu_device_ids=[0, 1],
        )

        assert config.format == ModelFormat.ONNX
        assert len(config.gpu_device_ids) == 2


class TestGPUDevice:
    """GPU 设备测试"""

    def test_gpu_device_creation(self):
        """PY-02-007: 测试 GPU 设备信息"""
        device = GPUDevice(
            device_id=0,
            name="NVIDIA A100",
            memory_total=40960,
            memory_used=8192,
            memory_free=32768,
            utilization=50.0,
            temperature=45.0,
        )

        assert device.device_id == 0
        assert device.memory_total == 40960
        assert device.utilization == 50.0


class TestModelMeta:
    """模型元数据测试"""

    def test_model_meta_creation(self):
        """PY-02-002: 测试模型元数据"""
        meta = ModelMeta(
            model_id="test_model:1",
            model_name="test_model",
            model_version="1",
            format=ModelFormat.PYTORCH,
            status=ModelStatus.READY,
            config=ModelConfig(model_name="test_model"),
        )

        assert meta.model_id == "test_model:1"
        assert meta.status == ModelStatus.READY


class TestGPUResourcePool:
    """GPU 资源池测试"""

    @pytest.mark.asyncio
    async def test_initialize(self, mock_gpu_pool):
        """PY-02-006: 测试 GPU 池初始化"""
        await mock_gpu_pool.initialize()
        # Triton 不可用时不加载设备
        assert len(mock_gpu_pool._devices) == 0

    @pytest.mark.asyncio
    async def test_assign_model_no_devices(self, mock_gpu_pool):
        """PY-02-006: 测试无设备时的模型分配"""
        devices = await mock_gpu_pool.assign_model("test_model")
        # 无设备时返回空列表
        assert devices == []


class TestInferenceRequest:
    """推理请求测试"""

    def test_inference_request_creation(self):
        """测试推理请求"""
        request = InferenceRequest(
            model_name="test_model",
            model_version="1",
            inputs={"input": [[1.0, 2.0]]},
            timeout_ms=5000,
        )

        assert request.model_name == "test_model"
        assert request.timeout_ms == 5000


# 运行测试
if __name__ == "__main__":
    pytest.main([__file__, "-v"])