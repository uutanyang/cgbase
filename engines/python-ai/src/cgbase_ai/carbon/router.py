"""PY-04~05 国标碳核算与排放因子库 API 路由"""

import uuid
from typing import Any, Dict, List, Optional

from fastapi import APIRouter, HTTPException, status
from loguru import logger

from cgbase_ai.carbon.models import (
    CarbonCalcRequest,
    CarbonCalcResponse,
    CarbonFactor,
    CarbonFactorLibrary,
    EmissionScope,
    EmissionSource,
    EnergyType,
    IndustryCode,
    ProductFootprintRequest,
    ProductFootprintResult,
    RecalcRequest,
    RecalcResult,
    StandardType,
)
from cgbase_ai.carbon.factors import FactorManager
from cgbase_ai.carbon.calculator import CarbonCalculator, RecalcEngine

router = APIRouter()

# 全局实例
_factor_manager: Optional[FactorManager] = None
_calculator: Optional[CarbonCalculator] = None
_recalc_engine: Optional[RecalcEngine] = None


def get_factor_manager() -> FactorManager:
    """获取因子管理器"""
    global _factor_manager
    if _factor_manager is None:
        _factor_manager = FactorManager()
        _factor_manager.load_factors()
    return _factor_manager


def get_calculator() -> CarbonCalculator:
    """获取计算器"""
    global _calculator
    if _calculator is None:
        _calculator = CarbonCalculator(get_factor_manager())
    return _calculator


def get_recalc_engine() -> RecalcEngine:
    """获取重算引擎"""
    global _recalc_engine
    if _recalc_engine is None:
        _recalc_engine = RecalcEngine(get_calculator())
    return _recalc_engine


# ==================== 碳核算计算 ====================


@router.post("/calculate", response_model=CarbonCalcResponse)
async def calculate_emission(request: CarbonCalcRequest):
    """
    PY-04-003: ISO 14064 碳排放计算

    计算范围1、范围2、范围3排放
    """
    calculator = get_calculator()
    return calculator.calculate_iso14064(request)


@router.post("/calculate/standard-coal")
async def calculate_standard_coal(consumptions: List[Dict[str, Any]]):
    """
    PY-04-002: GB/T 2589 折标煤计算

    将各类能源折算为标准煤
    """
    from cgbase_ai.carbon.models import EnergyConsumption

    # 转换请求
    energy_consumptions = [
        EnergyConsumption(
            energy_type=EnergyType(c["energy_type"]),
            consumption=c["consumption"],
            unit=c["unit"],
            scope=EmissionScope.SCOPE_1,
            source=EmissionSource.FIXED,
        )
        for c in consumptions
    ]

    calculator = get_calculator()
    total_tce, details = calculator.calculate_standard_coal(energy_consumptions)

    return {
        "total_tce": total_tce,
        "details": details,
    }


@router.post("/calculate/product-footprint", response_model=ProductFootprintResult)
async def calculate_product_footprint(request: ProductFootprintRequest):
    """
    PY-04-004: PAS 2050 产品碳足迹计算

    全生命周期碳足迹
    """
    calculator = get_calculator()
    return calculator.calculate_product_footprint(request)


@router.post("/calculate/industry")
async def calculate_industry(
    industry: IndustryCode,
    consumptions: List[Dict[str, Any]],
    year: int = 2024,
):
    """
    PY-04-005: 行业补充方法学计算

    使用行业特定因子
    """
    from cgbase_ai.carbon.models import EnergyConsumption

    energy_consumptions = [
        EnergyConsumption(
            energy_type=EnergyType(c["energy_type"]),
            consumption=c["consumption"],
            unit=c["unit"],
            scope=EmissionScope(c.get("scope", "scope_1")),
            source=EmissionSource(c.get("source", "fixed")),
            year=year,
        )
        for c in consumptions
    ]

    calculator = get_calculator()
    return calculator.calculate_industry_emission(industry, energy_consumptions, year)


@router.post("/calculate/power-industry")
async def calculate_power_industry(
    generation_mwh: float,
    fuel_consumption: Dict[str, float],
    year: int = 2024,
):
    """
    PY-04-005: 电力行业特定计算

    发电碳排放强度
    """
    calculator = get_calculator()

    # 转换燃料类型
    fuel_dict = {EnergyType(k): v for k, v in fuel_consumption.items()}

    return calculator.calculate_power_industry(generation_mwh, fuel_dict, year)


