"""PY-03 可视化公式编排引擎单元测试"""

import pytest
from cgbase_ai.formula.models import (
    FormulaExecuteRequest,
    FormulaValidateRequest,
    FormulaStatus,
    SafeExecutionConfig,
)
from cgbase_ai.formula.safe_executor import SafeFormulaExecutor, ASTValidator
from cgbase_ai.formula.spatial import SpatialCalculator
from cgbase_ai.formula.timeseries import TimeSeriesCalculator


@pytest.fixture
def executor():
    """公式执行器 fixture"""
    return SafeFormulaExecutor()


class TestASTValidator:
    """AST 校验器测试"""

    def test_valid_expression(self):
        """PY-03-003: 测试有效表达式"""
        config = SafeExecutionConfig()
        validator = ASTValidator(config)

        import ast
        tree = ast.parse("result = a + b", mode="exec")
        validator.visit(tree)

        assert len(validator.errors) == 0

    def test_forbidden_function(self):
        """PY-03-003: 测试禁止函数"""
        config = SafeExecutionConfig()
        validator = ASTValidator(config)

        import ast
        tree = ast.parse("result = exec('code')", mode="exec")
        validator.visit(tree)

        assert len(validator.errors) > 0
        assert "exec" in validator.errors[0]

    def test_import_detection(self):
        """PY-03-003: 测试导入检测"""
        config = SafeExecutionConfig()
        validator = ASTValidator(config)

        import ast
        tree = ast.parse("import os", mode="exec")
        validator.visit(tree)

        assert len(validator.errors) > 0


class TestSafeFormulaExecutor:
    """安全公式执行器测试"""

    def test_validate_valid(self, executor):
        """PY-03-003: 测试验证有效公式"""
        request = FormulaValidateRequest(expression="result = a + b")
        response = executor.validate(request)

        assert response.is_valid is True
        assert len(response.errors) == 0
        assert "a" in response.input_vars
        assert "b" in response.input_vars

    def test_validate_invalid_syntax(self, executor):
        """PY-03-003: 测试验证无效语法"""
        request = FormulaValidateRequest(expression="result = a +")
        response = executor.validate(request)

        assert response.is_valid is False
        assert len(response.errors) > 0

    def test_validate_forbidden(self, executor):
        """PY-03-003: 测试验证禁止操作"""
        request = FormulaValidateRequest(expression="result = exec('print(1)')")
        response = executor.validate(request)

        assert response.is_valid is False

    def test_execute_simple(self, executor):
        """PY-03-004: 测试简单执行"""
        request = FormulaExecuteRequest(
            expression="result = a + b",
            variables={"a": 10, "b": 20},
        )
        response = executor.execute(request)

        assert response.status == FormulaStatus.COMPLETED
        assert response.result == 30

    def test_execute_with_loop(self, executor):
        """PY-03-005: 测试循环执行"""
        request = FormulaExecuteRequest(
            expression="""
total = 0
for i in range(5):
    total = total + i
result = total
""",
            variables={},
        )
        response = executor.execute(request)

        assert response.status == FormulaStatus.COMPLETED
        assert response.result == 10  # 0 + 1 + 2 + 3 + 4

    def test_execute_with_condition(self, executor):
        """PY-03-006: 测试条件执行"""
        request = FormulaExecuteRequest(
            expression="""
if value > 50:
    result = 'large'
else:
    result = 'small'
""",
            variables={"value": 75},
        )
        response = executor.execute(request)

        assert response.status == FormulaStatus.COMPLETED
        assert response.result == "large"

    def test_execute_with_numpy(self, executor):
        """PY-03-007: 测试 NumPy 函数"""
        request = FormulaExecuteRequest(
            expression="result = sum(array([1, 2, 3, 4, 5]))",
            variables={},
        )
        response = executor.execute(request)

        assert response.status == FormulaStatus.COMPLETED
        assert response.result == 15

    def test_execute_timeout(self, executor):
        """PY-03-004: 测试超时"""
        request = FormulaExecuteRequest(
            expression="""
while True:
    pass
""",
            variables={},
            timeout_ms=1000,
        )
        response = executor.execute(request)

        # 应该超时或被拒绝
        assert response.status in [FormulaStatus.ERROR, FormulaStatus.INVALID]

    def test_execute_max_iterations(self, executor):
        """PY-03-005: 测试迭代限制"""
        request = FormulaExecuteRequest(
            expression="""
total = 0
for i in range(1000000):
    total = total + i
result = total
""",
            variables={},
            max_iterations=10000,
        )
        response = executor.execute(request)

        # 应该因迭代超限而失败
        assert response.status == FormulaStatus.ERROR


class TestSpatialCalculator:
    """空间计算测试"""

    def test_area(self):
        """PY-03-007: 测试面积计算"""
        coords = [(0, 0), (10, 0), (10, 10), (0, 10)]
        area = SpatialCalculator.area(coords)
        assert area == 100.0

    def test_distance(self):
        """PY-03-007: 测试距离计算"""
        dist = SpatialCalculator.distance((0, 0), (3, 4))
        assert dist == 5.0

    def test_centroid(self):
        """PY-03-007: 测试中心点"""
        coords = [(0, 0), (10, 0), (10, 10), (0, 10)]
        center = SpatialCalculator.centroid(coords)
        assert center == (5.0, 5.0)

    def test_haversine(self):
        """PY-03-007: 测试经纬度距离"""
        # 北京到上海约 1000km
        dist = SpatialCalculator.haversine_distance(
            (39.9, 116.4),  # 北京
            (31.2, 121.5),  # 上海
        )
        assert dist > 800  # 大于 800km


class TestTimeSeriesCalculator:
    """时序计算测试"""

    def test_moving_avg(self):
        """PY-03-007: 测试移动平均"""
        data = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
        result = TimeSeriesCalculator.moving_avg(data, window=3)

        # 第三个点: (1+2+3)/3 = 2
        assert result[2] == 2.0

    def test_trend(self):
        """PY-03-007: 测试趋势"""
        data = [1, 2, 3, 4, 5]
        slope, intercept = TimeSeriesCalculator.trend(data)

        # 上升趋势
        assert slope > 0

    def test_growth_rate(self):
        """PY-03-007: 测试增长率"""
        data = [100, 110, 121]
        rates = TimeSeriesCalculator.growth_rate(data)

        # 110 -> 121: 10% 增长
        assert rates[2] == pytest.approx(10.0, rel=0.1)

    def test_detect_anomaly(self):
        """PY-03-007: 测试异常检测"""
        data = [1, 2, 3, 100, 4, 5]  # 100 是异常值
        anomalies = TimeSeriesCalculator.detect_anomaly(data)

        assert 3 in anomalies  # 索引 3 的值 100 是异常


# 运行测试
if __name__ == "__main__":
    pytest.main([__file__, "-v"])