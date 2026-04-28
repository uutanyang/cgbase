"""PY-03-007 时序计算函数库"""

import math
from typing import Any, Dict, List, Optional, Tuple

import numpy as np

try:
    from scipy import stats
    SCIPY_AVAILABLE = True
except ImportError:
    SCIPY_AVAILABLE = False


class TimeSeriesCalculator:
    """
    时序计算函数

    提供移动平均、趋势分析等计算
    """

    @staticmethod
    def moving_avg(data: List[float], window: int = 5) -> List[float]:
        """
        移动平均

        Args:
            data: 时序数据
            window: 窗口大小

        Returns:
            移动平均结果
        """
        if len(data) < window:
            return data

        result = []
        for i in range(len(data)):
            if i < window - 1:
                # 前几个点使用部分窗口
                result.append(np.mean(data[:i + 1]))
            else:
                result.append(np.mean(data[i - window + 1:i + 1]))

        return result

    @staticmethod
    def exponential_smoothing(data: List[float], alpha: float = 0.3) -> List[float]:
        """
        指数平滑

        Args:
            data: 时序数据
            alpha: 平滑系数

        Returns:
            平滑结果
        """
        if not data:
            return []

        result = [data[0]]
        for i in range(1, len(data)):
            smoothed = alpha * data[i] + (1 - alpha) * result[i - 1]
            result.append(smoothed)

        return result

    @staticmethod
    def trend(data: List[float]) -> Tuple[float, float]:
        """
        计算趋势

        Args:
            data: 时序数据

        Returns:
            (斜率, 截距) - 正斜率表示上升趋势
        """
        if len(data) < 2:
            return (0.0, data[0] if data else 0.0)

        x = np.arange(len(data))
        y = np.array(data)

        if SCIPY_AVAILABLE:
            slope, intercept, r_value, p_value, std_err = stats.linregress(x, y)
            return (slope, intercept)
        else:
            # 简化线性回归
            n = len(data)
            sum_x = np.sum(x)
            sum_y = np.sum(y)
            sum_xy = np.sum(x * y)
            sum_xx = np.sum(x * x)

            slope = (n * sum_xy - sum_x * sum_y) / (n * sum_xx - sum_x * sum_x)
            intercept = (sum_y - slope * sum_x) / n

            return (slope, intercept)

    @staticmethod
    def growth_rate(data: List[float], period: int = 1) -> List[float]:
        """
        计算增长率

        Args:
            data: 时序数据
            period: 计算周期

        Returns:
            增长率列表
        """
        if len(data) < period + 1:
            return [0.0] * len(data)

        rates = []
        for i in range(len(data)):
            if i < period:
                rates.append(0.0)
            else:
                prev_val = data[i - period]
                curr_val = data[i]
                if prev_val == 0:
                    rates.append(0.0)
                else:
                    rates.append((curr_val - prev_val) / prev_val * 100)

        return rates

    @staticmethod
    def seasonality(data: List[float], period: int = 12) -> List[float]:
        """
        计算季节性因子

        Args:
            data: 时序数据
            period: 季节周期

        Returns:
            季节性因子列表
        """
        if len(data) < period:
            return []

        # 计算平均值
        avg = np.mean(data)

        # 按周期分组计算
        seasonal_factors = []
        for i in range(period):
            season_data = [data[j] for j in range(i, len(data), period)]
            if season_data:
                season_avg = np.mean(season_data)
                seasonal_factors.append(season_avg / avg)

        return seasonal_factors

    @staticmethod
    def detect_anomaly(data: List[float], threshold: float = 2.0) -> List[int]:
        """
        异常检测

        Args:
            data: 时序数据
            threshold: 标准差倍数阈值

        Returns:
            异常点索引列表
        """
        if len(data) < 3:
            return []

        mean = np.mean(data)
        std = np.std(data)

        if std == 0:
            return []

        anomalies = []
        for i, val in enumerate(data):
            z_score = abs((val - mean) / std)
            if z_score > threshold:
                anomalies.append(i)

        return anomalies

    @staticmethod
    def autocorrelation(data: List[float], lag: int = 1) -> float:
        """
        自相关系数

        Args:
            data: 时序数据
            lag: 滞后期

        Returns:
            自相关系数
        """
        if len(data) < lag + 2:
            return 0.0

        n = len(data)
        mean = np.mean(data)
        variance = np.var(data)

        if variance == 0:
            return 0.0

        autocorr = 0.0
        for i in range(n - lag):
            autocorr += (data[i] - mean) * (data[i + lag] - mean)

        return autocorr / (n * variance)