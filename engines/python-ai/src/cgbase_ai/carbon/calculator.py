"""PY-04 国标碳核算模型库"""

import uuid
from datetime import datetime
from typing import Any, Dict, List, Optional, Tuple

from loguru import logger

from cgbase_ai.carbon.models import (
    CarbonCalcRequest,
    CarbonCalcResponse,
    CarbonFactor,
    EmissionResult,
    EmissionScope,
    EmissionSource,
    EnergyConsumption,
    EnergyType,
    HierarchicalNode,
    HierarchicalResult,
    IndustryCode,
    ProductFootprintRequest,
    ProductFootprintResult,
    ProductLifecycleStage,
    StandardType,
)
from cgbase_ai.carbon.factors import FactorManager


class CarbonCalculator:
    """
    PY-04 碳核算计算引擎

    支持多种标准模型计算
    """

    def __init__(self, factor_manager: FactorManager = None):
        self.factor_manager = factor_manager or FactorManager()
        self.factor_manager.load_factors()

    # ==================== ISO 14064 组织碳排 ====================

    def calculate_iso14064(self, request: CarbonCalcRequest) -> CarbonCalcResponse:
        """
        PY-04-003: ISO 14064-1 组织层级碳排放计算

        计算范围1、范围2、范围3排放
        """
        request_id = str(uuid.uuid4())
        details = []
        scope_1 = 0.0
        scope_2 = 0.0
        scope_3 = 0.0
        factor_matched = {}

        for consumption in request.consumptions:
            # 匹配因子
            factor = self.factor_manager.match_factor(
                energy_type=consumption.energy_type,
                scope=consumption.scope,
                source=consumption.source,
                region=request.region,
                year=request.year,
                industry=request.industry,
            )

            if not factor:
                logger.warning(
                    f"未找到因子: {consumption.energy_type}, "
                    f"使用默认估算"
                )
                # 默认估算
                emission = self._estimate_emission(consumption)
            else:
                # 正常计算
                emission = self._calculate_emission(consumption, factor)
                factor_matched[factor.factor_id] = consumption.energy_type.value

            # 结果
            result = EmissionResult(
                scope=consumption.scope,
                emission_source=consumption.source,
                energy_type=consumption.energy_type,
                consumption=consumption.consumption,
                consumption_unit=consumption.unit,
                factor_value=factor.value if factor else 0,
                factor_unit=factor.unit if factor else "kgCO2/unit",
                emission=emission,
                emission_tCO2e=emission / 1000,
                factor_id=factor.factor_id if factor else "estimated",
                uncertainty=factor.uncertainty if factor else None,
            )

            details.append(result)

            # 按范围汇总
            if consumption.scope == EmissionScope.SCOPE_1:
                scope_1 += emission
            elif consumption.scope == EmissionScope.SCOPE_2:
                scope_2 += emission
            elif consumption.scope == EmissionScope.SCOPE_3:
                scope_3 += emission

        total = scope_1 + scope_2 + scope_3

        return CarbonCalcResponse(
            request_id=request_id,
            standard=request.standard,
            total_emission_tCO2e=total / 1000,
            scope_1_emission=scope_1 / 1000,
            scope_2_emission=scope_2 / 1000,
            scope_3_emission=scope_3 / 1000,
            details=details,
            factor_matched=factor_matched,
        )

    def _calculate_emission(
        self,
        consumption: EnergyConsumption,
        factor: CarbonFactor,
    ) -> float:
        """
        计算排放量

        E = Activity Data × Emission Factor
        """
        # 单位转换
        activity = consumption.consumption

        # 确保单位匹配
        if consumption.unit != factor.unit:
            activity = self._convert_unit(activity, consumption.unit, factor.unit)

        # 计算
        emission = activity * factor.value  # kgCO2e

        return emission

    def _convert_unit(self, value: float, from_unit: str, to_unit: str) -> float:
        """单位转换"""
        # 能源单位转换
        conversions = {
            ("t", "kg"): 1000,
            ("kg", "t"): 0.001,
            ("m³", "m3"): 1,
            ("kWh", "MJ"): 3.6,
            ("MJ", "kWh"): 0.278,
            ("GJ", "MJ"): 1000,
            ("tce", "kg"): 7000,  # 标煤
        }

        key = (from_unit, to_unit)
        if key in conversions:
            return value * conversions[key]

        return value

    def _estimate_emission(self, consumption: EnergyConsumption) -> float:
        """
        默认排放估算（无因子时）
        """
        # 使用 IPCC 默认值
        default_factors = {
            EnergyType.COAL: 2.66,
            EnergyType.NATURAL_GAS: 2.16,
            EnergyType.DIESEL: 3.16,
            EnergyType.GASOLINE: 2.98,
            EnergyType.ELECTRICITY: 0.6,
            EnergyType.LPG: 3.10,
        }

        factor = default_factors.get(consumption.energy_type, 1.0)
        return consumption.consumption * factor

    # ==================== GB/T 2589 折标煤 ====================

    def calculate_standard_coal(
        self,
        consumptions: List[EnergyConsumption],
    ) -> Tuple[float, Dict[str, float]]:
        """
        PY-04-002: GB/T 2589 综合能耗折标煤计算

        将各类能源折算为标准煤（tce）
        """
        # 折标系数 (kgce/unit)
        conversion_factors = {
            EnergyType.COAL: 0.7143,  # kgce/kg
            EnergyType.NATURAL_GAS: 1.3300,  # kgce/m³
            EnergyType.DIESEL: 1.4571,  # kgce/kg
            EnergyType.GASOLINE: 1.4714,  # kgce/kg
            EnergyType.ELECTRICITY: 0.1229,  # kgce/kWh (当量)
            EnergyType.HEAT: 0.03412,  # kgce/MJ
            EnergyType.LPG: 1.7143,  # kgce/kg
            EnergyType.STEAM: 0.1286,  # kgce/kg
        }

        total_tce = 0.0
        details = {}

        for consumption in consumptions:
            factor = conversion_factors.get(consumption.energy_type, 1.0)

            # 转换为 kgce
            kgce = consumption.consumption * factor

            # 转换为 tce
            tce = kgce / 1000

            total_tce += tce
            details[consumption.energy_type.value] = tce

        return total_tce, details

    # ==================== PAS 2050 产品碳足迹 ====================

    def calculate_product_footprint(
        self,
        request: ProductFootprintRequest,
    ) -> ProductFootprintResult:
        """
        PY-04-004: PAS 2050 产品碳足迹计算

        计算产品全生命周期碳足迹
        """
        stages_result = {}
        total_footprint = 0.0

        for stage, consumptions in request.stages.items():
            stage_calc_request = CarbonCalcRequest(
                standard=StandardType.PAS_2050,
                consumptions=consumptions,
                region=request.region,
                year=request.year,
            )

            stage_result = self.calculate_iso14064(stage_calc_request)
            stage_emission = stage_result.total_emission_tCO2e

            stages_result[stage.value] = stage_emission
            total_footprint += stage_emission

        return ProductFootprintResult(
            product_name=request.product_name,
            total_footprint_tCO2e=total_footprint,
            stages=stages_result,
        )

    # ==================== 行业补充方法学 ====================

    def calculate_industry_emission(
        self,
        industry: IndustryCode,
        consumptions: List[EnergyConsumption],
        year: int = 2024,
    ) -> CarbonCalcResponse:
        """
        PY-04-005: 行业补充方法学计算

        使用行业特定因子和方法学
        """
        request = CarbonCalcRequest(
            standard=StandardType.GHG_PROTOCOL,
            consumptions=consumptions,
            year=year,
            industry=industry,
        )

        return self.calculate_iso14064(request)

    def calculate_power_industry(
        self,
        generation_mwh: float,
        fuel_consumption: Dict[EnergyType, float],
        year: int = 2024,
    ) -> Dict[str, Any]:
        """
        PY-04-005: 电力行业特定计算方法

        包括发电煤耗、供电煤耗、碳排放强度
        """
        # 计算燃料排放
        fuel_emission = 0.0
        for fuel_type, amount in fuel_consumption.items():
            factor = self.factor_manager.match_factor(
                energy_type=fuel_type,
                scope=EmissionScope.SCOPE_1,
                source=EmissionSource.FIXED,
                year=year,
            )
            if factor:
                fuel_emission += amount * factor.value

        # 发电碳排放强度
        generation_intensity = fuel_emission / generation_mwh / 1000  # tCO2/MWh

        # 供电碳排放强度（考虑厂用电率）
        auxiliary_rate = 0.06  # 假设厂用电率 6%
        supply_intensity = generation_intensity * (1 + auxiliary_rate)

        return {
            "fuel_emission_tCO2": fuel_emission / 1000,
            "generation_mwh": generation_mwh,
            "generation_intensity_tCO2_per_MWh": generation_intensity,
            "supply_intensity_tCO2_per_MWh": supply_intensity,
        }

    # ==================== 多层级递归穿透 ====================

    def calculate_hierarchical(
        self,
        nodes_data: List[Dict[str, Any]],
    ) -> HierarchicalResult:
        """
        PY-04-006: 多层级递归穿透计算

        构建层级树并计算各层级排放
        """
        # 构建层级树
        root = self._build_hierarchy_tree(nodes_data)

        # 递归计算
        self._calculate_node_emission(root)

        # 统计
        total = root.emission
        max_depth = self._get_max_depth(root)
        node_count = self._count_nodes(root)

        return HierarchicalResult(
            root=root,
            total_emission=total,
            max_depth=max_depth,
            node_count=node_count,
        )

    def _build_hierarchy_tree(
        self,
        nodes_data: List[Dict[str, Any]],
    ) -> HierarchicalNode:
        """构建层级树"""
        # 创建节点映射
        nodes_map: Dict[str, HierarchicalNode] = {}

        for data in nodes_data:
            node = HierarchicalNode(
                node_id=data["node_id"],
                name=data["name"],
                level=data.get("level", 1),
                parent_id=data.get("parent_id"),
                emission=data.get("emission", 0.0),
                path=[],
            )
            nodes_map[node.node_id] = node

        # 建立父子关系
        root = None
        for node in nodes_map.values():
            if node.parent_id:
                parent = nodes_map.get(node.parent_id)
                if parent:
                    parent.children.append(node)
                    # 更新路径
                    node.path = parent.path + [parent.node_id]
            else:
                root = node
                node.path = ["ROOT"]

        return root or HierarchicalNode(node_id="ROOT", name="根节点", level=0)

    def _calculate_node_emission(self, node: HierarchicalNode) -> float:
        """递归计算节点排放"""
        # 子节点排放
        children_emission = 0.0
        for child in node.children:
            children_emission += self._calculate_node_emission(child)

        # 如果没有子节点或自身有数据，使用自身排放
        if not node.children or node.emission > 0:
            return node.emission

        # 否则使用子节点汇总
        node.emission = children_emission
        return node.emission

    def _get_max_depth(self, node: HierarchicalNode) -> int:
        """获取最大深度"""
        if not node.children:
            return node.level

        max_child_depth = max(self._get_max_depth(c) for c in node.children)
        return max_child_depth

    def _count_nodes(self, node: HierarchicalNode) -> int:
        """统计节点数"""
        count = 1
        for child in node.children:
            count += self._count_nodes(child)
        return count


