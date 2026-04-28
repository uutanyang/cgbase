"""执行引擎

支持并行、串行、条件分支、循环等多种执行策略。
"""

from __future__ import annotations

import asyncio
import time
from abc import ABC, abstractmethod
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from enum import Enum
from typing import Any, Callable, Dict, List, Optional

from pydantic import BaseModel

from cgbase_agents.blackboard import Blackboard


class ExecutionStatus(str, Enum):
    """执行状态"""
    PENDING = "pending"
    RUNNING = "running"
    COMPLETED = "completed"
    FAILED = "failed"
    TIMEOUT = "timeout"
    CANCELLED = "cancelled"


class ExecutionContext(BaseModel):
    """执行上下文"""
    execution_id: str
    parent_execution_id: Optional[str] = None
    start_time: float = 0.0
    end_time: float = 0.0
    status: ExecutionStatus = ExecutionStatus.PENDING
    blackboard_snapshot: Dict[str, Any] = {}
    metadata: Dict[str, Any] = {}


@dataclass
class TaskResult:
    """任务结果"""
    task_id: str
    success: bool
    output: Dict[str, Any] = field(default_factory=dict)
    error: Optional[str] = None
    duration_ms: float = 0.0


class BaseExecutor(ABC):
    """执行器基类"""
    
    @abstractmethod
    async def execute(
        self,
        tasks: List[Callable],
        context: ExecutionContext,
        blackboard: Blackboard,
    ) -> List[TaskResult]:
        """执行任务"""
        pass


class ParallelExecutor(BaseExecutor):
    """并行执行器
    
    同时执行多个任务，聚合结果。
    
    性能指标:
    - 并行任务数: 默认 5
    - 任务隔离: 独立状态
    """
    
    def __init__(self, max_concurrent: int = 5):
        self.max_concurrent = max_concurrent
    
    async def execute(
        self,
        tasks: List[Callable],
        context: ExecutionContext,
        blackboard: Blackboard,
    ) -> List[TaskResult]:
        """并行执行任务"""
        semaphore = asyncio.Semaphore(self.max_concurrent)
        
        async def run_with_semaphore(task: Callable, task_id: str) -> TaskResult:
            async with semaphore:
                start_time = time.monotonic()
                try:
                    result = await task(blackboard.to_dict())
                    duration_ms = (time.monotonic() - start_time) * 1000
                    return TaskResult(
                        task_id=task_id,
                        success=True,
                        output=result,
                        duration_ms=duration_ms,
                    )
                except Exception as e:
                    duration_ms = (time.monotonic() - start_time) * 1000
                    return TaskResult(
                        task_id=task_id,
                        success=False,
                        error=str(e),
                        duration_ms=duration_ms,
                    )
        
        # 创建任务
        async_tasks = [
            run_with_semaphore(task, f"task_{i}")
            for i, task in enumerate(tasks)
        ]
        
        # 并行执行
        results = await asyncio.gather(*async_tasks, return_exceptions=True)
        
        # 聚合结果到黑板
        for result in results:
            if isinstance(result, TaskResult) and result.success:
                blackboard.update(result.output)
        
        return [r for r in results if isinstance(r, TaskResult)]


class SerialExecutor(BaseExecutor):
    """串行执行器
    
    按顺序执行任务，传递上下文。
    
    特性:
    - 失败中断
    - 上下文传递
    - 结果累积
    """
    
    async def execute(
        self,
        tasks: List[Callable],
        context: ExecutionContext,
        blackboard: Blackboard,
    ) -> List[TaskResult]:
        """串行执行任务"""
        results = []
        
        for i, task in enumerate(tasks):
            start_time = time.monotonic()
            
            try:
                # 传递当前黑板状态
                input_state = blackboard.to_dict()
                result = await task(input_state)
                
                duration_ms = (time.monotonic() - start_time) * 1000
                
                task_result = TaskResult(
                    task_id=f"task_{i}",
                    success=True,
                    output=result,
                    duration_ms=duration_ms,
                )
                results.append(task_result)
                
                # 更黑板
                blackboard.update(result)
                
            except Exception as e:
                duration_ms = (time.monotonic() - start_time) * 1000
                
                task_result = TaskResult(
                    task_id=f"task_{i}",
                    success=False,
                    error=str(e),
                    duration_ms=duration_ms,
                )
                results.append(task_result)
                
                # 失败中断
                break
        
        return results


