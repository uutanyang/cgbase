"""CGBase AI 智能体协同网

将底层五语言能力封装为 Tools，由多个专职 AI Agent 协商完成复杂政务/业务场景。
"""

__version__ = "0.1.0"

# AG-01 Multi-Agent 编排器
from orchestrator import Orchestrator, DAGBuilder, ExecutionStrategy

# AG-02~05 专职 Agent
from agents import DecisionAgent, SpatialAgent, BuilderAgent, AIOpsAgent

# AG-06 意图路由
from intent_router import IntentRouter

__all__ = [
    "Orchestrator",
    "DAGBuilder",
    "ExecutionStrategy",
    "DecisionAgent",
    "SpatialAgent",
    "BuilderAgent",
    "AIOpsAgent",
    "IntentRouter",
]