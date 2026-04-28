"""PY-11 NL2SQL 与自然语言交互"""

import re
import uuid
from datetime import datetime
from typing import Any, Dict, List, Optional

from loguru import logger

from cgbase_ai.llm.models import ChatMessage, ChatRequest, ChatResponse, MessageRole
from cgbase_ai.llm.providers.base import LLMGateway
from cgbase_ai.llm.models import NL2SQLRequest, NL2SQLResponse, SchemaInfo, QueryResult


class SchemaAnalyzer:
    """
    PY-11-002: Schema 理解

    解析数据库结构并生成语义描述
    """

    def __init__(self):
        self._schema_cache: Dict[str, SchemaInfo] = {}

    def add_schema(self, schema: SchemaInfo) -> None:
        """添加 Schema 信息"""
        self._schema_cache[schema.table_name] = schema

    def get_schema_description(self, table_name: str = None) -> str:
        """获取 Schema 语义描述"""
        if table_name:
            schema = self._schema_cache.get(table_name)
            if schema:
                return self._describe_table(schema)

        # 返回所有表描述
        descriptions = []
        for schema in self._schema_cache.values():
            descriptions.append(self._describe_table(schema))

        return "\n".join(descriptions)

    def _describe_table(self, schema: SchemaInfo) -> str:
        """描述单表结构"""
        desc = f"表名: {schema.table_name}\n"

        if schema.description:
            desc += f"描述: {schema.description}\n"

        desc += "字段:\n"
        for col in schema.columns:
            col_desc = f"  - {col['name']} ({col['type']})"
            if col.get("description"):
                col_desc += f": {col['description']}"
            desc += col_desc + "\n"

        if schema.primary_key:
            desc += f"主键: {schema.primary_key}\n"

        if schema.foreign_keys:
            desc += "外键:\n"
            for fk in schema.foreign_keys:
                desc += f"  - {fk['column']} -> {fk['ref_table']}.{fk['ref_column']}\n"

        return desc

    def vectorize_schema(self) -> Dict[str, List[float]]:
        """将 Schema 向量化（用于语义匹配）"""
        # TODO: 使用嵌入模型向量化
        return {}


