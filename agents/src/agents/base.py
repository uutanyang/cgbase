"""Agent 基类

定义 Agent 的通用接口和能力。
"""

from __future__ import annotations

import asyncio
import time
from abc import ABC, abstractmethod
from typing import Any, Callable, Dict, List, Optional, Union

from langchain_core.tools import Tool
from pydantic import BaseModel, Field

from cgbase_agents.blackboard import Blackboard
from cgbase_agents.tools import ToolRegistry
from cgbase_agents.security import SecurityFilter


class AgentState(BaseModel):
    """Agent 状态"""
    agent_id: str
    name: str
    role: str
    status: str = "idle"  # idle, running, completed, failed
    current_task: Optional[str] = None
    iteration_count: int = 0
    tools_called: List[str] = Field(default_factory=list)
    reasoning: str = ""


class AgentResult(BaseModel):
    """Agent 执行结果"""
    agent_id: str
    success: bool
    output: Dict[str, Any] = Field(default_factory=dict)
    reasoning: str = ""
    tools_used: List[str] = Field(default_factory=list)
    duration_ms: float = 0.0
    error: Optional[str] = None
    metadata: Dict[str, Any] = Field(default_factory=dict)


class BaseAgent(ABC):
    """Agent 基类
    
    定义所有 Agent 的通用接口和能力。
    
    功能:
    - 工具调用
    - 状态管理
    - 安全检查
    - 结果处理
    """
    
    def __init__(
        self,
        config,
        blackboard: Optional[Blackboard] = None,
        tool_registry: Optional[ToolRegistry] = None,
        security_filter: Optional[SecurityFilter] = None,
    ):
        self.config = config
        self.id = config.id
        self.name = config.name
        self.role = config.role
        
        self.blackboard = blackboard or Blackboard()
        self.tool_registry = tool_registry or ToolRegistry()
        self.security_filter = security_filter or SecurityFilter()
        
        self.state = AgentState(
            agent_id=self.id,
            name=self.name,
            role=self.role.value,
        )
        
        self._tools: List[Tool] = []
        self._llm: Optional[Any] = None
    
    @abstractmethod
    async def execute(
        self,
        input_data: Dict[str, Any],
        timeout: float = 30.0,
    ) -> AgentResult:
        """执行 Agent 任务"""
        pass
    
    @abstractmethod
    async def plan(self, input_data: Dict[str, Any]) -> List[Dict[str, Any]]:
        """规划任务执行步骤"""
        pass
    
    @abstractmethod
    async def reason(self, context: Dict[str, Any]) -> str:
        """推理分析"""
        pass
    
    def get_tools(self) -> List[Tool]:
        """获取可用工具"""
        return self._tools
    
    def register_tool(self, tool_name: str) -> None:
        """注册工具"""
        tool_meta = self.tool_registry.get_by_name(tool_name)
        if tool_meta:
            # 创建 LangChain Tool
            tool = Tool(
                name=tool_meta.name,
                description=tool_meta.description,
                func=self._create_tool_function(tool_meta),
            )
            self._tools.append(tool)
    
    def _create_tool_function(self, tool_meta) -> Callable:
        """创建工具函数"""
        async def tool_func(**kwargs):
            result = await self.tool_registry.call(tool_meta.id, kwargs)
            if result.success:
                return result.output
            else:
                raise Exception(result.error)
        
        return tool_func
    
    async def call_tool(self, tool_name: str, parameters: Dict[str, Any]) -> Any:
        """调用工具"""
        # 安全检查
        sanitized_params = self.security_filter.sanitize_input(parameters)
        
        tool_meta = self.tool_registry.get_by_name(tool_name)
        if not tool_meta:
            raise ValueError(f"Tool '{tool_name}' not found")
        
        result = await self.tool_registry.call(
            tool_meta.id,
            sanitized_params,
            context={"agent_id": self.id},
        )
        
        self.state.tools_called.append(tool_name)
        
        if result.success:
            # 过滤输出
            filtered_output = self.security_filter.filter_output(result.output)
            return filtered_output
        else:
            raise Exception(result.error)
    
    async def call_tool_with_retry(
        self,
        tool_name: str,
        parameters: Dict[str, Any],
        max_retries: int = 3,
    ) -> Any:
        """带重试的工具调用"""
        for attempt in range(max_retries):
            try:
                return await self.call_tool(tool_name, parameters)
            except Exception as e:
                if attempt == max_retries - 1:
                    raise
                await asyncio.sleep(1 * (attempt + 1))
    
    def update_blackboard(self, key: str, value: Any) -> None:
        """更新黑板状态"""
        self.blackboard.set(key, value, agent_id=self.id)
    
    def get_from_blackboard(self, key: str, default: Any = None) -> Any:
        """从黑板获取状态"""
        return self.blackboard.get(key, default)
    
    def subscribe_to_blackboard(self, keys: List[str]) -> None:
        """订阅黑板状态变更"""
        self.blackboard.subscribe(self.id, keys)
    
    def update_state(self, status: str, task: Optional[str] = None) -> None:
        """更新 Agent 状态"""
        self.state.status = status
        if task:
            self.state.current_task = task
    
    def get_state(self) -> AgentState:
        """获取 Agent 状态"""
        return self.state
    
    def reset(self) -> None:
        """重置 Agent 状态"""
        self.state = AgentState(
            agent_id=self.id,
            name=self.name,
            role=self.role.value,
        )
    
    def to_dict(self) -> Dict[str, Any]:
        """导出为字典"""
        return {
            "id": self.id,
            "name": self.name,
            "role": self.role.value,
            "state": self.state.dict(),
            "tools": [t.name for t in self._tools],
        }


