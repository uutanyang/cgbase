"""Multi-Agent 编排器核心实现

基于 LangGraph 构建的有向无环图状态机编排引擎。
"""

from __future__ import annotations

import asyncio
from abc import ABC, abstractmethod
from enum import Enum
from typing import Any, Callable, Dict, List, Optional, Set, TypeVar
from uuid import uuid4

from langgraph.graph import StateGraph, END
from langgraph.checkpoint.memory import MemorySaver
from pydantic import BaseModel, Field

from cgbase_agents.blackboard import Blackboard, StateKey
from cgbase_agents.tools import ToolRegistry


class ExecutionStrategy(str, Enum):
    """执行策略"""
    PARALLEL = "parallel"      # 并行执行
    SERIAL = "serial"          # 串行执行
    CONDITIONAL = "conditional"  # 条件分支
    LOOP = "loop"              # 循环执行


class AgentRole(str, Enum):
    """Agent 角色"""
    DECISION = "decision"      # 决策分析
    SPATIAL = "spatial"        # 时空感知
    BUILDER = "builder"        # 应用构建
    AIOPS = "aiops"            # AIOps运维


class AgentConfig(BaseModel):
    """Agent 配置"""
    id: str = Field(default_factory=lambda: str(uuid4()))
    name: str
    role: AgentRole
    description: str = ""
    tools: List[str] = Field(default_factory=list)
    max_iterations: int = 10
    timeout_seconds: float = 30.0
    retry_count: int = 3


class DAGNode(BaseModel):
    """DAG 节点"""
    id: str = Field(default_factory=lambda: str(uuid4()))
    name: str
    agent_config: Optional[AgentConfig] = None
    execution_strategy: ExecutionStrategy = ExecutionStrategy.SERIAL
    dependencies: List[str] = Field(default_factory=list)  # 依赖节点 ID
    condition: Optional[str] = None  # 条件表达式 (用于条件分支)
    loop_condition: Optional[str] = None  # 循环条件
    max_loop_iterations: int = 10
    timeout_seconds: float = 30.0
    on_failure: Optional[str] = None  # 失败时的处理节点
    
    def __hash__(self) -> int:
        return hash(self.id)


class DAGEdge(BaseModel):
    """DAG 边"""
    source_id: str
    target_id: str
    condition: Optional[str] = None  # 条件表达式
    label: Optional[str] = None


class ExecutionResult(BaseModel):
    """执行结果"""
    node_id: str
    success: bool
    output: Dict[str, Any] = Field(default_factory=dict)
    error: Optional[str] = None
    duration_ms: float = 0.0
    timestamp: str = ""


class OrchestratorConfig(BaseModel):
    """编排器配置"""
    max_parallel_tasks: int = 5
    default_timeout: float = 30.0
    enable_checkpointing: bool = True
    checkpoint_interval: int = 100
    retry_on_failure: bool = True
    max_retries: int = 3


