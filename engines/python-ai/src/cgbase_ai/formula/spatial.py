"""PY-03-007 空间计算函数库"""

import math
from typing import Any, Dict, List, Tuple

import numpy as np

try:
    from shapely.geometry import Point, Polygon, LineString
    SHAPELY_AVAILABLE = True
except ImportError:
    SHAPELY_AVAILABLE = False


class SpatialCalculator:
    """
    空间计算函数

    提供面积、距离、缓冲区等计算
    """

    @staticmethod
    def area(coords: List[Tuple[float, float]]) -> float:
        """
        计算多边形面积

        Args:
            coords: 坐标点列表 [(x, y), ...]

        Returns:
            面积值（正数表示顺时针，负数表示逆时针）
        """
        if len(coords) < 3:
            return 0.0

        # 使用鞋带公式
        n = len(coords)
        area = 0.0
        for i in range(n):
            j = (i + 1) % n
            area += coords[i][0] * coords[j][1]
            area -= coords[j][0] * coords[i][1]

        return abs(area) / 2.0

    @staticmethod
    def distance(point1: Tuple[float, float], point2: Tuple[float, float]) -> float:
        """
        计算两点距离

        Args:
            point1: 第一个点 (x, y)
            point2: 第二个点 (x, y)

        Returns:
            欧氏距离
        """
        return math.sqrt(
            (point2[0] - point1[0]) ** 2 + (point2[1] - point1[1]) ** 2
        )

    @staticmethod
    def centroid(coords: List[Tuple[float, float]]) -> Tuple[float, float]:
        """
        计算多边形中心点

        Args:
            coords: 坐标点列表

        Returns:
            中心点坐标 (x, y)
        """
        if not coords:
            return (0.0, 0.0)

        x_sum = sum(c[0] for c in coords)
        y_sum = sum(c[1] for c in coords)

        return (x_sum / len(coords), y_sum / len(coords))

    @staticmethod
    def buffer(coords: List[Tuple[float, float]], radius: float) -> List[Tuple[float, float]]:
        """
        计算缓冲区

        Args:
            coords: 坐标点列表
            radius: 缓冲区半径

        Returns:
            缓冲区边界坐标
        """
        if SHAPELY_AVAILABLE:
            polygon = Polygon(coords)
            buffered = polygon.buffer(radius)
            return list(buffered.exterior.coords)
        else:
            # 简化实现：向外扩展
            center = SpatialCalculator.centroid(coords)
            return [
                (c[0] + (c[0] - center[0]) * radius / 100,
                 c[1] + (c[1] - center[1]) * radius / 100)
                for c in coords
            ]

    @staticmethod
    def haversine_distance(
        coord1: Tuple[float, float],
        coord2: Tuple[float, float],
        unit: str = "km"
    ) -> float:
        """
        计算经纬度距离（Haversine 公式）

        Args:
            coord1: (纬度, 经度)
            coord2: (纬度, 经度)
            unit: 单位 km 或 m

        Returns:
            距离
        """
        lat1, lon1 = coord1
        lat2, lon2 = coord2

        # 转换为弧度
        lat1_rad = math.radians(lat1)
        lat2_rad = math.radians(lat2)
        delta_lat = math.radians(lat2 - lat1)
        delta_lon = math.radians(lon2 - lon1)

        # Haversine 公式
        a = math.sin(delta_lat / 2) ** 2 + \
            math.cos(lat1_rad) * math.cos(lat2_rad) * \
            math.sin(delta_lon / 2) ** 2

        c = 2 * math.asin(math.sqrt(a))

        # 地球半径
        r = 6371.0 if unit == "km" else 6371000.0

        return c * r

    @staticmethod
    def grid_distance(
        coord1: Tuple[int, int],
        coord2: Tuple[int, int]
    ) -> int:
        """
        计算网格距离（曼哈顿距离）

        Args:
            coord1: (row, col)
            coord2: (row, col)

        Returns:
            曼哈顿距离
        """
        return abs(coord2[0] - coord1[0]) + abs(coord2[1] - coord1[1])

    @staticmethod
    def diagonal_distance(
        coord1: Tuple[int, int],
        coord2: Tuple[int, int]
    ) -> float:
        """
        计算网格对角距离

        Args:
            coord1: (row, col)
            coord2: (row, col)

        Returns:
            对角距离
        """
        dr = abs(coord2[0] - coord1[0])
        dc = abs(coord2[1] - coord1[1])
        return max(dr, dc) + (min(dr, dc) * 0.414)