"""DAG 构建器

支持有向无环图的构建、验证和可视化。
"""

from __future__ import annotations

from collections import defaultdict, deque
from typing import Dict, List, Optional, Set, Tuple

from pydantic import BaseModel

from cgbase_agents.orchestrator.core import DAGNode, DAGEdge, ExecutionStrategy


class DAGValidationError(Exception):
    """DAG 验证错误"""
    pass


class DAGBuilder:
    """DAG 构建器
    
    功能:
    - 节点添加与配置
    - 边连接与条件设置
    - DAG 验证 (无环检查)
    - 执行顺序计算
    """
    
    def __init__(self):
        self.nodes: Dict[str, DAGNode] = {}
        self.edges: Dict[str, List[DAGEdge]] = defaultdict(list)
        self.node_order: List[str] = []
    
    def add_node(
        self,
        name: str,
        execution_strategy: ExecutionStrategy = ExecutionStrategy.SERIAL,
        dependencies: Optional[List[str]] = None,
        condition: Optional[str] = None,
        timeout_seconds: float = 30.0,
    ) -> DAGNode:
        """添加节点"""
        node = DAGNode(
            name=name,
            execution_strategy=execution_strategy,
            dependencies=dependencies or [],
            condition=condition,
            timeout_seconds=timeout_seconds,
        )
        self.nodes[node.id] = node
        return node
    
    def add_agent_node(
        self,
        name: str,
        agent_config: Dict,
        execution_strategy: ExecutionStrategy = ExecutionStrategy.SERIAL,
        dependencies: Optional[List[str]] = None,
    ) -> DAGNode:
        """添加 Agent 节点"""
        from cgbase_agents.orchestrator.core import AgentConfig
        
        config = AgentConfig(**agent_config)
        node = DAGNode(
            name=name,
            agent_config=config,
            execution_strategy=execution_strategy,
            dependencies=dependencies or [],
        )
        self.nodes[node.id] = node
        return node
    
    def connect(
        self,
        source_name: str,
        target_name: str,
        condition: Optional[str] = None,
        label: Optional[str] = None,
    ) -> Optional[DAGEdge]:
        """连接两个节点 (按名称)"""
        source_id = self._find_node_id_by_name(source_name)
        target_id = self._find_node_id_by_name(target_name)
        
        if not source_id or not target_id:
            return None
        
        edge = DAGEdge(
            source_id=source_id,
            target_id=target_id,
            condition=condition,
            label=label,
        )
        
        self.edges[source_id].append(edge)
        
        # 更新依赖
        if target_id in self.nodes:
            self.nodes[target_id].dependencies.append(source_id)
        
        return edge
    
    def connect_to_end(self, source_name: str) -> DAGEdge:
        """连接节点到结束"""
        source_id = self._find_node_id_by_name(source_name)
        if not source_id:
            raise ValueError(f"Node {source_name} not found")
        
        edge = DAGEdge(source_id=source_id, target_id="END")
        self.edges[source_id].append(edge)
        return edge
    
    def add_conditional_branch(
        self,
        source_name: str,
        true_target: str,
        false_target: str,
        condition: str,
    ) -> Tuple[DAGEdge, DAGEdge]:
        """添加条件分支"""
        true_edge = self.connect(source_name, true_target, condition=f"{condition}==True", label="true")
        false_edge = self.connect(source_name, false_target, condition=f"{condition}==False", label="false")
        return (true_edge, false_edge)
    
    def add_parallel_nodes(
        self,
        parent_name: str,
        children_names: List[str],
    ) -> List[DAGEdge]:
        """添加并行分支"""
        edges = []
        for child_name in children_names:
            edge = self.connect(parent_name, child_name)
            if edge:
                edges.append(edge)
        return edges
    
    def set_entry_point(self, name: str) -> None:
        """设置入口节点"""
        node_id = self._find_node_id_by_name(name)
        if not node_id:
            raise ValueError(f"Node {name} not found")
        
        # 清除其他入口节点的依赖
        for node in self.nodes.values():
            if node.id == node_id:
                node.dependencies = []
    
    def _find_node_id_by_name(self, name: str) -> Optional[str]:
        """按名称查找节点 ID"""
        for node in self.nodes.values():
            if node.name == name:
                return node.id
        return None
    
    def validate(self) -> bool:
        """验证 DAG
        
        检查:
        - 无环
        - 所有节点可达
        - 有入口节点
        """
        if not self.nodes:
            raise DAGValidationError("DAG has no nodes")
        
        # 检查环
        if self._has_cycle():
            raise DAGValidationError("DAG has cycles")
        
        # 检查入口节点
        entry_nodes = [n.id for n in self.nodes.values() if not n.dependencies]
        if not entry_nodes:
            raise DAGValidationError("DAG has no entry point")
        
        # 检查可达性
        reachable = self._get_reachable_nodes(entry_nodes[0])
        if len(reachable) != len(self.nodes):
            unreachable = set(self.nodes.keys()) - reachable
            raise DAGValidationError(f"Some nodes are unreachable: {unreachable}")
        
        return True
    
    def _has_cycle(self) -> bool:
        """检查是否有环"""
        visited = set()
        rec_stack = set()
        
        def dfs(node_id: str) -> bool:
            visited.add(node_id)
            rec_stack.add(node_id)
            
            for edge in self.edges.get(node_id, []):
                if edge.target_id == "END":
                    continue
                if edge.target_id not in visited:
                    if dfs(edge.target_id):
                        return True
                elif edge.target_id in rec_stack:
                    return True
            
            rec_stack.remove(node_id)
            return False
        
        for node_id in self.nodes:
            if node_id not in visited:
                if dfs(node_id):
                    return True
        
        return False
    
    def _get_reachable_nodes(self, start_id: str) -> Set[str]:
        """获取可达节点"""
        reachable = set()
        queue = deque([start_id])
        
        while queue:
            node_id = queue.popleft()
            reachable.add(node_id)
            
            for edge in self.edges.get(node_id, []):
                if edge.target_id != "END" and edge.target_id not in reachable:
                    queue.append(edge.target_id)
        
        return reachable
    
    def compute_execution_order(self) -> List[List[str]]:
        """计算执行顺序 (分层)"""
        # 拓扑排序分层
        levels: List[List[str]] = []
        visited = set()
        
        # 入口节点
        entry_nodes = [n.id for n in self.nodes.values() if not n.dependencies]
        if not entry_nodes:
            return []
        
        current_level = entry_nodes
        while current_level:
            levels.append(current_level)
            visited.update(current_level)
            
            next_level = []
            for node_id in current_level:
                for edge in self.edges.get(node_id, []):
                    if edge.target_id != "END" and edge.target_id not in visited:
                        # 检查依赖是否都已满足
                        target = self.nodes.get(edge.target_id)
                        if target:
                            deps_satisfied = all(d in visited for d in target.dependencies)
                            if deps_satisfied:
                                next_level.append(edge.target_id)
            
            # 去重
            current_level = list(set(next_level))
        
        return levels
    
    def get_node_dependencies(self, node_name: str) -> List[str]:
        """获取节点依赖"""
        node_id = self._find_node_id_by_name(node_name)
        if not node_id:
            return []
        
        return [self.nodes[d].name for d in self.nodes[node_id].dependencies]
    
    def build(self) -> Tuple[Dict[str, DAGNode], Dict[str, List[DAGEdge]]]:
        """构建并返回 DAG"""
        self.validate()
        self.node_order = [n for level in self.compute_execution_order() for n in level]
        return (self.nodes, dict(self.edges))
    
    def to_dict(self) -> Dict:
        """导出为字典"""
        return {
            "nodes": {node.id: node.dict() for node in self.nodes.values()},
            "edges": {
                source_id: [edge.dict() for edge in edges]
                for source_id, edges in self.edges.items()
            },
            "execution_order": self.node_order,
        }
    
    def from_dict(self, data: Dict) -> None:
        """从字典导入"""
        self.nodes = {
            node_id: DAGNode(**node_data)
            for node_id, node_data in data.get("nodes", {}).items()
        }
        
        self.edges = defaultdict(list)
        for source_id, edges_data in data.get("edges", {}).items():
            self.edges[source_id] = [DAGEdge(**edge_data) for edge_data in edges_data]
        
        self.node_order = data.get("execution_order", [])
    
    def visualize_ascii(self) -> str:
        """ASCII 可视化"""
        lines = []
        levels = self.compute_execution_order()
        
        for i, level in enumerate(levels):
            level_str = "  ".join(self.nodes[n].name for n in level)
            lines.append(f"Level {i}: {level_str}")
            
            if i < len(levels) - 1:
                lines.append("         |")
        
        return "\n".join(lines)