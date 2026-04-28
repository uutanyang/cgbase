"""PY-03 Python AST 安全解析与执行引擎"""

import ast
import signal
import threading
import time
import uuid
from contextlib import contextmanager
from typing import Any, Dict, List, Optional, Set, Tuple

import numpy as np
from loguru import logger

from cgbase_ai.formula.models import (
    FormulaExecuteRequest,
    FormulaExecuteResponse,
    FormulaValidateRequest,
    FormulaValidateResponse,
    FormulaStatus,
    SafeExecutionConfig,
)


class FormulaSecurityError(Exception):
    """公式安全错误"""

    pass


class FormulaTimeoutError(Exception):
    """公式超时错误"""

    pass


class ASTValidator(ast.NodeVisitor):
    """
    PY-03-003: AST 安全校验器

    校验 AST 是否包含不安全的操作
    """

    FORBIDDEN_NODES = {
        # 禁止导入
        ast.Import,
        ast.ImportFrom,
        # 禁止全局/本地变量访问
        ast.Global,
        # 禁止属性访问危险属性
        # 禁止异步操作
        ast.AsyncFor,
        ast.AsyncWith,
        ast.AsyncFunctionDef,
        # 禁止类定义
        ast.ClassDef,
        # 禁止删除
        ast.Delete,
        # 禁止异常处理中获取异常信息
        # 需单独处理 Try 节点
    }

    def __init__(self, config: SafeExecutionConfig):
        self.config = config
        self.errors: List[str] = []
        self.warnings: List[str] = []
        self.input_vars: Set[str] = set()

    def visit(self, node: ast.AST) -> None:
        """访问节点"""
        # 检查禁止的节点类型
        if type(node) in self.FORBIDDEN_NODES:
            self.errors.append(f"禁止使用的语法结构: {type(node).__name__}")
            return

        # 特殊节点检查
        if isinstance(node, ast.Name):
            self._check_name(node)
        elif isinstance(node, ast.Call):
            self._check_call(node)
        elif isinstance(node, ast.Attribute):
            self._check_attribute(node)
        elif isinstance(node, ast.Subscript):
            self._check_subscript(node)
        elif isinstance(node, ast.For):
            self._check_for(node)
        elif isinstance(node, ast.While):
            self._check_while(node)

        # 继续遍历子节点
        self.generic_visit(node)

    def _check_name(self, node: ast.Name) -> None:
        """检查变量名"""
        name = node.id

        # 检查是否为禁止的内置函数
        if name in self.config.forbidden_functions:
            self.errors.append(f"禁止使用的函数: {name}")
            return

        # 收集输入变量
        if isinstance(node.ctx, ast.Load):
            # 如果不是允许的函数或常量，则是输入变量
            allowed_names = set(self.config.allowed_functions) | set(self.config.allowed_modules)
            allowed_names |= {"True", "False", "None", "result", "np", "numpy", "math", "scipy"}

            if name not in allowed_names:
                self.input_vars.add(name)

    def _check_call(self, node: ast.Call) -> None:
        """检查函数调用"""
        func_name = self._get_func_name(node)

        if func_name:
            # 检查禁止的函数
            if func_name in self.config.forbidden_functions:
                self.errors.append(f"禁止调用的函数: {func_name}")
                return

            # 检查是否为允许的函数
            allowed_funcs = set(self.config.allowed_functions)
            allowed_funcs |= {
                # numpy 函数
                "array", "zeros", "ones", "arange", "linspace",
                "sum", "mean", "std", "var", "min", "max",
                "sqrt", "abs", "log", "log10", "exp", "power",
                "dot", "transpose", "reshape", "concatenate",
                # math 函数
                "sin", "cos", "tan", "asin", "acos", "atan",
                "floor", "ceil", "round",
                # 其他
                "range", "len", "enumerate", "zip", "map", "filter",
            }

            if func_name not in allowed_funcs:
                self.warnings.append(f"未知的函数调用: {func_name}")

    def _get_func_name(self, node: ast.Call) -> Optional[str]:
        """获取函数名"""
        if isinstance(node.func, ast.Name):
            return node.func.id
        elif isinstance(node.func, ast.Attribute):
            return node.func.attr
        return None

    def _check_attribute(self, node: ast.Attribute) -> None:
        """检查属性访问"""
        attr = node.attr

        # 禁止访问的危险属性
        forbidden_attrs = {
            "__class__", "__bases__", "__subclasses__", "__mro__",
            "__globals__", "__locals__", "__code__", "__dict__",
            "__import__", "__builtins__", "__doc__",
        }

        if attr in forbidden_attrs:
            self.errors.append(f"禁止访问的属性: {attr}")

    def _check_subscript(self, node: ast.Subscript) -> None:
        """检查下标访问"""
        # 允许正常下标访问
        pass

    def _check_for(self, node: ast.For) -> None:
        """检查 for 循环"""
        # 添加循环深度警告
        if len(list(ast.walk(node.body))) > 50:
            self.warnings.append("循环体过于复杂，可能影响性能")

    def _check_while(self, node: ast.While) -> None:
        """检查 while 循环"""
        self.warnings.append("while 循环可能导致无限循环，建议使用 for 循环")


