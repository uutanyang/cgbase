"""PY-05 排放因子动态管理库"""

import json
from datetime import datetime
from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple

from loguru import logger

from cgbase_ai.carbon.models import (
    CarbonFactor,
    CarbonFactorLibrary,
    EmissionScope,
    EmissionSource,
    EnergyType,
    IndustryCode,
    StandardType,
)


class FactorManager:
    """
    PY-05 排放因子管理器

    维护国家/区域/行业级因子库，支持自动匹配
    """

    def __init__(self):
        # 因子存储
        self._national_factors: Dict[str, CarbonFactor] = {}
        self._regional_factors: Dict[str, Dict[str, CarbonFactor]] = {}  # region -> id -> factor
        self._industry_factors: Dict[str, Dict[str, CarbonFactor]] = {}  # industry -> id -> factor

        # 因子版本管理
        self._factor_versions: Dict[str, List[CarbonFactor]] = {}  # factor_id -> versions

        # 默认因子库路径
        self._data_path = Path("data/factors")

        logger.info("排放因子管理器初始化")

    def load_factors(self, data_path: str = None) -> None:
        """
        加载因子库数据
        """
        if data_path:
            self._data_path = Path(data_path)

        # 加载国家级因子
        self._load_national_factors()

        # 加载区域级因子
        self._load_regional_factors()

        # 加载行业级因子
        self._load_industry_factors()

        logger.info(
            f"因子库加载完成: 国家级 {len(self._national_factors)} 个, "
            f"区域级 {sum(len(v) for v in self._regional_factors.values())} 个, "
            f"行业级 {sum(len(v) for v in self._industry_factors.values())} 个"
        )

    def _load_national_factors(self) -> None:
        """加载国家级因子"""
        # 中国 2024 年默认因子（基于 GB/T 2589 和国家发布数据）
        default_factors = [
            # 煤炭
            CarbonFactor(
                factor_id="CN_COAL_2024",
                name="煤炭燃烧",
                energy_type=EnergyType.COAL,
                value=2.66,  # kgCO2/kg
                unit="kg",
                scope=EmissionScope.SCOPE_1,
                source=EmissionSource.FIXED,
                region="CN",
                year=2024,
                standard=StandardType.GHG_PROTOCOL,
                reference="IPCC 2006",
            ),
            # 天然气
            CarbonFactor(
                factor_id="CN_GAS_2024",
                name="天然气燃烧",
                energy_type=EnergyType.NATURAL_GAS,
                value=2.16,  # kgCO2/m³
                unit="m³",
                scope=EmissionScope.SCOPE_1,
                source=EmissionSource.FIXED,
                region="CN",
                year=2024,
                standard=StandardType.GHG_PROTOCOL,
                reference="IPCC 2006",
            ),
            # 柴油
            CarbonFactor(
                factor_id="CN_DIESEL_2024",
                name="柴油燃烧",
                energy_type=EnergyType.DIESEL,
                value=3.16,  # kgCO2/kg
                unit="kg",
                scope=EmissionScope.SCOPE_1,
                source=EmissionSource.MOBILE,
                region="CN",
                year=2024,
                standard=StandardType.GHG_PROTOCOL,
                reference="IPCC 2006",
            ),
            # 汽油
            CarbonFactor(
                factor_id="CN_GASOLINE_2024",
                name="汽油燃烧",
                energy_type=EnergyType.GASOLINE,
                value=2.98,  # kgCO2/kg
                unit="kg",
                scope=EmissionScope.SCOPE_1,
                source=EmissionSource.MOBILE,
                region="CN",
                year=2024,
                standard=StandardType.GHG_PROTOCOL,
                reference="IPCC 2006",
            ),
            # 电力（华东电网 2024）
            CarbonFactor(
                factor_id="CN_ELEC_EAST_2024",
                name="外购电力（华东电网）",
                energy_type=EnergyType.ELECTRICITY,
                value=0.785,  # kgCO2/kWh
                unit="kWh",
                scope=EmissionScope.SCOPE_2,
                source=EmissionSource.ELECTRICITY,
                region="CN-EAST",
                year=2024,
                standard=StandardType.GHG_PROTOCOL,
                reference="中国电网排放因子",
            ),
            # 电力（全国平均 2024）
            CarbonFactor(
                factor_id="CN_ELEC_AVG_2024",
                name="外购电力（全国平均）",
                energy_type=EnergyType.ELECTRICITY,
                value=0.5839,  # kgCO2/kWh
                unit="kWh",
                scope=EmissionScope.SCOPE_2,
                source=EmissionSource.ELECTRICITY,
                region="CN",
                year=2024,
                standard=StandardType.GHG_PROTOCOL,
                reference="生态环境部 2024",
            ),
            # 热力
            CarbonFactor(
                factor_id="CN_HEAT_2024",
                name="外购热力",
                energy_type=EnergyType.HEAT,
                value=0.11,  # kgCO2/MJ
                unit="MJ",
                scope=EmissionScope.SCOPE_2,
                source=EmissionSource.HEAT,
                region="CN",
                year=2024,
                standard=StandardType.GHG_PROTOCOL,
            ),
            # LPG
            CarbonFactor(
                factor_id="CN_LPG_2024",
                name="液化石油气",
                energy_type=EnergyType.LPG,
                value=3.10,  # kgCO2/kg
                unit="kg",
                scope=EmissionScope.SCOPE_1,
                source=EmissionSource.FIXED,
                region="CN",
                year=2024,
                standard=StandardType.GHG_PROTOCOL,
            ),
        ]

        for factor in default_factors:
            self._national_factors[factor.factor_id] = factor

        # 加载历史版本
        self._load_factor_versions()

    def _load_factor_versions(self) -> None:
        """加载因子历史版本"""
        # 2023 年因子
        historical_factors = [
            CarbonFactor(
                factor_id="CN_ELEC_AVG_2023",
                name="外购电力（全国平均）",
                energy_type=EnergyType.ELECTRICITY,
                value=0.5810,
                unit="kWh",
                scope=EmissionScope.SCOPE_2,
                source=EmissionSource.ELECTRICITY,
                region="CN",
                year=2023,
            ),
            CarbonFactor(
                factor_id="CN_ELEC_AVG_2022",
                name="外购电力（全国平均）",
                energy_type=EnergyType.ELECTRICITY,
                value=0.5817,
                unit="kWh",
                scope=EmissionScope.SCOPE_2,
                source=EmissionSource.ELECTRICITY,
                region="CN",
                year=2022,
            ),
        ]

        for factor in historical_factors:
            base_id = factor.factor_id.split("_")[:-1]
            base_key = "_".join(base_id)
            if base_key not in self._factor_versions:
                self._factor_versions[base_key] = []
            self._factor_versions[base_key].append(factor)

    def _load_regional_factors(self) -> None:
        """加载区域级因子"""
        # 各电网区域因子
        regional_elec_factors = [
            ("CN-NORTH", 0.8840, "华北电网"),
            ("CN-EAST", 0.785, "华东电网"),
            ("CN-SOUTH", 0.527, "南方电网"),
            ("CN-NORTHWEST", 0.895, "西北电网"),
            ("CN-CENTRAL", 0.465, "华中电网"),
            ("CN-NORTHEAST", 0.752, "东北电网"),
        ]

        for region, value, name in regional_elec_factors:
            factor = CarbonFactor(
                factor_id=f"{region}_ELEC_2024",
                name=f"外购电力（{name}）",
                energy_type=EnergyType.ELECTRICITY,
                value=value,
                unit="kWh",
                scope=EmissionScope.SCOPE_2,
                source=EmissionSource.ELECTRICITY,
                region=region,
                year=2024,
            )

            if region not in self._regional_factors:
                self._regional_factors[region] = {}
            self._regional_factors[region][factor.factor_id] = factor

    def _load_industry_factors(self) -> None:
        """加载行业级因子"""
        # 钢铁行业特殊因子
        steel_factors = [
            CarbonFactor(
                factor_id="STEEL_COAL_2024",
                name="钢铁行业煤炭消耗",
                energy_type=EnergyType.COAL,
                value=2.85,  # 行业特定值
                unit="kg",
                scope=EmissionScope.SCOPE_1,
                source=EmissionSource.FIXED,
                region="CN",
                year=2024,
                industry=IndustryCode.STEEL,
            ),
        ]

        for factor in steel_factors:
            industry = factor.industry.value
            if industry not in self._industry_factors:
                self._industry_factors[industry] = {}
            self._industry_factors[industry][factor.factor_id] = factor

    # ==================== 因子匹配 ====================

    def match_factor(
        self,
        energy_type: EnergyType,
        scope: EmissionScope,
        source: EmissionSource,
        region: str = "CN",
        year: int = 2024,
        industry: Optional[IndustryCode] = None,
    ) -> Optional[CarbonFactor]:
        """
        PY-05-005: 自动匹配最优因子

        优先级:
        1. 行业级因子（最精确）
        2. 区域级因子
        3. 国家级因子
        4. 历史年份回退
        """
        # 1. 行业级匹配
        if industry:
            industry_factors = self._industry_factors.get(industry.value, {})
            for factor in industry_factors.values():
                if self._match_criteria(factor, energy_type, scope, source, region, year):
                    logger.debug(f"匹配行业因子: {factor.factor_id}")
                    return factor

        # 2. 区域级匹配
        regional_factors = self._regional_factors.get(region, {})
        for factor in regional_factors.values():
            if self._match_criteria(factor, energy_type, scope, source, region, year):
                logger.debug(f"匹配区域因子: {factor.factor_id}")
                return factor

        # 3. 国家级匹配
        for factor in self._national_factors.values():
            if self._match_criteria(factor, energy_type, scope, source, "CN", year):
                logger.debug(f"匹配国家因子: {factor.factor_id}")
                return factor

        # 4. 历史年份回退
        for prev_year in range(year - 1, year - 10, -1):
            for factor in self._national_factors.values():
                if self._match_criteria(factor, energy_type, scope, source, "CN", prev_year):
                    logger.debug(f"回退历史因子: {factor.factor_id} ({prev_year})")
                    return factor

        logger.warning(f"未找到匹配因子: {energy_type}, {scope}, {region}, {year}")
        return None

    def _match_criteria(
        self,
        factor: CarbonFactor,
        energy_type: EnergyType,
        scope: EmissionScope,
        source: EmissionSource,
        region: str,
        year: int,
    ) -> bool:
        """匹配条件检查"""
        return (
            factor.energy_type.value == energy_type.value
            and factor.scope.value == scope.value
            and factor.source.value == source.value
            and (factor.region == region or factor.region == "CN")
            and factor.year == year
        )

    # ==================== 因子管理 ====================

    def add_factor(self, factor: CarbonFactor) -> None:
        """添加因子"""
        # 根据层级存储
        if factor.industry:
            industry = factor.industry.value
            if industry not in self._industry_factors:
                self._industry_factors[industry] = {}
            self._industry_factors[industry][factor.factor_id] = factor
        elif factor.region != "CN":
            if factor.region not in self._regional_factors:
                self._regional_factors[factor.region] = {}
            self._regional_factors[factor.region][factor.factor_id] = factor
        else:
            self._national_factors[factor.factor_id] = factor

        logger.info(f"添加因子: {factor.factor_id}")

    def update_factor(self, factor_id: str, new_value: float) -> CarbonFactor:
        """更新因子值"""
        # 查找因子
        factor = self._find_factor(factor_id)
        if factor:
            factor.value = new_value
            factor.updated_at = datetime.utcnow()
            logger.info(f"更新因子: {factor_id} -> {new_value}")
            return factor
        raise ValueError(f"因子不存在: {factor_id}")

    def _find_factor(self, factor_id: str) -> Optional[CarbonFactor]:
        """查找因子"""
        if factor_id in self._national_factors:
            return self._national_factors[factor_id]

        for region_factors in self._regional_factors.values():
            if factor_id in region_factors:
                return region_factors[factor_id]

        for industry_factors in self._industry_factors.values():
            if factor_id in industry_factors:
                return industry_factors[factor_id]

        return None

    def list_factors(
        self,
        level: str = None,
        region: str = None,
        year: int = None,
        energy_type: EnergyType = None,
    ) -> List[CarbonFactor]:
        """列出因子"""
        factors = []

        if level == "national" or level is None:
            factors.extend(self._national_factors.values())

        if level == "regional" or level is None:
            for reg_factors in self._regional_factors.values():
                factors.extend(reg_factors.values())

        if level == "industry" or level is None:
            for ind_factors in self._industry_factors.values():
                factors.extend(ind_factors.values())

        # 过滤
        if region:
            factors = [f for f in factors if f.region == region]
        if year:
            factors = [f for f in factors if f.year == year]
        if energy_type:
            factors = [f for f in factors if f.energy_type == energy_type]

        return factors

    def get_factor_history(self, base_id: str) -> List[CarbonFactor]:
        """获取因子历史版本"""
        return self._factor_versions.get(base_id, [])

    # ==================== 一键重算 ====================

    def prepare_recalc_factors(self, year: int, target_year: int) -> Dict[str, CarbonFactor]:
        """
        PY-05-006: 准备重算因子

        将某年数据用目标年份因子重算
        """
        # 获取目标年份因子
        target_factors = {}
        for factor in self.list_factors(year=target_year):
            target_factors[factor.energy_type.value] = factor

        return target_factors