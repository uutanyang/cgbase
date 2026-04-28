"""意图到 API 动态映射核心实现

将自然语言意图自动路由到对应的 API。
"""

from __future__ import annotations

import asyncio
import time
from dataclasses import dataclass
from typing import Any, Callable, Dict, List, Optional, Set

from pydantic import BaseModel, Field


class IntentType(str):
    """意图类型"""
    QUERY = "query"      # 数据查询
    CREATE = "create"    # 数据创建
    UPDATE = "update"    # 数据更新
    DELETE = "delete"    # 数据删除
    ANALYZE = "analyze"  # 数据分析
    REPORT = "report"    # 报告生成
    SEARCH = "search"    # 搜索
    AGGREGATE = "aggregate"  # 聚合计算
    UNKNOWN = "unknown"


class Intent(BaseModel):
    """解析后的意图"""
    original_text: str
    intent_type: str
    target_entity: Optional[str] = None
    action: Optional[str] = None
    parameters: Dict[str, Any] = Field(default_factory=dict)
    filters: Dict[str, Any] = Field(default_factory=dict)
    confidence: float = 0.0
    alternative_intents: List[Dict[str, Any]] = Field(default_factory=list)


class ApiEndpoint(BaseModel):
    """API 端点定义"""
    path: str
    method: str  # GET, POST, PUT, DELETE
    description: str
    parameters: Dict[str, Any] = Field(default_factory=dict)
    returns: Dict[str, Any] = Field(default_factory=dict)
    semantic_tags: List[str] = Field(default_factory=list)  # 语义标签
    requires_auth: bool = True
    rate_limit: Optional[int] = None


class MappingRule(BaseModel):
    """映射规则"""
    intent_pattern: str  # 意图匹配模式
    api_endpoint: str    # 对应的 API 端点
    parameter_mapping: Dict[str, str] = Field(default_factory=dict)  # 参数映射
    priority: int = 0


class RoutingResult(BaseModel):
    """路由结果"""
    intent: Intent
    matched_api: Optional[ApiEndpoint] = None
    filled_parameters: Dict[str, Any] = Field(default_factory=dict)
    routing_confidence: float = 0.0
    alternatives: List[ApiEndpoint] = Field(default_factory=list)


class IntentParser:
    """意图解析器
    
    解析自然语言意图，提取结构化信息。
    """
    
    # 关键词映射
    ACTION_KEYWORDS = {
        "查询": IntentType.QUERY,
        "获取": IntentType.QUERY,
        "查找": IntentType.SEARCH,
        "搜索": IntentType.SEARCH,
        "创建": IntentType.CREATE,
        "添加": IntentType.CREATE,
        "新增": IntentType.CREATE,
        "更新": IntentType.UPDATE,
        "修改": IntentType.UPDATE,
        "编辑": IntentType.UPDATE,
        "删除": IntentType.DELETE,
        "移除": IntentType.DELETE,
        "分析": IntentType.ANALYZE,
        "统计": IntentType.AGGREGATE,
        "汇总": IntentType.AGGREGATE,
        "报告": IntentType.REPORT,
        "生成": IntentType.CREATE,
    }
    
    # 实体关键词
    ENTITY_KEYWORDS = {
        "用户": "user",
        "部门": "department",
        "工单": "work_order",
        "流程": "workflow",
        "数据": "data",
        "表": "table",
        "字段": "field",
        "记录": "record",
        "项目": "project",
        "任务": "task",
    }
    
    def __init__(self, llm_client: Optional[Any] = None):
        self.llm_client = llm_client
    
    async def parse(self, text: str) -> Intent:
        """解析意图"""
        # 基础解析
        intent_type = self._detect_intent_type(text)
        target_entity = self._detect_entity(text)
        parameters = self._extract_parameters(text)
        filters = self._extract_filters(text)
        
        # LLM 增强解析
        if self.llm_client:
            enhanced = await self._llm_parse(text)
            if enhanced:
                return enhanced
        
        return Intent(
            original_text=text,
            intent_type=intent_type,
            target_entity=target_entity,
            parameters=parameters,
            filters=filters,
            confidence=0.7,
        )
    
    def _detect_intent_type(self, text: str) -> str:
        """检测意图类型"""
        for keyword, intent_type in self.ACTION_KEYWORDS.items():
            if keyword in text.lower():
                return intent_type
        return IntentType.UNKNOWN
    
    def _detect_entity(self, text: str) -> Optional[str]:
        """检测目标实体"""
        for keyword, entity in self.ENTITY_KEYWORDS.items():
            if keyword in text.lower():
                return entity
        return None
    
    def _extract_parameters(self, text: str) -> Dict[str, Any]:
        """提取参数"""
        # 简化实现: 提取数字和关键词
        import re
        
        params = {}
        
        # 提取 ID
        id_pattern = re.compile(r'[a-zA-Z0-9_-]{10,}')
        ids = id_pattern.findall(text)
        if ids:
            params["id"] = ids[0]
        
        # 提取数字
        num_pattern = re.compile(r'\d+')
        nums = num_pattern.findall(text)
        if nums:
            params["count"] = int(nums[0])
        
        return params
    
    def _extract_filters(self, text: str) -> Dict[str, Any]:
        """提取过滤条件"""
        filters = {}
        
        # 提取时间范围
        import re
        date_pattern = re.compile(r'\d{4}-\d{2}-\d{2}')
        dates = date_pattern.findall(text)
        if len(dates) >= 2:
            filters["date_range"] = {"start": dates[0], "end": dates[1]}
        elif dates:
            filters["date"] = dates[0]
        
        return filters
    
    async def _llm_parse(self, text: str) -> Optional[Intent]:
        """LLM 增强解析"""
        # 使用 LLM 进行更精确的解析
        # TODO: 实现完整的 LLM 解析
        return None


