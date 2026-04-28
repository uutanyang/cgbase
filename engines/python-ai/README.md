# CGBase Python AI Engine

> 平台的大脑，负责理解人类意图、看懂图文、计算复杂科学模型。

## 模块结构

```
src/
├── algo_bus/            # PY-01 统一算法服务总线
├── gpu_pool/            # PY-02 GPU资源池化与热加载
├── formula/             # PY-03 可视化公式编排引擎
├── carbon/              # PY-04~05 国标碳核算模型与因子库
├── remote_sensing/      # PY-06~08 遥感影像处理与AI
├── llm/                 # PY-09~12 大模型与智能交互
└── rag/                 # PY-10 Agentic RAG检索引擎
```

## 快速开始

```bash
# 安装依赖
pip install -e ".[dev]"

# 启动服务
cgbase-ai

# 或使用 uvicorn
uvicorn cgbase_ai.main:app --reload --port 8001
```

## 环境变量

| 变量名 | 说明 | 默认值 |
|:---|:---|:---|
| `CGBASE_AI_PORT` | 服务端口 | 8001 |
| `CGBASE_AI_REDIS_URL` | Redis 连接 | redis://localhost:6379 |
| `CGBASE_AI_TRITON_URL` | Triton 服务地址 | grpc://localhost:8001 |
| `CGBASE_AI_DB_URL` | 数据库连接 | postgresql://... |

## API 文档

启动服务后访问：
- Swagger UI: http://localhost:8001/docs
- ReDoc: http://localhost:8001/redoc