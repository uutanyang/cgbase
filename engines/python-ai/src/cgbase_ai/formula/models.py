"""PY-03 可视化公式编排引擎数据模型"""

from datetime import datetime
from enum import Enum
from typing import Any, Dict, List, Optional

from pydantic import BaseModel, Field


class FormulaStatus(str, Enum):
    """公式状态"""

    VALID = "valid"
    INVALID = "invalid"
    EXECUTING = "executing"
    COMPLETED = "completed"
    ERROR = "error"


class FormulaMeta(BaseModel):
    """公式元数据"""

    formula_id: str
    name: str
    description: str = ""
    expression: str = Field(..., description="公式表达式")
    input_vars: List[str] = Field(default_factory=list, description="输入变量列表")
    output_var: str = Field(default="result", description="输出变量名")
    status: FormulaStatus = FormulaStatus.VALID
    created_at: datetime = Field(default_factory=datetime.utcnow)
    updated_at: datetime = Field(default_factory=datetime.utcnow)


class FormulaExecuteRequest(BaseModel):
    """公式执行请求"""

    expression: str = Field(..., description="公式表达式")
    variables: Dict[str, Any] = Field(default_factory=dict, description="变量值")
    timeout_ms: int = Field(default=10000, description="超时时间")
    max_iterations: int = Field(default=10000, description="最大迭代次数")

    class Config:
        json_schema_extra = {
            "example": {
                "expression": "result = sum([i * 2 for i in range(10)])",
                "variables": {},
                "timeout_ms": 10000,
            }
        }


class FormulaExecuteResponse(BaseModel):
    """公式执行响应"""

    request_id: str
    status: FormulaStatus
    result: Any = None
    error: Optional[str] = None
    execution_time_ms: float
    ast_dump: Optional[str] = Field(default=None, description="AST 结构")


class FormulaValidateRequest(BaseModel):
    """公式验证请求"""

    expression: str


class FormulaValidateResponse(BaseModel):
    """公式验证响应"""

    is_valid: bool
    errors: List[str] = Field(default_factory=list)
    warnings: List[str] = Field(default_factory=list)
    input_vars: List[str] = Field(default_factory=list)
    ast_dump: Optional[str] = None


class FunctionCategory(str, Enum):
    """函数类别"""

    MATH = "math"
    STATISTICS = "statistics"
    SPATIAL = "spatial"
    TIMESERIES = "timeseries"
    CARBON = "carbon"
    CUSTOM = "custom"


class FunctionMeta(BaseModel):
    """函数元数据"""

    name: str
    category: FunctionCategory
    description: str
    parameters: List[Dict[str, Any]] = Field(default_factory=list)
    return_type: str
    example: str = ""


class SafeExecutionConfig(BaseModel):
    """安全执行配置"""

    max_time_seconds: float = 10.0
    max_memory_mb: int = 100
    max_iterations: int = 10000
    max_recursion_depth: int = 100
    allowed_modules: List[str] = Field(
        default_factory=lambda: ["math", "numpy", "scipy", "statistics"],
        description="允许的模块",
    )
    allowed_functions: List[str] = Field(
        default_factory=lambda: [
            "abs", "max", "min", "sum", "len", "round", "int", "float", "str",
            "list", "dict", "range", "enumerate", "zip", "map", "filter",
            "sorted", "reversed",
        ],
        description="允许的内置函数",
    )
    forbidden_functions: List[str] = Field(
        default_factory=lambda: [
            "exec", "eval", "compile", "open", "input", "__import__",
            "globals", "locals", "vars", "dir", "getattr", "setattr",
            "delattr", "hasattr", "type", "object",
        ],
        description="禁止的函数",
    )