class BranchExecutor(BaseExecutor):
    """条件分支执行器
    
    根据条件选择执行路径。
    
    特性:
    - 条件评估
    - 分支选择
    - 结果合并
    """
    
    def __init__(self):
        self.branches: Dict[str, Callable] = {}
        self.default_branch: Optional[Callable] = None
    
    def add_branch(self, condition: str, task: Callable) -> None:
        """添加分支"""
        self.branches[condition] = task
    
    def set_default(self, task: Callable) -> None:
        """设置默认分支"""
        self.default_branch = task
    
    def evaluate_condition(self, condition: str, state: Dict[str, Any]) -> bool:
        """评估条件"""
        # 简化实现
        try:
            if "==" in condition:
                left, right = condition.split("==")
                left_value = state.get(left.strip())
                return str(left_value) == right.strip()
            elif "!=" in condition:
                left, right = condition.split("!=")
                left_value = state.get(left.strip())
                return str(left_value) != right.strip()
            elif ">" in condition and ">=" not in condition:
                left, right = condition.split(">")
                return float(state.get(left.strip(), 0)) > float(right.strip())
            elif ">=" in condition:
                left, right = condition.split(">=")
                return float(state.get(left.strip(), 0)) >= float(right.strip())
            return False
        except Exception:
            return False
    
    async def execute(
        self,
        tasks: List[Callable],
        context: ExecutionContext,
        blackboard: Blackboard,
    ) -> List[TaskResult]:
        """条件分支执行"""
        results = []
        
        # 评估所有条件
        state = blackboard.to_dict()
        
        for condition, task in self.branches.items():
            if self.evaluate_condition(condition, state):
                start_time = time.monotonic()
                try:
                    result = await task(state)
                    duration_ms = (time.monotonic() - start_time) * 1000
                    
                    results.append(TaskResult(
                        task_id=condition,
                        success=True,
                        output=result,
                        duration_ms=duration_ms,
                    ))
                    
                    blackboard.update(result)
                    return results
                    
                except Exception as e:
                    duration_ms = (time.monotonic() - start_time) * 1000
                    results.append(TaskResult(
                        task_id=condition,
                        success=False,
                        error=str(e),
                        duration_ms=duration_ms,
                    ))
        
        # 执行默认分支
        if self.default_branch:
            start_time = time.monotonic()
            try:
                result = await self.default_branch(state)
                duration_ms = (time.monotonic() - start_time) * 1000
                results.append(TaskResult(
                    task_id="default",
                    success=True,
                    output=result,
                    duration_ms=duration_ms,
                ))
                blackboard.update(result)
            except Exception as e:
                duration_ms = (time.monotonic() - start_time) * 1000
                results.append(TaskResult(
                    task_id="default",
                    success=False,
                    error=str(e),
                    duration_ms=duration_ms,
                ))
        
        return results


class LoopExecutor(BaseExecutor):
    """循环执行器
    
    循环执行直到条件满足或达到最大次数。
    
    特性:
    - 循环条件检查
    - 最大迭代限制
    - 状态累积
    """
    
    def __init__(self, max_iterations: int = 10):
        self.max_iterations = max_iterations
        self.loop_condition: Optional[Callable] = None
        self.exit_condition: Optional[Callable] = None
    
    def set_loop_condition(self, condition: Callable) -> None:
        """设置循环条件 (继续循环)"""
        self.loop_condition = condition
    
    def set_exit_condition(self, condition: Callable) -> None:
        """设置退出条件 (退出循环)"""
        self.exit_condition = condition
    
    async def execute(
        self,
        tasks: List[Callable],
        context: ExecutionContext,
        blackboard: Blackboard,
    ) -> List[TaskResult]:
        """循环执行"""
        results = []
        iteration = 0
        
        while iteration < self.max_iterations:
            # 检查退出条件
            if self.exit_condition:
                should_exit = await self.exit_condition(blackboard.to_dict())
                if should_exit:
                    break
            
            # 检查循环条件
            if self.loop_condition and iteration > 0:
                should_continue = await self.loop_condition(blackboard.to_dict())
                if not should_continue:
                    break
            
            # 执行任务
            for i, task in enumerate(tasks):
                start_time = time.monotonic()
                try:
                    result = await task(blackboard.to_dict())
                    duration_ms = (time.monotonic() - start_time) * 1000
                    
                    results.append(TaskResult(
                        task_id=f"loop_{iteration}_task_{i}",
                        success=True,
                        output=result,
                        duration_ms=duration_ms,
                    ))
                    
                    blackboard.update(result)
                    
                except Exception as e:
                    duration_ms = (time.monotonic() - start_time) * 1000
                    results.append(TaskResult(
                        task_id=f"loop_{iteration}_task_{i}",
                        success=False,
                        error=str(e),
                        duration_ms=duration_ms,
                    ))
            
            iteration += 1
        
        # 记录迭代次数
        blackboard.set("loop_iterations", iteration)
        
        return results


class ExecutionEngine:
    """执行引擎
    
    统一管理各种执行策略。
    """
    
    def __init__(self, blackboard: Optional[Blackboard] = None):
        self.blackboard = blackboard or Blackboard()
        
        # 执行器
        self.parallel_executor = ParallelExecutor()
        self.serial_executor = SerialExecutor()
        self.branch_executor = BranchExecutor()
        self.loop_executor = LoopExecutor()
        
        # 执行历史
        self.execution_history: Dict[str, ExecutionContext] = {}
    
    def get_executor(self, strategy: str) -> BaseExecutor:
        """获取执行器"""
        if strategy == "parallel":
            return self.parallel_executor
        elif strategy == "serial":
            return self.serial_executor
        elif strategy == "conditional":
            return self.branch_executor
        elif strategy == "loop":
            return self.loop_executor
        return self.serial_executor
    
    async def execute_tasks(
        self,
        tasks: List[Callable],
        strategy: str = "serial",
        execution_id: Optional[str] = None,
    ) -> List[TaskResult]:
        """执行任务"""
        import uuid
        
        context = ExecutionContext(
            execution_id=execution_id or str(uuid.uuid4()),
            start_time=time.monotonic(),
            status=ExecutionStatus.RUNNING,
            blackboard_snapshot=self.blackboard.to_dict(),
        )
        
        executor = self.get_executor(strategy)
        
        try:
            results = await executor.execute(tasks, context, self.blackboard)
            
            context.end_time = time.monotonic()
            context.status = ExecutionStatus.COMPLETED
            
            self.execution_history[context.execution_id] = context
            
            return results
            
        except Exception as e:
            context.end_time = time.monotonic()
            context.status = ExecutionStatus.FAILED
            context.metadata["error"] = str(e)
            
            self.execution_history[context.execution_id] = context
            
            raise
    
    def get_execution_history(self) -> Dict[str, ExecutionContext]:
        """获取执行历史"""
        return self.execution_history