class ApiMapper:
    """API 映射器
    
    将意图映射到对应的 API 端点。
    """
    
    def __init__(self):
        self.endpoints: Dict[str, ApiEndpoint] = {}
        self.mapping_rules: List[MappingRule] = []
    
    def register_endpoint(self, endpoint: ApiEndpoint) -> None:
        """注册 API 端点"""
        self.endpoints[endpoint.path] = endpoint
    
    def register_mapping_rule(self, rule: MappingRule) -> None:
        """注册映射规则"""
        self.mapping_rules.append(rule)
        # 按优先级排序
        self.mapping_rules.sort(key=lambda r: r.priority, reverse=True)
    
    def find_matching_api(self, intent: Intent) -> Optional[ApiEndpoint]:
        """查找匹配的 API"""
        # 根据意图类型和实体匹配
        for rule in self.mapping_rules:
            if self._match_rule(rule, intent):
                return self.endpoints.get(rule.api_endpoint)
        
        # 根据语义标签匹配
        for endpoint in self.endpoints.values():
            if self._semantic_match(endpoint, intent):
                return endpoint
        
        # 根据意图类型推断
        inferred_endpoint = self._infer_endpoint(intent)
        if inferred_endpoint:
            return self.endpoints.get(inferred_endpoint)
        
        return None
    
    def _match_rule(self, rule: MappingRule, intent: Intent) -> bool:
        """匹配规则"""
        # 简化实现
        pattern = rule.intent_pattern.lower()
        
        return (
            intent.intent_type in pattern or
            intent.target_entity in pattern or
            intent.action in pattern
        )
    
    def _semantic_match(self, endpoint: ApiEndpoint, intent: Intent) -> bool:
        """语义匹配"""
        for tag in endpoint.semantic_tags:
            if (
                intent.intent_type in tag or
                intent.target_entity in tag
            ):
                return True
        return False
    
    def _infer_endpoint(self, intent: Intent) -> Optional[str]:
        """推断端点"""
        # 根据意图类型推断
        method_mapping = {
            IntentType.QUERY: "GET",
            IntentType.CREATE: "POST",
            IntentType.UPDATE: "PUT",
            IntentType.DELETE: "DELETE",
            IntentType.SEARCH: "GET",
            IntentType.AGGREGATE: "GET",
        }
        
        method = method_mapping.get(intent.intent_type)
        if not method:
            return None
        
        # 根据实体推断路径
        if intent.target_entity:
            return f"/api/{intent.target_entity}"
        
        return None
    
    def fill_parameters(
        self,
        endpoint: ApiEndpoint,
        intent: Intent,
    ) -> Dict[str, Any]:
        """填充参数"""
        filled = {}
        
        for param_name, param_def in endpoint.parameters.items():
            if param_name in intent.parameters:
                filled[param_name] = intent.parameters[param_name]
            elif param_name in intent.filters:
                filled[param_name] = intent.filters[param_name]
            elif param_def.get("required", False):
                filled[param_name] = None  # 缺少必需参数
        
        return filled
    
    def get_alternatives(self, intent: Intent) -> List[ApiEndpoint]:
        """获取备选 API"""
        alternatives = []
        
        for endpoint in self.endpoints.values():
            if self._semantic_match(endpoint, intent):
                alternatives.append(endpoint)
        
        return alternatives[:5]  # 最多 5 个备选