class RecalcEngine:
    """
    PY-05-006: 一键重算引擎

    使用新因子重算历史数据
    """

    def __init__(self, calculator: CarbonCalculator = None):
        self.calculator = calculator or CarbonCalculator()

    def recalculate(
        self,
        historical_data: List[CarbonCalcRequest],
        target_year: int,
    ) -> List[CarbonCalcResponse]:
        """
        一键重算

        将历史数据用目标年份因子重新计算
        """
        results = []

        for data in historical_data:
            # 更新年份到目标年份
            data.year = target_year

            # 重新计算
            result = self.calculator.calculate_iso14064(data)

            # 标记为重算结果
            result.calculation_time = datetime.utcnow()

            results.append(result)

        return results

    def compare_emissions(
        self,
        original: CarbonCalcResponse,
        recalculated: CarbonCalcResponse,
    ) -> Dict[str, Any]:
        """比较重算前后差异"""
        return {
            "original_total": original.total_emission_tCO2e,
            "new_total": recalculated.total_emission_tCO2e,
            "difference": recalculated.total_emission_tCO2e - original.total_emission_tCO2e,
            "change_percent": (
                (recalculated.total_emission_tCO2e - original.total_emission_tCO2e)
                / original.total_emission_tCO2e
                * 100
            ),
            "scope_1_diff": recalculated.scope_1_emission - original.scope_1_emission,
            "scope_2_diff": recalculated.scope_2_emission - original.scope_2_emission,
        }