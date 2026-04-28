"""PY-03 可视化公式编排引擎 API 路由"""

import uuid
from typing import Any, Dict, List

from fastapi import APIRouter, HTTPException, status
from loguru import logger

from cgbase_ai.formula.models import (
    FormulaExecuteRequest,
    FormulaExecuteResponse,
    FormulaValidateRequest,
    FormulaValidateResponse,
    FunctionCategory,
    FunctionMeta,
)
from cgbase_ai.formula.safe_executor import SafeFormulaExecutor, ScienceFunctionLibrary

router = APIRouter()

# 全局执行器
_executor = SafeFormulaExecutor()


@router.post("/validate", response_model=FormulaValidateResponse)
async def validate_formula(request: FormulaValidateRequest):
    """
    PY-03-003: 验证公式语法

    - AST 解析
    - 安全校验
    - 变量识别
    """
    result = _executor.validate(request)
    return result


@router.post("/execute", response_model=FormulaExecuteResponse)
async def execute_formula(request: FormulaExecuteRequest):
    """
    PY-03-004: 执行公式

    - 安全沙箱执行
    - 超时控制
    - 资源限制
    """
    result = _executor.execute(request)
    return result


@router.get("/functions", response_model=List[FunctionMeta])
async def list_functions(category: FunctionCategory = None):
    """
    PY-03-007: 查询可用函数列表

    包括:
    - 数学函数
    - 统计函数
    - 空间计算函数
    - 时序计算函数
    """
    all_functions = []

    # 数学函数
    math_funcs = ScienceFunctionLibrary.get_math_functions()
    for name, func in math_funcs.items():
        all_functions.append(
            FunctionMeta(
                name=name,
                category=FunctionCategory.MATH,
                description=f"数学函数: {name}",
                return_type="float",
                example=f"{name}(x)",
            )
        )

    # 统计函数
    stats_funcs = ScienceFunctionLibrary.get_statistics_functions()
    for name, func in stats_funcs.items():
        all_functions.append(
            FunctionMeta(
                name=name,
                category=FunctionCategory.STATISTICS,
                description=f"统计函数: {name}",
                return_type="float",
                example=f"{name}([1, 2, 3])",
            )
        )

    # NumPy 函数
    numpy_funcs = ScienceFunctionLibrary.get_numpy_functions()
    for name, func in numpy_funcs.items():
        all_functions.append(
            FunctionMeta(
                name=name,
                category=FunctionCategory.MATH,
                description=f"NumPy 函数: {name}",
                return_type="array",
                example=f"{name}(array)",
            )
        )

    # 空间函数
    spatial_funcs = ScienceFunctionLibrary.get_spatial_functions()
    for name, func in spatial_funcs.items():
        all_functions.append(
            FunctionMeta(
                name=name,
                category=FunctionCategory.SPATIAL,
                description=f"空间计算: {name}",
                return_type="float/tuple",
                example=f"{name}(coords)",
            )
        )

    # 时序函数
    timeseries_funcs = ScienceFunctionLibrary.get_timeseries_functions()
    for name, func in timeseries_funcs.items():
        all_functions.append(
            FunctionMeta(
                name=name,
                category=FunctionCategory.TIMESERIES,
                description=f"时序计算: {name}",
                return_type="list/tuple",
                example=f"{name}(data)",
            )
        )

    # 过滤类别
    if category:
        all_functions = [f for f in all_functions if f.category == category]

    return all_functions


@router.post("/execute/batch")
async def execute_batch(requests: List[FormulaExecuteRequest]):
    """
    批量执行公式
    """
    results = []
    for req in requests:
        result = _executor.execute(req)
        results.append(result)

    return results


@router.post("/convert/to-json")
async def convert_formula_to_json(expression: str):
    """
    将公式转换为 JSON 结构

    用于前端可视化展示
    """
    try:
        import ast

        tree = ast.parse(expression, mode="exec")

        def node_to_dict(node):
            """将 AST 节点转换为字典"""
            if isinstance(node, ast.Module):
                return {
                    "type": "Module",
                    "body": [node_to_dict(n) for n in node.body],
                }
            elif isinstance(node, ast.Assign):
                return {
                    "type": "Assign",
                    "targets": [node_to_dict(t) for t in node.targets],
                    "value": node_to_dict(node.value),
                }
            elif isinstance(node, ast.Name):
                return {
                    "type": "Name",
                    "id": node.id,
                    "ctx": node.ctx.__class__.__name__,
                }
            elif isinstance(node, ast.Constant):
                return {
                    "type": "Constant",
                    "value": node.value,
                }
            elif isinstance(node, ast.BinOp):
                return {
                    "type": "BinOp",
                    "op": node.op.__class__.__name__,
                    "left": node_to_dict(node.left),
                    "right": node_to_dict(node.right),
                }
            elif isinstance(node, ast.Call):
                return {
                    "type": "Call",
                    "func": node_to_dict(node.func),
                    "args": [node_to_dict(a) for a in node.args],
                }
            elif isinstance(node, ast.ListComp):
                return {
                    "type": "ListComp",
                    "elt": node_to_dict(node.elt),
                    "generators": [
                        {
                            "target": node_to_dict(g.target),
                            "iter": node_to_dict(g.iter),
                        }
                        for g in node.generators
                    ],
                }
            elif isinstance(node, ast.For):
                return {
                    "type": "For",
                    "target": node_to_dict(node.target),
                    "iter": node_to_dict(node.iter),
                    "body": [node_to_dict(n) for n in node.body],
                }
            else:
                return {
                    "type": node.__class__.__name__,
                    "fields": [
                        (field, getattr(node, field, None))
                        for field in node._fields
                    ],
                }

        json_tree = node_to_dict(tree)
        return {"expression": expression, "ast": json_tree}

    except Exception as e:
        raise HTTPException(status_code=400, detail=f"转换失败: {str(e)}")


@router.get("/examples")
async def get_formula_examples():
    """
    获取公式示例

    用于帮助用户学习公式语法
    """
    examples = [
        {
            "name": "简单计算",
            "expression": "result = a + b * c",
            "description": "基本四则运算",
            "input_vars": ["a", "b", "c"],
        },
        {
            "name": "列表求和",
            "expression": "result = sum([i * 2 for i in range(10)])",
            "description": "列表推导式求和",
            "input_vars": [],
        },
        {
            "name": "平均值计算",
            "expression": "result = mean(data)",
            "description": "计算平均值",
            "input_vars": ["data"],
        },
        {
            "name": "移动平均",
            "expression": "result = moving_avg(data, window=5)",
            "description": "计算移动平均",
            "input_vars": ["data"],
        },
        {
            "name": "循环累加",
            "expression": """
total = 0
for i in range(10):
    total = total + i
result = total
""",
            "description": "循环累加计算",
            "input_vars": [],
        },
        {
            "name": "条件判断",
            "expression": """
if value > threshold:
    result = value * 2
else:
    result = value
""",
            "description": "条件分支",
            "input_vars": ["value", "threshold"],
        },
        {
            "name": "矩阵运算",
            "expression": "result = dot(matrix_a, matrix_b)",
            "description": "矩阵乘法",
            "input_vars": ["matrix_a", "matrix_b"],
        },
        {
            "name": "面积计算",
            "expression": "result = area(coords)",
            "description": "多边形面积",
            "input_vars": ["coords"],
        },
    ]

    return examples