class SQLGenerator:
    """
    PY-11-003: SQL 生成

    使用大模型生成 SQL
    """

    def __init__(self, gateway: LLMGateway = None):
        self.gateway = gateway or LLMGateway()
        self.schema_analyzer = SchemaAnalyzer()

    async def generate_sql(self, request: NL2SQLRequest) -> NL2SQLResponse:
        """
        从自然语言生成 SQL
        """
        request_id = str(uuid.uuid4())

        # 获取 Schema 上下文
        schema_context = request.schema_context or {}
        if not schema_context:
            schema_context = {"description": self.schema_analyzer.get_schema_description()}

        # 构建 Prompt
        system_prompt = self._build_sql_prompt(schema_context, request.database_type)

        user_prompt = f"""
请根据以下自然语言查询生成 SQL:

查询: {request.query}

数据库类型: {request.database_type}

要求:
1. 只生成安全的 SELECT 语句
2. 不允许 DELETE, UPDATE, INSERT, DROP 等操作
3. 添加适当的 WHERE 条件限制结果数量
4. 使用标准 SQL 语法

请以以下格式返回:
SQL: [生成的 SQL]
解释: [SQL 解释]
使用的表: [表名列表]
"""

        # 调用大模型
        chat_request = ChatRequest(
            messages=[
                ChatMessage(role=MessageRole.SYSTEM, content=system_prompt),
                ChatMessage(role=MessageRole.USER, content=user_prompt),
            ],
            temperature=0.1,  # 低温度确保准确
        )

        response = await self.gateway.chat(chat_request)

        # 解析结果
        sql, explanation, tables = self._parse_sql_response(response.message.content)

        # 安全检查
        safety_passed = self._safety_check(sql)

        return NL2SQLResponse(
            request_id=request_id,
            sql=sql if safety_passed else "",
            explanation=explanation,
            tables_used=tables,
            confidence=self._estimate_confidence(response),
            safety_check_passed=safety_passed,
        )

    def _build_sql_prompt(
        self,
        schema_context: Dict[str, Any],
        db_type: str,
    ) -> str:
        """构建 SQL 生成 Prompt"""
        prompt = f"""
你是一个专业的 SQL 生成助手。你的任务是根据用户的自然语言描述，生成准确的 SQL 查询语句。

数据库类型: {db_type}

数据库 Schema:
{schema_context.get('description', '未提供 Schema 信息')}

重要规则:
1. 只生成 SELECT 查询，不允许任何修改数据的操作
2. SQL 必须语法正确且安全
3. 使用表别名提高可读性
4. 添加 LIMIT 限制，防止返回过多数据
5. 对敏感字段不直接暴露

输出格式:
SQL: [SQL 语句]
解释: [简要解释]
使用的表: [表名列表]
"""
        return prompt

    def _parse_sql_response(
        self,
        content: str,
    ) -> tuple[str, str, List[str]]:
        """解析 SQL 响应"""
        sql = ""
        explanation = ""
        tables = []

        # 提取 SQL
        sql_match = re.search(r"SQL:\s*(.*?)(?=解释:|$)", content, re.DOTALL)
        if sql_match:
            sql = sql_match.group(1).strip()

        # 提取解释
        exp_match = re.search(r"解释:\s*(.*?)(?=使用的表:|$)", content, re.DOTALL)
        if exp_match:
            explanation = exp_match.group(1).strip()

        # 提取表名
        tables_match = re.search(r"使用的表:\s*(.*?)(?=$)", content, re.DOTALL)
        if tables_match:
            tables_str = tables_match.group(1).strip()
            tables = [t.strip() for t in tables_str.split(",")]

        return sql, explanation, tables

    def _safety_check(self, sql: str) -> bool:
        """PY-11-003: SQL 安全检查"""
        if not sql:
            return False

        # 禁止的关键词
        forbidden_keywords = [
            "DELETE", "DROP", "TRUNCATE", "ALTER",
            "CREATE", "INSERT", "UPDATE", "GRANT",
            "REVOKE", "EXEC", "EXECUTE", "--",
            "/*", "*/", ";--", "UNION", "INFORMATION_SCHEMA",
        ]

        sql_upper = sql.upper()

        for keyword in forbidden_keywords:
            if keyword in sql_upper:
                logger.warning(f"SQL 包含禁止关键词: {keyword}")
                return False

        # 必须是 SELECT
        if not sql_upper.strip().startswith("SELECT"):
            return False

        return True

    def _estimate_confidence(self, response: ChatResponse) -> float:
        """估算置信度"""
        # 基于响应质量估算
        base_confidence = 0.8

        # 根据延迟调整
        if response.latency_ms < 1000:
            base_confidence += 0.1
        elif response.latency_ms > 3000:
            base_confidence -= 0.1

        # 根据内容长度调整
        content_len = len(response.message.content)
        if content_len < 50:
            base_confidence -= 0.2
        elif content_len > 500:
            base_confidence -= 0.1

        return min(max(base_confidence, 0.5), 0.95)


class QueryExecutor:
    """
    PY-11-004: 安全查询执行

    执行 SQL 并返回结果
    """

    async def execute(
        self,
        sql: str,
        db_type: str = "postgresql",
        max_rows: int = 100,
    ) -> QueryResult:
        """
        执行 SQL 查询
        """
        request_id = str(uuid.uuid4())
        start_time = datetime.utcnow()

        # TODO: 实际数据库连接和执行
        # 这里返回模拟数据

        # 模拟执行
        mock_data = [
            {"id": 1, "name": "示例1", "value": 100},
            {"id": 2, "name": "示例2", "value": 200},
        ]

        columns = ["id", "name", "value"]
        row_count = len(mock_data)

        latency = (datetime.utcnow() - start_time).total_seconds() * 1000

        return QueryResult(
            request_id=request_id,
            data=mock_data[:max_rows],
            columns=columns,
            row_count=row_count,
            execution_time_ms=latency,
            source_references=["数据库查询"],
        )


class NL2SQLPipeline:
    """
    PY-11: NL2SQL 完整流程
    """

    def __init__(self):
        self.generator = SQLGenerator()
        self.executor = QueryExecutor()

    async def process(self, request: NL2SQLRequest) -> Dict[str, Any]:
        """
        完整处理流程:
        1. SQL 生成
        2. 安全检查
        3. 执行查询
        4. 结果溯源
        """
        # 生成 SQL
        sql_result = await self.generator.generate_sql(request)

        if not sql_result.safety_check_passed:
            return {
                "status": "rejected",
                "reason": "SQL 安全检查未通过",
                "sql": sql_result.sql,
                "explanation": sql_result.explanation,
            }

        # 执行查询
        query_result = await self.executor.execute(
            sql_result.sql,
            request.database_type,
            request.max_results,
        )

        return {
            "status": "success",
            "sql": sql_result.sql,
            "explanation": sql_result.explanation,
            "confidence": sql_result.confidence,
            "data": query_result.data,
            "row_count": query_result.row_count,
            "execution_time_ms": query_result.execution_time_ms,
        }