class SafeFormulaExecutor:
    """
    PY-03-004: 安全公式执行引擎

    在沙箱环境中执行公式
    """

    def __init__(self, config: SafeExecutionConfig = None):
        self.config = config or SafeExecutionConfig()

    def validate(self, request: FormulaValidateRequest) -> FormulaValidateResponse:
        """
        PY-03-003: 验证公式语法

        解析 AST 并进行安全校验
        """
        try:
            # 解析 AST
            tree = ast.parse(request.expression, mode="exec")

            # AST 校验
            validator = ASTValidator(self.config)
            validator.visit(tree)

            # 获取 AST dump
            ast_dump = ast.dump(tree, indent=2)

            return FormulaValidateResponse(
                is_valid=len(validator.errors) == 0,
                errors=validator.errors,
                warnings=validator.warnings,
                input_vars=list(validator.input_vars),
                ast_dump=ast_dump,
            )

        except SyntaxError as e:
            return FormulaValidateResponse(
                is_valid=False,
                errors=[f"语法错误: {e.msg} (行 {e.lineno})"],
                warnings=[],
                input_vars=[],
            )
        except Exception as e:
            return FormulaValidateResponse(
                is_valid=False,
                errors=[f"解析错误: {str(e)}"],
                warnings=[],
                input_vars=[],
            )

    def execute(self, request: FormulaExecuteRequest) -> FormulaExecuteResponse:
        """
        PY-03-004: 执行公式

        在安全沙箱中执行
        """
        request_id = str(uuid.uuid4())
        start_time = time.time()

        # 先验证
        validate_result = self.validate(FormulaValidateRequest(expression=request.expression))
        if not validate_result.is_valid:
            return FormulaExecuteResponse(
                request_id=request_id,
                status=FormulaStatus.INVALID,
                error="公式验证失败: " + "; ".join(validate_result.errors),
                execution_time_ms=(time.time() - start_time) * 1000,
            )

        try:
            # 解析 AST
            tree = ast.parse(request.expression, mode="exec")

            # 构建安全执行环境
            safe_globals = self._build_safe_globals(request.variables)
            safe_locals = {}

            # 执行，带超时和资源限制
            result = self._execute_with_timeout(
                tree,
                safe_globals,
                safe_locals,
                request.timeout_ms / 1000,
                request.max_iterations,
            )

            # 获取结果
            if "result" in safe_locals:
                final_result = safe_locals["result"]
            else:
                final_result = result

            execution_time = (time.time() - start_time) * 1000

            return FormulaExecuteResponse(
                request_id=request_id,
                status=FormulaStatus.COMPLETED,
                result=final_result,
                execution_time_ms=execution_time,
                ast_dump=ast.dump(tree, indent=2),
            )

        except FormulaTimeoutError:
            return FormulaExecuteResponse(
                request_id=request_id,
                status=FormulaStatus.ERROR,
                error="执行超时",
                execution_time_ms=(time.time() - start_time) * 1000,
            )
        except FormulaSecurityError as e:
            return FormulaExecuteResponse(
                request_id=request_id,
                status=FormulaStatus.ERROR,
                error=f"安全错误: {str(e)}",
                execution_time_ms=(time.time() - start_time) * 1000,
            )
        except Exception as e:
            return FormulaExecuteResponse(
                request_id=request_id,
                status=FormulaStatus.ERROR,
                error=f"执行错误: {str(e)}",
                execution_time_ms=(time.time() - start_time) * 1000,
            )

    def _build_safe_globals(self, variables: Dict[str, Any]) -> Dict[str, Any]:
        """
        构建安全的全局执行环境
        """
        import math
        import statistics

        safe_globals = {
            # 允许的内置函数
            "__builtins__": {
                "abs": abs,
                "max": max,
                "min": min,
                "sum": sum,
                "len": len,
                "round": round,
                "int": int,
                "float": float,
                "str": str,
                "list": list,
                "dict": dict,
                "tuple": tuple,
                "range": range,
                "enumerate": enumerate,
                "zip": zip,
                "map": map,
                "filter": filter,
                "sorted": sorted,
                "reversed": reversed,
                "True": True,
                "False": False,
                "None": None,
                "print": lambda *args: None,  # 禁止输出
            },
            # numpy
            "np": np,
            "numpy": np,
            "array": np.array,
            "zeros": np.zeros,
            "ones": np.ones,
            "arange": np.arange,
            "linspace": np.linspace,
            "dot": np.dot,
            "sqrt": np.sqrt,
            "power": np.power,
            "log": np.log,
            "log10": np.log10,
            "exp": np.exp,
            "sin": np.sin,
            "cos": np.cos,
            "tan": np.tan,
            # math
            "math": math,
            # statistics
            "statistics": statistics,
            "mean": statistics.mean,
            "stdev": statistics.stdev,
            "variance": statistics.variance,
            # scipy (部分)
            "scipy": None,  # 需要单独导入
        }

        # 添加用户变量
        safe_globals.update(variables)

        return safe_globals

    def _execute_with_timeout(
        self,
        tree: ast.AST,
        globals_dict: Dict[str, Any],
        locals_dict: Dict[str, Any],
        timeout: float,
        max_iterations: int,
    ) -> Any:
        """
        带超时的执行

        使用线程和信号实现超时控制
        """
        result = None
        exception = None

        # 修改 AST，添加迭代计数
        modified_tree = self._add_iteration_counter(tree, max_iterations)

        def execute():
            try:
                exec(compile(modified_tree, "<formula>", "exec"), globals_dict, locals_dict)
            except Exception as e:
                nonlocal exception
                exception = e

        # 创建线程执行
        thread = threading.Thread(target=execute)
        thread.start()
        thread.join(timeout=timeout)

        if thread.is_alive():
            # 超时
            raise FormulaTimeoutError(f"执行超时: {timeout}秒")

        if exception:
            raise exception

        return result

    def _add_iteration_counter(self, tree: ast.AST, max_iterations: int) -> ast.AST:
        """
        PY-03-005: 为循环添加迭代计数限制

        修改 AST，在循环中添加计数器检查
        """
        # 创建迭代计数器
        counter_init = ast.Assign(
            targets=[ast.Name(id="_iter_count", ctx=ast.Store())],
            value=ast.Constant(value=0),
        )

        # 创建计数器检查函数
        check_func = ast.FunctionDef(
            name="_check_iter",
            args=ast.arguments(
                posonlyargs=[],
                args=[],
                kwonlyargs=[],
                kw_defaults=[],
                defaults=[],
            ),
            body=[
                ast.Assign(
                    targets=[ast.Name(id="_iter_count", ctx=ast.Store())],
                    value=ast.BinOp(
                        left=ast.Name(id="_iter_count", ctx=ast.Load()),
                        op=ast.Add(),
                        right=ast.Constant(value=1),
                    ),
                ),
                ast.If(
                    test=ast.Compare(
                        left=ast.Name(id="_iter_count", ctx=ast.Load()),
                        ops=[ast.Gt()],
                        comparators=[ast.Constant(value=max_iterations)],
                    ),
                    body=[
                        ast.Raise(
                            exc=ast.Call(
                                func=ast.Name(id="RuntimeError", ctx=ast.Load()),
                                args=[ast.Constant(value=f"迭代次数超限: {max_iterations}")],
                                keywords=[],
                            ),
                        ),
                    ],
                    orelse=[],
                ),
            ],
            decorator_list=[],
        )

        # 修改循环节点，添加计数检查
        class LoopModifier(ast.NodeTransformer):
            def visit_For(self, node: ast.For) -> ast.For:
                # 在循环体开头添加计数检查
                check_call = ast.Expr(
                    value=ast.Call(
                        func=ast.Name(id="_check_iter", ctx=ast.Load()),
                        args=[],
                        keywords=[],
                    ),
                )
                node.body.insert(0, check_call)
                return self.generic_visit(node)

            def visit_While(self, node: ast.While) -> ast.While:
                check_call = ast.Expr(
                    value=ast.Call(
                        func=ast.Name(id="_check_iter", ctx=ast.Load()),
                        args=[],
                        keywords=[],
                    ),
                )
                node.body.insert(0, check_call)
                return self.generic_visit(node)

        # 应用修改
        modifier = LoopModifier()
        modified_tree = modifier.visit(tree)

        # 在模块开头添加计数器和检查函数
        if isinstance(modified_tree, ast.Module):
            modified_tree.body.insert(0, counter_init)
            modified_tree.body.insert(1, check_func)

        ast.fix_missing_locations(modified_tree)
        return modified_tree


