"""AG-04 应用构建 Agent 实现

解析自然语言需求 → 生成 JSON Schema → 调用 Java API 创建表/流程 → 调用 TS 渲染设计器。
"""

import asyncio
import time
from typing import Any, Dict, List

from pydantic import BaseModel, Field


class ParsedRequirement(BaseModel):
    """解析后的需求"""
    original: str
    entities: List[Dict] = Field(default_factory=list)
    processes: List[Dict] = Field(default_factory=list)


class GeneratedSchema(BaseModel):
    """生成的 Schema"""
    tables: List[Dict] = Field(default_factory=list)
    processes: List[Dict] = Field(default_factory=list)


class BuildResult(BaseModel):
    """构建结果"""
    table_ids: List[str] = Field(default_factory=list)
    process_ids: List[str] = Field(default_factory=list)
    designer_url: str = ""


class BuilderAgent:
    """应用构建 Agent
    
    功能:
    - 需求解析
    - Schema 生成
    - 表/流程创建
    - 设计器渲染
    """
    
    def __init__(self, config: Dict[str, Any]):
        self.config = config
        self.id = config.get("id", "")
        self.name = config.get("name", "BuilderAgent")
        self._tools_called: List[str] = []
    
    async def execute(
        self,
        input_data: Dict[str, Any],
        timeout: float = 45.0,
    ) -> Dict[str, Any]:
        """执行应用构建"""
        start_time = time.monotonic()
        
        try:
            # 1. 解析需求
            requirement = await self.parse_requirement(input_data.get("requirement", ""))
            
            # 2. 生成 Schema
            schema = await self.generate_schema(requirement)
            
            # 3. 创建表和流程
            build_result = await self.create_entities(schema)
            
            # 4. 渲染设计器
            build_result.designer_url = await self.render_designer(schema)
            
            duration_ms = (time.monotonic() - start_time) * 1000
            
            return {
                "success": True,
                "requirement": requirement.dict(),
                "schema": schema.dict(),
                "build_result": build_result.dict(),
                "tools_used": self._tools_called,
                "duration_ms": duration_ms,
            }
            
        except Exception as e:
            duration_ms = (time.monotonic() - start_time) * 1000
            return {"success": False, "error": str(e), "duration_ms": duration_ms}
    
    async def parse_requirement(self, text: str) -> ParsedRequirement:
        """解析需求"""
        entities = []
        if "用户" in text:
            entities.append({"name": "user", "fields": ["name", "email"]})
        
        return ParsedRequirement(
            original=text,
            entities=entities,
            processes=[],
        )
    
    async def generate_schema(self, requirement: ParsedRequirement) -> GeneratedSchema:
        """生成 Schema"""
        tables = []
        for entity in requirement.entities:
            tables.append({
                "name": entity["name"],
                "fields": entity.get("fields", []),
            })
        
        return GeneratedSchema(tables=tables, processes=[])
    
    async def create_entities(self, schema: GeneratedSchema) -> BuildResult:
        """创建实体"""
        table_ids = []
        for table in schema.tables:
            self._tools_called.append("java_create_table")
            table_ids.append(f"table_{table['name']}")
        
        return BuildResult(table_ids=table_ids)
    
    async def render_designer(self, schema: GeneratedSchema) -> str:
        """渲染设计器"""
        self._tools_called.append("ts_render_designer")
        return "http://localhost:3000/designer"