class LLMCapableAgent(BaseAgent):
    """支持 LLM 的 Agent
    
    基类基础上增加 LLM 调用能力。
    """
    
    def __init__(
        self,
        config,
        blackboard: Optional[Blackboard] = None,
        tool_registry: Optional[ToolRegistry] = None,
        security_filter: Optional[SecurityFilter] = None,
        llm_provider: Optional[str] = None,
        llm_model: Optional[str] = None,
    ):
        super().__init__(config, blackboard, tool_registry, security_filter)
        
        self.llm_provider = llm_provider or "openai"
        self.llm_model = llm_model or "gpt-4"
    
    def setup_llm(self) -> None:
        """设置 LLM"""
        from langchain_openai import ChatOpenAI
        from langchain_anthropic import ChatAnthropic
        
        if self.llm_provider == "openai":
            self._llm = ChatOpenAI(model=self.llm_model)
        elif self.llm_provider == "anthropic":
            self._llm = ChatAnthropic(model=self.llm_model)
        else:
            # 默认使用 OpenAI
            self._llm = ChatOpenAI(model="gpt-4")
    
    async def call_llm(
        self,
        prompt: str,
        temperature: float = 0.7,
    ) -> str:
        """调用 LLM"""
        if not self._llm:
            self.setup_llm()
        
        response = await self._llm.ainvoke(prompt)
        return response.content
    
    async def call_llm_with_tools(
        self,
        prompt: str,
        tools: Optional[List[Tool]] = None,
    ) -> Any:
        """带工具的 LLM 调用"""
        if not self._llm:
            self.setup_llm()
        
        tools_to_use = tools or self._tools
        
        if tools_to_use:
            from langchain.agents import AgentExecutor, create_tool_calling_agent
            from langchain_core.prompts import ChatPromptTemplate
            
            prompt_template = ChatPromptTemplate.from_messages([
                ("system", "You are a helpful assistant."),
                ("human", "{input}"),
            ])
            
            agent = create_tool_calling_agent(self._llm, tools_to_use, prompt_template)
            executor = AgentExecutor(agent=agent, tools=tools_to_use)
            
            result = await executor.ainvoke({"input": prompt})
            return result
        else:
            return await self.call_llm(prompt)