# 科学计算函数库
class ScienceFunctionLibrary:
    """
    PY-03-007: 科学计算函数库
    """

    @staticmethod
    def get_math_functions() -> Dict[str, Any]:
        """数学函数"""
        import math

        return {
            "sin": math.sin,
            "cos": math.cos,
            "tan": math.tan,
            "asin": math.asin,
            "acos": math.acos,
            "atan": math.atan,
            "sqrt": math.sqrt,
            "log": math.log,
            "log10": math.log10,
            "exp": math.exp,
            "pow": math.pow,
            "floor": math.floor,
            "ceil": math.ceil,
            "factorial": math.factorial,
        }

    @staticmethod
    def get_statistics_functions() -> Dict[str, Any]:
        """统计函数"""
        import statistics

        return {
            "mean": statistics.mean,
            "median": statistics.median,
            "stdev": statistics.stdev,
            "variance": statistics.variance,
            "mode": statistics.mode,
        }

    @staticmethod
    def get_numpy_functions() -> Dict[str, Any]:
        """NumPy 函数"""
        return {
            "array": np.array,
            "zeros": np.zeros,
            "ones": np.ones,
            "arange": np.arange,
            "linspace": np.linspace,
            "sum": np.sum,
            "mean": np.mean,
            "std": np.std,
            "var": np.var,
            "min": np.min,
            "max": np.max,
            "argmin": np.argmin,
            "argmax": np.argmax,
            "dot": np.dot,
            "transpose": np.transpose,
            "reshape": np.reshape,
            "concatenate": np.concatenate,
            "sqrt": np.sqrt,
            "abs": np.abs,
            "power": np.power,
            "log": np.log,
            "exp": np.exp,
        }

    @staticmethod
    def get_spatial_functions() -> Dict[str, Any]:
        """空间计算函数"""
        from cgbase_ai.formula.spatial import SpatialCalculator

        return {
            "area": SpatialCalculator.area,
            "distance": SpatialCalculator.distance,
            "centroid": SpatialCalculator.centroid,
            "buffer": SpatialCalculator.buffer,
        }

    @staticmethod
    def get_timeseries_functions() -> Dict[str, Any]:
        """时序计算函数"""
        from cgbase_ai.formula.timeseries import TimeSeriesCalculator

        return {
            "moving_avg": TimeSeriesCalculator.moving_avg,
            "trend": TimeSeriesCalculator.trend,
            "growth_rate": TimeSeriesCalculator.growth_rate,
        }