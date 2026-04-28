"""PY-04~05 国标碳核算模型与排放因子库数据模型"""

from datetime import datetime
from enum import Enum
from typing import Any, Dict, List, Optional

from pydantic import BaseModel, Field


class EmissionScope(str, Enum):
    """排放范围 (ISO 14064)"""

    SCOPE_1 = "scope_1"  # 直接排放
    SCOPE_2 = "scope_2"  # 能源间接排放
    SCOPE_3 = "scope_3"  # 其他间接排放


class EmissionSource(str, Enum):
    """排放源类型"""

    FIXED = "fixed"  # 固定燃烧
    MOBILE = "mobile"  # 移动燃烧
    PROCESS = "process"  # 工艺过程
    FUGITIVE = "fugitive"  # 逸散排放
    ELECTRICITY = "electricity"  # 外购电力
    HEAT = "heat"  # 外购热力


class EnergyType(str, Enum):
    """能源类型"""

    COAL = "coal"  # 煤炭
    NATURAL_GAS = "natural_gas"  # 天然气
    LPG = "lpg"  # 液化石油气
    DIESEL = "diesel"  # 柴油
    GASOLINE = "gasoline"  # 汽油
    ELECTRICITY = "electricity"  # 电力
    HEAT = "heat"  # 热力
    STEAM = "steam"  # 蒸汽
    OTHER = "other"  # 其他


class IndustryCode(str, Enum):
    """行业代码"""

    POWER = "power"  # 电力行业
    STEEL = "steel"  # 钢铁行业
    CHEMICAL = "chemical"  # 化工行业
    BUILDING_MATERIAL = "building_material"  # 建材行业
    TEXTILE = "textile"  # 纺织行业
    PAPER = "paper"  # 造纸行业
    TRANSPORT = "transport"  # 交通行业
    OTHER = "other"  # 其他


class StandardType(str, Enum):
    """标准类型"""

    GB_T_2589 = "gb_t_2589"  # GB/T 2589 综合能耗计算通则
    ISO_14064_1 = "iso_14064_1"  # ISO 14064-1 组织层级碳排放
    ISO_14064_2 = "iso_14064_2"  # ISO 14064-2 项目层级碳排放
    PAS_2050 = "pas_2050"  # PAS 2050 产品碳足迹
    GHG_PROTOCOL = "ghg_protocol"  # GHG Protocol


class CarbonFactor(BaseModel):
    """排放因子"""

    factor_id: str = Field(..., description="因子唯一标识")
    name: str = Field(..., description="因子名称")
    energy_type: EnergyType = Field(..., description="能源类型")
    value: float = Field(..., description="因子值 (kgCO2e/单位)")
    unit: str = Field(..., description="单位")
    scope: EmissionScope = Field(..., description="排放范围")
    source: EmissionSource = Field(..., description="排放源类型")

    # 时空维度
    region: str = Field(default="CN", description="区域代码")
    year: int = Field(default=2024, description="年份")
    industry: Optional[IndustryCode] = Field(default=None, description="行业")

    # 元数据
    standard: StandardType = Field(default=StandardType.GHG_PROTOCOL, description="数据来源标准")
    uncertainty: Optional[float] = Field(default=None, description="不确定性范围 (%)")
    description: str = Field(default="", description="描述")
    reference: str = Field(default="", description="参考来源")

    created_at: datetime = Field(default_factory=datetime.utcnow)
    updated_at: datetime = Field(default_factory=datetime.utcnow)

    class Config:
        use_enum_values = True


class CarbonFactorLibrary(BaseModel):
    """排放因子库"""

    name: str
    level: str = Field(..., description="层级: national, regional, industry")
    region: str = Field(default="CN", description="覆盖区域")
    year_range: List[int] = Field(default_factory=lambda: [2020, 2024])
    factors: List[CarbonFactor] = Field(default_factory=list)
    updated_at: datetime = Field(default_factory=datetime.utcnow)


