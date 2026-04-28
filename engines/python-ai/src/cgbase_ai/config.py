"""CGBase AI Engine 配置"""

from functools import lru_cache
from typing import List

from pydantic_settings import BaseSettings, SettingsConfigDict


class Settings(BaseSettings):
    """应用配置"""

    model_config = SettingsConfigDict(
        env_prefix="CGBASE_AI_",
        env_file=".env",
        env_file_encoding="utf-8",
        extra="ignore",
    )

    # 服务配置
    service_name: str = "cgbase-ai"
    service_port: int = 8001
    debug: bool = False

    # CORS 配置
    cors_origins: List[str] = ["*"]

    # Redis 配置
    redis_url: str = "redis://localhost:6379/0"

    # 数据库配置
    db_url: str = "postgresql://postgres:postgres@localhost:5432/cgbase_ai"

    # Triton 配置
    triton_url: str = "grpc://localhost:8001"
    triton_http_url: str = "http://localhost:8000"

    # LLM 配置
    llm_provider: str = "qwen"  # qwen, deepseek, glm, local
    llm_api_key: str = ""
    llm_base_url: str = ""

    # 向量数据库配置
    milvus_host: str = "localhost"
    milvus_port: int = 19530

    # Neo4j 配置
    neo4j_uri: str = "bolt://localhost:7687"
    neo4j_user: str = "neo4j"
    neo4j_password: str = "password"

    # GPU 配置
    gpu_enabled: bool = True
    gpu_device_ids: List[int] = [0]


@lru_cache
def get_settings() -> Settings:
    """获取配置单例"""
    return Settings()