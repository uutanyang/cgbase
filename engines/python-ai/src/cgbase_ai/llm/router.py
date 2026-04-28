"""PY-09~12 大模型与智能交互 API 路由"""

from typing import Any, Dict, List, Optional

from fastapi import APIRouter, HTTPException, status
from loguru import logger

from cgbase_ai.llm.config import LLMProvider, ProviderConfig, get_llm_settings
from cgbase_ai.llm.models import (
    ChatMessage,
    ChatRequest,
    ChatResponse,
    MessageRole,
    ProviderStatus,
)
from cgbase_ai.llm.gateway import get_gateway, LLMGateway

router = APIRouter()


# ==================== PY-09 大模型统一接入 ====================


@router.post("/chat", response_model=ChatResponse)
async def chat(request: ChatRequest):
    """
    PY-09-006: 统一聊天接口

    支持 Qwen, DeepSeek, GLM, OpenAI, Claude 等所有主流模型
    """
    gateway = get_gateway()
    return await gateway.chat(request)


@router.post("/chat/stream")
async def stream_chat(request: ChatRequest):
    """
    PY-09-001~004: 流式输出

    SSE 流式返回
    """
    from fastapi.responses import StreamingResponse
    import json

    gateway = get_gateway()

    async def generate():
        chunks = await gateway.stream_chat(request)
        for chunk in chunks:
            data = json.dumps({
                "request_id": chunk.request_id,
                "content": chunk.content,
                "finish_reason": chunk.finish_reason,
            })
            yield f"data: {data}\n\n"

    return StreamingResponse(generate(), media_type="text/event-stream")


@router.get("/providers")
async def list_providers():
    """
    PY-09-007: 查询所有模型提供商状态
    """
    gateway = get_gateway()
    all_providers = gateway.list_all_providers()

    return {
        "providers": [
            {
                "name": p.value,
                "status": s,
                "is_default": p == gateway.get_default_provider(),
            }
            for p, s in all_providers.items()
        ],
        "default": gateway.get_default_provider().value,
        "enabled": [p.value for p in gateway.list_providers()],
    }


@router.get("/providers/enabled")
async def list_enabled_providers():
    """
    查询已启用的提供商
    """
    gateway = get_gateway()
    return {"providers": [p.value for p in gateway.list_providers()]}


@router.post("/providers/default")
async def set_default_provider(provider: str):
    """
    PY-09-007: 设置默认提供商

    Args:
        provider: 提供商名称 (qwen, deepseek, openai, anthropic 等)
    """
    gateway = get_gateway()

    try:
        provider_enum = LLMProvider(provider.lower())
    except ValueError:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail=f"未支持的提供商: {provider}",
        )

    success = gateway.set_default_provider(provider_enum)

    if not success:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail=f"提供商 {provider} 未启用或配置无效",
        )

    return {
        "status": "ok",
        "default_provider": provider,
        "message": f"默认提供商已切换为 {provider}",
    }


@router.get("/providers/{provider}/config")
async def get_provider_config(provider: str):
    """
    获取指定提供商的配置信息
    """
    try:
        provider_enum = LLMProvider(provider.lower())
    except ValueError:
        raise HTTPException(
            status_code=status.HTTP_400_BAD_REQUEST,
            detail=f"未支持的提供商: {provider}",
        )

    gateway = get_gateway()
    config = gateway.get_provider_config(provider_enum)

    if config is None:
        raise HTTPException(
            status_code=status.HTTP_404_NOT_FOUND,
            detail=f"提供商 {provider} 未配置",
        )

    return {
        "provider": config.provider.value,
        "default_model": config.default_model,
        "base_url": config.base_url,
        "supports_streaming": config.supports_streaming,
        "supports_tools": config.supports_tools,
        "supports_vision": config.supports_vision,
        "enabled": config.enabled,
        # 不返回 API Key
    }


@router.get("/providers/health")
async def health_check():
    """
    健康检查所有启用的提供商
    """
    gateway = get_gateway()
    results = await gateway.health_check()

    return {
        "status": "ok",
        "providers": [
            {
                "provider": r.provider.value,
                "available": r.available,
                "latency_ms": r.latency_ms,
                "error": r.error,
            }
            for r in results.values()
        ],
    }


@router.post("/providers/compare")
async def compare_providers(request: ChatRequest):
    """
    多提供商对比测试

    同时向多个提供商发送相同请求，对比响应质量、延迟、成本
    """
    gateway = get_gateway()
    results = await gateway.compare_providers(request)

    return {
        "request": {
            "messages": [{"role": m.role.value, "content": m.content} for m in request.messages],
            "model": request.model,
        },
        "results": [
            {
                "provider": r.provider.value,
                "model": r.model,
                "content": r.message.content,
                "latency_ms": r.latency_ms,
                "tokens": r.usage,
            }
            for r in results.values()
        ],
    }


@router.post("/reload")
async def reload_config():
    """
    重新加载配置

    从环境变量重新加载所有提供商配置
    """
    gateway = get_gateway()
    gateway.reload()

    return {
        "status": "ok",
        "message": "配置已重新加载",
        "providers": [p.value for p in gateway.list_providers()],
        "default": gateway.get_default_provider().value,
    }


@router.post("/tools/execute")
async def execute_tool(
    tool_name: str,
    arguments: Dict[str, Any],
):
    """
    工具调用
    """
    # TODO: 实现工具调用
    return {"tool": tool_name, "result": "执行结果"}


# ==================== PY-10~11 RAG 与 NL2SQL ====================


@router.post("/rag/query")
async def rag_query(request: Dict[str, Any]):
    """
    PY-10: Agentic RAG 查询

    混合检索 (向量 + 知识图谱)
    """
    try:
        from cgbase_ai.rag.engine import RAGEngine
        engine = RAGEngine()
        return await engine.query(request)
    except ImportError:
        return {"status": "error", "message": "RAG 模块未加载"}


@router.post("/rag/retrieve")
async def retrieve(request: Dict[str, Any]):
    """
    PY-10-002~004: 文档检索
    """
    try:
        from cgbase_ai.rag.engine import HybridRetriever
        retriever = HybridRetriever()
        return await retriever.search(request)
    except ImportError:
        return {"status": "error", "message": "RAG 模块未加载"}


@router.post("/nl2sql")
async def nl2sql(request: Dict[str, Any]):
    """
    PY-11: 自然语言转 SQL

    安全 SQL 生成
    """
    try:
        from cgbase_ai.llm.tools.nl2sql import NL2SQLPipeline
        pipeline = NL2SQLPipeline()
        return await pipeline.process(request)
    except ImportError:
        return {"status": "error", "message": "NL2SQL 模块未加载"}


# ==================== PY-12 政务材料智能预审 ====================


@router.post("/precheck")
async def precheck_material(request: Dict[str, Any]):
    """
    PY-12: 材料智能预审

    OCR + NLP + 规则引擎
    """
    try:
        from cgbase_ai.llm.tools.precheck import PrecheckEngine
        engine = PrecheckEngine()
        return await engine.precheck(request)
    except ImportError:
        return {"status": "error", "message": "预审模块未加载"}