"""CGBase Python AI Engine 主入口"""

import os
from contextlib import asynccontextmanager

from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware
from loguru import logger

from cgbase_ai.algo_bus.router import router as algo_router
from cgbase_ai.algo_bus.registry import AlgorithmRegistry
from cgbase_ai.gpu_pool.router import router as gpu_router
from cgbase_ai.formula.router import router as formula_router
from cgbase_ai.carbon.router import router as carbon_router
from cgbase_ai.remote_sensing.router import router as remote_sensing_router
from cgbase_ai.llm.router import router as llm_router
from cgbase_ai.rag.router import router as rag_router
from cgbase_ai.config import Settings

settings = Settings()


@asynccontextmanager
async def lifespan(app: FastAPI):
    """应用生命周期管理"""
    logger.info("CGBase AI Engine 启动中...")

    # 初始化算法注册中心
    registry = AlgorithmRegistry.get_instance()
    await registry.initialize()
    logger.info(f"算法注册中心初始化完成，已注册 {len(registry.list_algorithms())} 个算法")

    yield

    # 清理资源
    await registry.shutdown()
    logger.info("CGBase AI Engine 已关闭")


def create_app() -> FastAPI:
    """创建 FastAPI 应用"""
    app = FastAPI(
        title="CGBase AI Engine",
        description="能碳与自然资源一体化平台 - Python AI 引擎",
        version="0.1.0",
        lifespan=lifespan,
        docs_url="/docs",
        redoc_url="/redoc",
    )

    # CORS 中间件
    app.add_middleware(
        CORSMiddleware,
        allow_origins=settings.cors_origins,
        allow_credentials=True,
        allow_methods=["*"],
        allow_headers=["*"],
    )

    # 注册路由
    app.include_router(algo_router, prefix="/api/v1/algo", tags=["算法服务总线"])
    app.include_router(gpu_router, prefix="/api/v1/gpu", tags=["GPU资源池化"])
    app.include_router(formula_router, prefix="/api/v1/formula", tags=["公式编排引擎"])
    app.include_router(carbon_router, prefix="/api/v1/carbon", tags=["碳核算与因子库"])
    app.include_router(remote_sensing_router, prefix="/api/v1/remote-sensing", tags=["遥感影像处理"])
    app.include_router(llm_router, prefix="/api/v1/llm", tags=["大模型智能交互"])
    app.include_router(rag_router, prefix="/api/v1/rag", tags=["Agentic RAG"])

    # 健康检查
    @app.get("/health")
    async def health_check():
        return {"status": "healthy", "service": "cgbase-ai"}

    return app


app = create_app()


def main():
    """命令行入口"""
    import uvicorn

    port = int(os.getenv("CGBASE_AI_PORT", "8001"))
    uvicorn.run(
        "cgbase_ai.main:app",
        host="0.0.0.0",
        port=port,
        reload=True,
    )


if __name__ == "__main__":
    main()