@router.post("/calculate/hierarchical")
async def calculate_hierarchical(nodes: List[Dict[str, Any]]):
    """
    PY-04-006: 多层级递归穿透计算

    层级树结构与穿透路径
    """
    calculator = get_calculator()
    return calculator.calculate_hierarchical(nodes)


# ==================== 排放因子库 ====================


@router.get("/factors", response_model=List[CarbonFactor])
async def list_factors(
    level: str = None,
    region: str = None,
    year: int = None,
    energy_type: str = None,
):
    """
    PY-05-002~004: 查询排放因子列表

    支持国家/区域/行业层级查询
    """
    manager = get_factor_manager()

    energy_enum = EnergyType(energy_type) if energy_type else None

    return manager.list_factors(level, region, year, energy_enum)


@router.get("/factors/{factor_id}", response_model=CarbonFactor)
async def get_factor(factor_id: str):
    """
    查询因子详情
    """
    manager = get_factor_manager()
    factor = manager._find_factor(factor_id)

    if not factor:
        raise HTTPException(status_code=404, detail=f"因子不存在: {factor_id}")

    return factor


@router.post("/factors", response_model=CarbonFactor, status_code=status.HTTP_201_CREATED)
async def add_factor(factor: CarbonFactor):
    """
    PY-05-002~004: 添加排放因子

    支持国家/区域/行业级因子
    """
    manager = get_factor_manager()
    manager.add_factor(factor)
    return factor


@router.put("/factors/{factor_id}")
async def update_factor(factor_id: str, new_value: float):
    """
    更新因子值
    """
    manager = get_factor_manager()
    try:
        factor = manager.update_factor(factor_id, new_value)
        return factor
    except ValueError as e:
        raise HTTPException(status_code=404, detail=str(e))


@router.get("/factors/{factor_id}/history")
async def get_factor_history(factor_id: str):
    """
    PY-05-002: 查询因子历史版本
    """
    manager = get_factor_manager()

    # 提取基础 ID
    base_id = factor_id.split("_")[:-1]
    base_key = "_".join(base_id)

    return manager.get_factor_history(base_key)


@router.post("/factors/match")
async def match_factor(
    energy_type: EnergyType,
    scope: EmissionScope,
    source: EmissionSource,
    region: str = "CN",
    year: int = 2024,
    industry: IndustryCode = None,
):
    """
    PY-05-005: 自动匹配最优因子

    优先级: 行业 > 区域 > 国家 > 历史回退
    """
    manager = get_factor_manager()
    factor = manager.match_factor(
        energy_type=energy_type,
        scope=scope,
        source=source,
        region=region,
        year=year,
        industry=industry,
    )

    if not factor:
        raise HTTPException(status_code=404, detail="未找到匹配因子")

    return factor


@router.post("/factors/library")
async def create_factor_library(library: CarbonFactorLibrary):
    """
    创建因子库
    """
    manager = get_factor_manager()

    for factor in library.factors:
        manager.add_factor(factor)

    return {"status": "created", "library_name": library.name, "factor_count": len(library.factors)}


# ==================== 一键重算 ====================


@router.post("/recalculate", response_model=RecalcResult)
async def recalculate_emissions(request: RecalcRequest):
    """
    PY-05-006: 一键重算历史数据

    使用新因子重算历史排放
    """
    # TODO: 从数据库获取历史数据
    # 这里返回模拟结果

    return RecalcResult(
        organization_id=request.organization_id,
        recalculated_years=list(range(request.start_year, request.end_year + 1)),
        original_emissions={2022: 1000, 2023: 1050},
        new_emissions={2022: 980, 2023: 1030},
        differences={2022: -20, 2023: -20},
    )


@router.get("/factors/compare")
async def compare_factors(year1: int, year2: int, energy_type: EnergyType = None):
    """
    比较不同年份因子差异
    """
    manager = get_factor_manager()

    factors1 = manager.list_factors(year=year1, energy_type=energy_type)
    factors2 = manager.list_factors(year=year2, energy_type=energy_type)

    comparison = []
    for f1 in factors1:
        for f2 in factors2:
            if f1.energy_type == f2.energy_type and f1.scope == f2.scope:
                comparison.append({
                    "factor_id": f1.factor_id,
                    "energy_type": f1.energy_type.value,
                    "year1_value": f1.value,
                    "year2_value": f2.value,
                    "change_percent": (f2.value - f1.value) / f1.value * 100,
                })

    return comparison