class IntentRouter:
    """意图路由器
    
    统一管理意图解析和 API 映射。
    """
    
    def __init__(
        self,
        parser: Optional[IntentParser] = None,
        mapper: Optional[ApiMapper] = None,
        llm_client: Optional[Any] = None,
    ):
        self.parser = parser or IntentParser(llm_client)
        self.mapper = mapper or ApiMapper()
        self.llm_client = llm_client
        
        # 路由历史
        self.routing_history: List[RoutingResult] = []
    
    async def route(self, text: str) -> RoutingResult:
        """路由意图到 API"""
        start_time = time.monotonic()
        
        # 1. 解析意图
        intent = await self.parser.parse(text)
        
        # 2. 查找匹配 API
        matched_api = self.mapper.find_matching_api(intent)
        
        # 3. 填充参数
        filled_params = {}
        if matched_api:
            filled_params = self.mapper.fill_parameters(matched_api, intent)
        
        # 4. 获取备选
        alternatives = self.mapper.get_alternatives(intent)
        
        # 5. 计算置信度
        confidence = 0.8 if matched_api else 0.3
        
        result = RoutingResult(
            intent=intent,
            matched_api=matched_api,
            filled_parameters=filled_params,
            routing_confidence=confidence,
            alternatives=alternatives,
        )
        
        # 记录历史
        self.routing_history.append(result)
        
        return result
    
    async def execute_routing(self, routing_result: RoutingResult) -> Dict[str, Any]:
        """执行路由后的 API 调用"""
        if not routing_result.matched_api:
            return {"error": "No matching API found"}
        
        endpoint = routing_result.matched_api
        
        # 调用 API (简化实现)
        # 实际应该通过 HTTP/gRPC 调用
        return {
            "endpoint": endpoint.path,
            "method": endpoint.method,
            "parameters": routing_result.filled_parameters,
            "status": "ready_to_execute",
        }
    
    def register_semantic_api(
        self,
        path: str,
        method: str,
        description: str,
        semantic_tags: List[str],
        parameters: Optional[Dict[str, Any]] = None,
    ) -> None:
        """注册语义化 API"""
        endpoint = ApiEndpoint(
            path=path,
            method=method,
            description=description,
            semantic_tags=semantic_tags,
            parameters=parameters or {},
        )
        
        self.mapper.register_endpoint(endpoint)
        
        # 自动创建映射规则
        for tag in semantic_tags:
            rule = MappingRule(
                intent_pattern=tag,
                api_endpoint=path,
                priority=1,
            )
            self.mapper.register_mapping_rule(rule)
    
    def get_routing_stats(self) -> Dict[str, Any]:
        """获取路由统计"""
        total = len(self.routing_history)
        matched = sum(1 for r in self.routing_history if r.matched_api)
        
        return {
            "total_routing": total,
            "matched_routing": matched,
            "match_rate": matched / total if total > 0 else 0,
            "average_confidence": sum(r.routing_confidence for r in self.routing_history) / total if total > 0 else 0,
        }
    
    def load_from_config(self, config: Dict[str, Any]) -> None:
        """从配置加载"""
        for endpoint_config in config.get("endpoints", []):
            endpoint = ApiEndpoint(**endpoint_config)
            self.mapper.register_endpoint(endpoint)
        
        for rule_config in config.get("rules", []):
            rule = MappingRule(**rule_config)
            self.mapper.register_mapping_rule(rule)
    
    def export_config(self) -> Dict[str, Any]:
        """导出配置"""
        return {
            "endpoints": [e.dict() for e in self.mapper.endpoints.values()],
            "rules": [r.dict() for r in self.mapper.mapping_rules],
            "stats": self.get_routing_stats(),
        }