class EnergyConsumption(BaseModel):
    """能源消费数据"""

    energy_type: EnergyType
    consumption: float = Field(..., description="消费量")
    unit: str = Field(..., description="单位")
    scope: EmissionScope
    source: EmissionSource
    region: str = Field(default="CN")
    year: int = Field(default=2024)
    industry: Optional[IndustryCode] = None


class EmissionResult(BaseModel):
    """排放计算结果"""

    scope: EmissionScope
    emission_source: EmissionSource
    energy_type: EnergyType
    consumption: float
    consumption_unit: str
    factor_value: float
    factor_unit: str
    emission: float = Field(..., description="排放量 (kgCO2e)")
    emission_tCO2e: float = Field(..., description="排放量 (tCO2e)")
    factor_id: str
    uncertainty: Optional[float] = None


class CarbonCalcRequest(BaseModel):
    """碳核算计算请求"""

    standard: StandardType = StandardType.ISO_14064_1
    consumptions: List[EnergyConsumption]
    region: str = "CN"
    year: int = 2024
    industry: Optional[IndustryCode] = None
    include_uncertainty: bool = False


class CarbonCalcResponse(BaseModel):
    """碳核算计算响应"""

    request_id: str
    standard: StandardType
    total_emission_tCO2e: float = Field(..., description="总排放量 (tCO2e)")
    scope_1_emission: float = Field(default=0.0, description="范围1排放 (tCO2e)")
    scope_2_emission: float = Field(default=0.0, description="范围2排放 (tCO2e)")
    scope_3_emission: float = Field(default=0.0, description="范围3排放 (tCO2e)")
    details: List[EmissionResult] = Field(default_factory=list)
    calculation_time: datetime = Field(default_factory=datetime.utcnow)
    factor_matched: Dict[str, str] = Field(default_factory=dict, description="匹配的因子ID")


class ProductLifecycleStage(str, Enum):
    """产品生命周期阶段 (PAS 2050)"""

    RAW_MATERIAL = "raw_material"  # 原材料获取
    MANUFACTURING = "manufacturing"  # 生产制造
    DISTRIBUTION = "distribution"  # 分销运输
    USE = "use"  # 使用阶段
    END_OF_LIFE = "end_of_life"  # 废弃处置


class ProductFootprintRequest(BaseModel):
    """产品碳足迹计算请求"""

    product_name: str
    standard: StandardType = StandardType.PAS_2050
    stages: Dict[ProductLifecycleStage, List[EnergyConsumption]]
    region: str = "CN"
    year: int = 2024


class ProductFootprintResult(BaseModel):
    """产品碳足迹结果"""

    product_name: str
    total_footprint_tCO2e: float
    stages: Dict[str, float] = Field(default_factory=dict, description="各阶段排放")
    per_unit_footprint: Optional[float] = None
    unit: str = "件"


class RecalcRequest(BaseModel):
    """一键重算请求"""

    organization_id: str
    start_year: int
    end_year: int
    factor_version: Optional[str] = None


class RecalcResult(BaseModel):
    """重算结果"""

    organization_id: str
    recalculated_years: List[int]
    original_emissions: Dict[int, float]
    new_emissions: Dict[int, float]
    differences: Dict[int, float]
    recalc_time: datetime = Field(default_factory=datetime.utcnow)


class HierarchicalNode(BaseModel):
    """层级节点 (多层级穿透)"""

    node_id: str
    name: str
    level: int = Field(..., description="层级深度")
    parent_id: Optional[str] = None
    emission: float = Field(default=0.0, description="该节点排放")
    children: List["HierarchicalNode"] = Field(default_factory=list)
    path: List[str] = Field(default_factory=list, description="穿透路径")


class HierarchicalResult(BaseModel):
    """多层级穿透结果"""

    root: HierarchicalNode
    total_emission: float
    max_depth: int
    node_count: int