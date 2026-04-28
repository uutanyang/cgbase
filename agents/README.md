# CGBase AI 智能体协同网

> 将底层五语言能力封装为 Tools，由多个专职 AI Agent 协商完成复杂政务/业务场景。

## 功能模块

| 模块 | 功能 | 任务编号 |
|------|------|----------|
| `orchestrator` | Multi-Agent 图编排器 | AG-01 |
| `agents/decision` | 决策分析 Agent | AG-02 |
| `agents/spatial` | 时空感知 Agent | AG-03 |
| `agents/builder` | 应用构建 Agent | AG-04 |
| `agents/aiops` | AIOps 运维 Agent | AG-05 |
| `intent-router` | 意图到 API 动态映射 | AG-06 |

## 性能指标

| 指标 | 目标 |
|------|------|
| Agent 意图理解延迟 | ≤500ms |
| 工具调用延迟 | 根据工具类型 |
| 多 Agent 协商延迟 | ≤2s |

## 目录结构

```
agents/
├── pyproject.toml           # 项目配置
├── src/
│   ├── __init__.py          # 包入口
│   ├── orchestrator/        # AG-01 Multi-Agent图编排器
│   │   ├── __init__.py
│   │   ├── core.py          # 编排器核心
│   │   ├── dag.py           # DAG 构建
│   │   └── execution.py     # 执行引擎
│   ├── agents/              # 专职 Agent
│   │   ├── __init__.py
│   │   ├── base.py          # Agent 基类
│   │   ├── decision/        # AG-02 决策分析
│   │   ├── spatial/         # AG-03 时空感知
│   │   ├── builder/         # AG-04 应用构建
│   │   └── aiops/           # AG-05 AIOps运维
│   └── intent-router/       # AG-06 意图到API动态映射
│       ├── __init__.py
│       └── core.py
└── tests/                   # 单元测试
```

## 使用示例

### Multi-Agent 编排

```python
from orchestrator import Orchestrator, DAGBuilder, ExecutionStrategy

# 创建编排器
orchestrator = Orchestrator()

# 构建 DAG
builder = DAGBuilder()
builder.add_node("analyze_intent", ExecutionStrategy.SERIAL)
builder.add_node("query_data", ExecutionStrategy.PARALLEL, dependencies=["analyze_intent"])
builder.add_node("generate_report", ExecutionStrategy.SERIAL, dependencies=["query_data"])

# 执行
result = await orchestrator.execute({"user_intent": "分析本月碳排放趋势"})
```

### 决策分析 Agent

```python
from agents import DecisionAgent

agent = DecisionAgent({"name": "decision_agent"})
result = await agent.execute({"intent": "帮我分析各部门能耗排名"})
```

### 意图路由

```python
from intent_router import IntentRouter

router = IntentRouter()
router.register_semantic_api(
    path="/api/users",
    method="GET",
    description="获取用户列表",
    semantic_tags=["用户", "查询"],
)

result = await router.route("查询所有用户")
```

## 安装与运行

```bash
cd agents
pip install -e .

# 运行测试
pytest tests/
```

## 许可证

Apache-2.0