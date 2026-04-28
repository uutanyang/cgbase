"""测试 Multi-Agent 编排器"""

import pytest

from orchestrator import Orchestrator, DAGBuilder, ExecutionStrategy
from orchestrator.core import DAGNode


@pytest.fixture
def dag_builder():
    """创建 DAG 构建器"""
    return DAGBuilder()


class TestDAGBuilder:
    """DAG 构建器测试"""
    
    def test_add_node(self, dag_builder):
        """测试添加节点"""
        node = dag_builder.add_node("test_node", ExecutionStrategy.SERIAL)
        assert node.name == "test_node"
        assert len(dag_builder.nodes) == 1
    
    def test_connect_nodes(self, dag_builder):
        """测试连接节点"""
        dag_builder.add_node("node_a", ExecutionStrategy.SERIAL)
        dag_builder.add_node("node_b", ExecutionStrategy.SERIAL)
        
        edge = dag_builder.connect("node_a", "node_b")
        assert edge is not None
    
    def test_validate_dag(self, dag_builder):
        """测试 DAG 验证"""
        dag_builder.add_node("start", ExecutionStrategy.SERIAL)
        dag_builder.add_node("end", ExecutionStrategy.SERIAL)
        dag_builder.connect("start", "end")
        dag_builder.connect_to_end("end")
        dag_builder.set_entry_point("start")
        
        assert dag_builder.validate() is True
    
    def test_execution_order(self, dag_builder):
        """测试执行顺序"""
        dag_builder.add_node("start", ExecutionStrategy.SERIAL)
        dag_builder.add_node("middle", ExecutionStrategy.SERIAL)
        dag_builder.add_node("end", ExecutionStrategy.SERIAL)
        
        dag_builder.connect("start", "middle")
        dag_builder.connect("middle", "end")
        dag_builder.set_entry_point("start")
        
        order = dag_builder.compute_execution_order()
        assert len(order) == 3


class TestOrchestrator:
    """编排器测试"""
    
    def test_create_orchestrator(self):
        """测试创建编排器"""
        orchestrator = Orchestrator()
        assert orchestrator is not None
    
    def test_add_node(self):
        """测试添加节点"""
        orchestrator = Orchestrator()
        
        node = DAGNode(
            name="test_node",
            execution_strategy=ExecutionStrategy.SERIAL,
        )
        
        node_id = orchestrator.add_node(node)
        assert node_id == node.id