class Orchestrator:
    """Multi-Agent 编排器
    
    基于 LangGraph 的 DAG 状态机，支持:
    - 并行执行多个 Agent
    - 串行执行任务链
    - 条件分支路径选择
    - 循环执行直到条件满足
    - 全局黑板状态共享
    """
    
    def __init__(
        self,
        config: Optional[OrchestratorConfig] = None,
        blackboard: Optional[Blackboard] = None,
        tool_registry: Optional[ToolRegistry] = None,
    ):
        self.config = config or OrchestratorConfig()
        self.blackboard = blackboard or Blackboard()
        self.tool_registry = tool_registry or ToolRegistry()
        
        # DAG 相关
        self.nodes: Dict[str, DAGNode] = {}
        self.edges: Dict[str, List[DAGEdge]] = {}  # source_id -> edges
        self.entry_nodes: Set[str] = set()
        
        # LangGraph 状态图
        self._graph: Optional[StateGraph] = None
        self._checkpointer = MemorySaver() if self.config.enable_checkpointing else None
        
        # 执行状态
        self._execution_id: Optional[str] = None
        self._results: Dict[str, ExecutionResult] = {}
    
    def add_node(self, node: DAGNode) -> str:
        """添加节点到 DAG"""
        self.nodes[node.id] = node
        
        # 如果没有依赖，则作为入口节点
        if not node.dependencies:
            self.entry_nodes.add(node.id)
        
        return node.id
    
    def add_edge(self, edge: DAGEdge) -> None:
        """添加边到 DAG"""
        if edge.source_id not in self.edges:
            self.edges[edge.source_id] = []
        self.edges[edge.source_id].append(edge)
    
    def connect_nodes(
        self,
        source_id: str,
        target_id: str,
        condition: Optional[str] = None,
        label: Optional[str] = None,
    ) -> DAGEdge:
        """连接两个节点"""
        edge = DAGEdge(
            source_id=source_id,
            target_id=target_id,
            condition=condition,
            label=label,
        )
        self.add_edge(edge)
        
        # 更新目标节点的依赖
        if target_id in self.nodes:
            self.nodes[target_id].dependencies.append(source_id)
        
        return edge
    
    def build_graph(self) -> StateGraph:
        """构建 LangGraph 状态图"""
        # 定义状态结构
        from typing import TypedDict
        
        class AgentState(TypedDict):
            blackboard: Dict[str, Any]
            results: Dict[str, Dict[str, Any]]
            current_node: Optional[str]
            iteration_count: int
        
        # 创建状态图
        graph = StateGraph(AgentState)
        
        # 添加节点
        for node_id, node in self.nodes.items():
            graph.add_node(node.name, self._create_node_executor(node))
        
        # 设置入口
        entry_node = next(iter(self.entry_nodes)) if self.entry_nodes else None
        if entry_node:
            graph.set_entry_point(self.nodes[entry_node].name)
        
        # 添加边
        for source_id, edges in self.edges.items():
            source_name = self.nodes[source_id].name
            
            for edge in edges:
                if edge.target_id == "END":
                    graph.add_edge(source_name, END)
                elif edge.condition:
                    # 条件边
                    target_name = self.nodes[edge.target_id].name
                    graph.add_conditional_edges(
                        source_name,
                        self._create_condition_checker(edge.condition),
                        {True: target_name, False: END},
                    )
                else:
                    target_name = self.nodes[edge.target_id].name
                    graph.add_edge(source_name, target_name)
        
        self._graph = graph.compile(
            checkpointer=self._checkpointer if self.config.enable_checkpointing else None
        )
        
        return self._graph
    
    def _create_node_executor(self, node: DAGNode) -> Callable:
        """创建节点执行函数"""
        async def execute(state: Dict[str, Any]) -> Dict[str, Any]:
            start_time = asyncio.get_event_loop().time()
            
            try:
                # 更黑板状态
                self.blackboard.update(state.get("blackboard", {}))
                self.blackboard.set(StateKey.CURRENT_NODE, node.id)
                
                # 根据执行策略执行
                if node.execution_strategy == ExecutionStrategy.PARALLEL:
                    result = await self._execute_parallel(node, state)
                elif node.execution_strategy == ExecutionStrategy.CONDITIONAL:
                    result = await self._execute_conditional(node, state)
                elif node.execution_strategy == ExecutionStrategy.LOOP:
                    result = await self._execute_loop(node, state)
                else:
                    result = await self._execute_serial(node, state)
                
                # 记录结果
                duration_ms = (asyncio.get_event_loop().time() - start_time) * 1000
                execution_result = ExecutionResult(
                    node_id=node.id,
                    success=True,
                    output=result,
                    duration_ms=duration_ms,
                    timestamp=str(asyncio.get_event_loop().time()),
                )
                self._results[node.id] = execution_result
                
                # 更新状态
                state["results"][node.id] = result
                state["blackboard"] = self.blackboard.to_dict()
                state["current_node"] = node.id
                
                return state
                
            except Exception as e:
                duration_ms = (asyncio.get_event_loop().time() - start_time) * 1000
                execution_result = ExecutionResult(
                    node_id=node.id,
                    success=False,
                    error=str(e),
                    duration_ms=duration_ms,
                    timestamp=str(asyncio.get_event_loop().time()),
                )
                self._results[node.id] = execution_result
                
                # 失败处理
                if node.on_failure and node.on_failure in self.nodes:
                    return await self._create_node_executor(self.nodes[node.on_failure])(state)
                
                raise
        
        return execute
    
    async def _execute_serial(self, node: DAGNode, state: Dict[str, Any]) -> Dict[str, Any]:
        """串行执行"""
        if not node.agent_config:
            return {}
        
        # 获取 Agent 并执行
        agent = self._get_agent(node.agent_config)
        input_data = self.blackboard.get_relevant_state(node.agent_config.tools)
        
        result = await agent.execute(input_data, timeout=node.timeout_seconds)
        self.blackboard.update(result)
        
        return result
    
    async def _execute_parallel(self, node: DAGNode, state: Dict[str, Any]) -> Dict[str, Any]:
        """并行执行"""
        # 获取所有子节点 (依赖当前节点的)
        child_nodes = [
            self.nodes[edge.target_id] 
            for edges in self.edges.get(node.id, [])
            for edge in edges
            if edge.target_id in self.nodes
        ]
        
        # 并行执行
        tasks = [
            self._execute_serial(child, state)
            for child in child_nodes[:self.config.max_parallel_tasks]
        ]
        
        results = await asyncio.gather(*tasks, return_exceptions=True)
        
        # 聚合结果
        aggregated = {}
        for i, result in enumerate(results):
            if isinstance(result, Exception):
                continue
            aggregated[child_nodes[i].id] = result
        
        return aggregated
    
    async def _execute_conditional(self, node: DAGNode, state: Dict[str, Any]) -> Dict[str, Any]:
        """条件分支执行"""
        if not node.condition:
            return await self._execute_serial(node, state)
        
        # 评估条件
        condition_result = self._evaluate_condition(node.condition, state)
        
        # 选择分支
        edges = self.edges.get(node.id, [])
        for edge in edges:
            if edge.condition == condition_result:
                if edge.target_id in self.nodes:
                    return await self._create_node_executor(self.nodes[edge.target_id])(state)
        
        return {}
    
    async def _execute_loop(self, node: DAGNode, state: Dict[str, Any]) -> Dict[str, Any]:
        """循环执行"""
        iteration = state.get("iteration_count", 0)
        max_iterations = node.max_loop_iterations
        
        results = []
        while iteration < max_iterations:
            # 执行节点
            result = await self._execute_serial(node, state)
            results.append(result)
            
            # 检查循环条件
            if node.loop_condition:
                should_continue = self._evaluate_condition(node.loop_condition, state)
                if not should_continue:
                    break
            
            iteration += 1
            state["iteration_count"] = iteration
        
        return {"iterations": iteration, "results": results}
    
    def _create_condition_checker(self, condition: str) -> Callable:
        """创建条件检查函数"""
        def checker(state: Dict[str, Any]) -> bool:
            return self._evaluate_condition(condition, state)
        return checker
    
    def _evaluate_condition(self, condition: str, state: Dict[str, Any]) -> bool:
        """评估条件表达式"""
        # 简化实现: 支持 blackboard 状态检查
        # 例如: "blackboard.success == True"
        try:
            blackboard = state.get("blackboard", {})
            
            # 基本条件解析
            if "==" in condition:
                left, right = condition.split("==")
                left = left.strip()
                right = right.strip()
                
                if left.startswith("blackboard."):
                    key = left.replace("blackboard.", "")
                    value = blackboard.get(key)
                    return str(value) == right
            
            return False
        except Exception:
            return False
    
    def _get_agent(self, config: AgentConfig):
        """获取 Agent 实例"""
        from cgbase_agents.agents import get_agent_by_role
        return get_agent_by_role(config.role, config)
    
    async def execute(
        self,
        initial_state: Optional[Dict[str, Any]] = None,
        execution_id: Optional[str] = None,
    ) -> Dict[str, Any]:
        """执行编排图"""
        if not self._graph:
            self.build_graph()
        
        self._execution_id = execution_id or str(uuid4())
        
        # 初始化状态
        state = {
            "blackboard": initial_state or {},
            "results": {},
            "current_node": None,
            "iteration_count": 0,
        }
        
        self.blackboard.update(state["blackboard"])
        
        # 执行图
        try:
            final_state = await self._graph.ainvoke(
                state,
                config={"configurable": {"thread_id": self._execution_id}},
            )
            return final_state
        except Exception as e:
            return {
                "success": False,
                "error": str(e),
                "results": {r.node_id: r.dict() for r in self._results.values()},
            }
    
    def get_execution_results(self) -> Dict[str, ExecutionResult]:
        """获取执行结果"""
        return self._results
    
    def visualize(self) -> str:
        """生成可视化表示"""
        lines = ["digraph AgentDAG {", "  rankdir=LR;"]
        
        for node in self.nodes.values():
            shape = "box" if node.agent_config else "diamond"
            color = "blue" if node.execution_strategy == ExecutionStrategy.PARALLEL else "black"
            lines.append(f'  "{node.name}" [shape={shape}, color={color}];')
        
        for source_id, edges in self.edges.items():
            source_name = self.nodes[source_id].name
            for edge in edges:
                if edge.target_id == "END":
                    lines.append(f'  "{source_name}" -> "END";')
                else:
                    target_name = self.nodes[edge.target_id].name
                    label = f' label="{edge.label or ""}"' if edge.label else ""
                    lines.append(f'  "{source_name}" -> "{target_name}"{label};')
        
        lines.append("}")
        return "\n".join(lines)