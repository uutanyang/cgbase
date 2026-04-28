"""AG-02 决策分析 Agent

理解领导模糊意图 → 拆解任务 → 调用 TS(流式渲染)、Java(查数据)、Python(跑模型) → 组装结论与图表 → 生成报告移交 TS(NestJS) 转 PDF。

性能指标:
- 意图理解延迟: ≤500ms
"""

import asyncio
import time
from typing import Any, Dict, List, Optional

from pydantic import BaseModel, Field


class IntentAnalysis(BaseModel):
    """意图分析结果"""
    original_intent: str
    parsed_intent: str
    intent_type: str  # query, analysis, report, decision
    key_entities: List[str] = Field(default_factory=list)
    key_actions: List[str] = Field(default_factory=list)
    confidence: float = 0.0


class TaskPlan(BaseModel):
    """任务计划"""
    tasks: List[Dict[str, Any]]
    dependencies: Dict[str, List[str]] = Field(default_factory=dict)
    estimated_duration_ms: float = 0.0


class ReportContent(BaseModel):
    """报告内容"""
    title: str
    summary: str
    sections: List[Dict[str, Any]] = Field(default_factory=list)
    charts: List[Dict[str, Any]] = Field(default_factory=list)
    conclusions: List[str] = Field(default_factory=list)


class DecisionAgent:
    """决策分析 Agent
    
    功能:
    - 模糊意图理解
    - 任务拆解
    - 多工具协调调用
    - 结论组装
    - 报告生成
    """
    
    def __init__(self, config: Dict[str, Any]):
        self.config = config
        self.id = config.get("id", "")
        self.name = config.get("name", "DecisionAgent")
        self.tools = config.get("tools", [])
        self.llm_provider = config.get("llm_provider", "openai")
        self.llm_model = config.get("llm_model", "gpt-4")
        
        self._tools_called: List[str] = []
        self._reasoning: str = ""
    
    async def execute(
        self,
        input_data: Dict[str, Any],
        timeout: float = 30.0,
    ) -> Dict[str, Any]:
        """执行决策分析"""
        start_time = time.monotonic()
        
        try:
            # 1. 意图理解
            intent = await self.analyze_intent(input_data.get("intent", ""))
            
            # 2. 任务规划
            plan = await self.plan(input_data)
            
            # 3. 执行任务
            execution_results = await self.execute_plan(plan)
            
            # 4. 组装结论
            conclusions = await self.assemble_conclusions(intent, execution_results)
            
            # 5. 生成报告
            report = await self.generate_report(intent, conclusions)
            
            duration_ms = (time.monotonic() - start_time) * 1000
            
            return {
                "success": True,
                "intent": intent.dict(),
                "plan": plan.dict(),
                "conclusions": conclusions,
                "report": report.dict(),
                "tools_used": self._tools_called,
                "duration_ms": duration_ms,
            }
            
        except Exception as e:
            duration_ms = (time.monotonic() - start_time) * 1000
            return {
                "success": False,
                "error": str(e),
                "duration_ms": duration_ms,
            }
    
    async def analyze_intent(self, user_intent: str) -> IntentAnalysis:
        """分析模糊意图"""
        # 基础关键词提取
        entities = self._extract_entities(user_intent)
        actions = self._extract_actions(user_intent)
        
        # 推断意图类型
        intent_type = self._infer_intent_type(user_intent, actions)
        
        return IntentAnalysis(
            original_intent=user_intent,
            parsed_intent=user_intent,
            intent_type=intent_type,
            key_entities=entities,
            key_actions=actions,
            confidence=0.7,
        )
    
    def _extract_entities(self, text: str) -> List[str]:
        """提取关键实体"""
        entities = []
        entity_keywords = ["用户", "部门", "能耗", "碳排放", "工单", "流程"]
        for kw in entity_keywords:
            if kw in text.lower():
                entities.append(kw)
        return entities
    
    def _extract_actions(self, text: str) -> List[str]:
        """提取关键动作"""
        actions = []
        action_keywords = ["查询", "分析", "统计", "对比", "预测", "生成"]
        for kw in action_keywords:
            if kw in text.lower():
                actions.append(kw)
        return actions
    
    def _infer_intent_type(self, text: str, actions: List[str]) -> str:
        """推断意图类型"""
        if "报告" in text or "生成" in actions:
            return "report"
        elif "分析" in actions or "统计" in actions:
            return "analysis"
        elif "查询" in actions:
            return "query"
        return "decision"
    
    async def plan(self, input_data: Dict[str, Any]) -> TaskPlan:
        """规划任务执行步骤"""
        intent = input_data.get("intent", "")
        
        tasks = [
            {"id": "query", "tool": "java_query_data", "params": {}},
            {"id": "analyze", "tool": "python_run_analysis", "params": {}, "depends_on": ["query"]},
            {"id": "render", "tool": "ts_render_chart", "params": {}, "depends_on": ["analyze"]},
        ]
        
        return TaskPlan(
            tasks=tasks,
            dependencies={"analyze": ["query"], "render": ["analyze"]},
            estimated_duration_ms=1500,
        )
    
    async def execute_plan(self, plan: TaskPlan) -> Dict[str, Any]:
        """执行任务计划"""
        results = {}
        executed = set()
        
        for task in plan.tasks:
            task_id = task["id"]
            deps = task.get("depends_on", [])
            
            # 检查依赖是否完成
            if deps and not all(d in executed for d in deps):
                continue
            
            # 执行任务 (简化实现)
            self._tools_called.append(task["tool"])
            results[task_id] = {"status": "completed", "output": {}}
            executed.add(task_id)
        
        return results
    
    async def assemble_conclusions(
        self,
        intent: IntentAnalysis,
        execution_results: Dict[str, Any],
    ) -> List[str]:
        """组装结论"""
        conclusions = [
            f"基于 '{intent.original_intent}' 的分析结果",
            "建议进一步细化查询范围",
        ]
        return conclusions
    
    async def generate_report(
        self,
        intent: IntentAnalysis,
        conclusions: List[str],
    ) -> ReportContent:
        """生成报告"""
        return ReportContent(
            title=f"决策分析报告 - {intent.parsed_intent}",
            summary=f"基于 '{intent.original_intent}' 的分析结果",
            sections=[
                {"title": "意图分析", "content": intent.dict()},
                {"title": "结论", "content": conclusions},
            ],
            conclusions=conclusions,
        )