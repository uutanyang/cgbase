"""PY-06~08 遥感影像处理数据模型"""

from datetime import datetime
from enum import Enum
from typing import Any, Dict, List, Optional, Tuple

from pydantic import BaseModel, Field


class ImageFormat(str, Enum):
    """影像格式"""

    GEOTIFF = "geotiff"
    IMG = "img"
    JP2 = "jp2"
    PNG = "png"
    JPEG = "jpeg"
    HDF = "hdf"
    NETCDF = "netcdf"


class ResampleMethod(str, Enum):
    """重采样方法"""

    NEAREST = "nearest"
    BILINEAR = "bilinear"
    CUBIC = "cubic"
    LANCZOS = "lanczos"


class ProcessingStatus(str, Enum):
    """处理状态"""

    PENDING = "pending"
    PROCESSING = "processing"
    COMPLETED = "completed"
    FAILED = "failed"


class ChangeType(str, Enum):
    """变化类型"""

    BUILDING_NEW = "building_new"
    BUILDING_REMOVED = "building_removed"
    FARMLAND_CHANGE = "farmland_change"
    WATER_CHANGE = "water_change"
    VEGETATION_CHANGE = "vegetation_change"
    OTHER = "other"


# ==================== PY-06 遥感影像预处理 ====================


class ImageMeta(BaseModel):
    """影像元数据"""

    image_id: str
    file_path: str
    format: ImageFormat
    width: int
    height: int
    bands: int
    crs: str = Field(default="EPSG:4326", description="坐标参考系统")
    bounds: Tuple[float, float, float, float] = Field(..., description="边界 [minx, miny, maxx, maxy]")
    resolution: Tuple[float, float] = Field(..., description="分辨率 (x, y)")
    acquisition_date: Optional[datetime] = None
    satellite: Optional[str] = None
    sensor: Optional[str] = None
    cloud_cover: Optional[float] = None


class PreprocessConfig(BaseModel):
    """预处理配置"""

    mosaic: bool = Field(default=False, description="是否镶嵌")
    ortho_correct: bool = Field(default=False, description="是否正射校正")
    atmospheric_correct: bool = Field(default=False, description="是否大气校正")
    band_combine: bool = Field(default=False, description="是否波段合成")
    resample: bool = Field(default=False, description="是否重采样")

    # 镶嵌参数
    mosaic_method: str = Field(default="first", description="镶嵌方法")
    mosaic_overlap: float = Field(default=0.0, description="重叠区域处理")

    # 正射校正参数
    rpc_file: Optional[str] = Field(default=None, description="RPC 文件路径")
    dem_file: Optional[str] = Field(default=None, description="DEM 文件路径")

    # 大气校正参数
    atmospheric_method: str = Field(default="flaash", description="大气校正方法")
    aod_estimate: bool = Field(default=True, description="气溶胶估算")

    # 波段合成参数
    band_selection: List[int] = Field(default_factory=lambda: [3, 2, 1], description="波段选择 RGB")

    # 重采样参数
    target_resolution: Optional[Tuple[float, float]] = Field(default=None, description="目标分辨率")
    resample_method: ResampleMethod = Field(default=ResampleMethod.BILINEAR)
    target_crs: Optional[str] = Field(default=None, description="目标坐标系")


class PreprocessRequest(BaseModel):
    """预处理请求"""

    image_paths: List[str] = Field(..., description="影像路径列表")
    config: PreprocessConfig
    output_path: str = Field(..., description="输出路径")
    output_format: ImageFormat = Field(default=ImageFormat.GEOTIFF)


class PreprocessResult(BaseModel):
    """预处理结果"""

    request_id: str
    status: ProcessingStatus
    output_path: str
    output_meta: Optional[ImageMeta] = None
    processing_time_seconds: float
    steps_completed: List[str] = Field(default_factory=list)
    errors: List[str] = Field(default_factory=list)


class PipelineStep(BaseModel):
    """流水线步骤"""

    step_id: str
    name: str
    description: str
    order: int
    config: Dict[str, Any] = Field(default_factory=dict)
    enabled: bool = True


class Pipeline(BaseModel):
    """处理流水线"""

    pipeline_id: str
    name: str
    description: str
    steps: List[PipelineStep]
    created_at: datetime = Field(default_factory=datetime.utcnow)


# ==================== PY-07 遥感变化检测 ====================


class ChangeDetectionRequest(BaseModel):
    """变化检测请求"""

    image_before_path: str = Field(..., description="前时相影像")
    image_after_path: str = Field(..., description="后时相影像")
    detection_type: ChangeType = Field(..., description="检测类型")
    model_name: str = Field(default="swin_transformer", description="模型名称")
    threshold: float = Field(default=0.5, description="检测阈值")
    output_format: str = Field(default="geojson", description="输出格式")


class ChangeFeature(BaseModel):
    """变化图斑"""

    feature_id: str
    change_type: ChangeType
    geometry: Dict[str, Any] = Field(..., description="GeoJSON geometry")
    area_sqm: float = Field(..., description="面积 (平方米)")
    centroid: Tuple[float, float] = Field(..., description="中心点坐标")
    confidence: float = Field(..., ge=0, le=1, description="置信度")
    before_value: Optional[float] = None
    after_value: Optional[float] = None
    change_magnitude: Optional[float] = None


class ChangeDetectionResult(BaseModel):
    """变化检测结果"""

    request_id: str
    status: ProcessingStatus
    features: List[ChangeFeature] = Field(default_factory=list)
    total_features: int
    total_area_sqm: float
    change_statistics: Dict[ChangeType, int] = Field(default_factory=dict)
    output_geojson_path: Optional[str] = None
    processing_time_seconds: float
    model_used: str


class BuildingChange(BaseModel):
    """建筑物变化"""

    feature_id: str
    change_type: str  # new, removed, modified
    geometry: Dict[str, Any]
    area_sqm: float
    height_estimate: Optional[float] = None
    floors_estimate: Optional[int] = None


# ==================== PY-08 地灾/生态反演 ====================


class InversionRequest(BaseModel):
    """反演请求"""

    image_paths: List[str]
    inversion_type: str  # insar, ndvi, water_quality, soil_erosion
    time_range: Optional[Tuple[datetime, datetime]] = None
    region_bounds: Optional[Tuple[float, float, float, float]] = None


class InSARResult(BaseModel):
    """InSAR 地表沉降结果"""

    request_id: str
    subsidence_points: List[Dict[str, Any]] = Field(default_factory=list)
    max_subsidence_mm: float
    avg_subsidence_mm: float
    subsidence_rate_mm_per_year: float
    affected_area_sqm: float
    time_series: Dict[str, List[float]] = Field(default_factory=dict)
    output_tiff_path: Optional[str] = None


class NDVIResult(BaseModel):
    """NDVI 植被覆盖度结果"""

    request_id: str
    ndvi_values: List[float] = Field(default_factory=list)
    vegetation_coverage_percent: float
    mean_ndvi: float
    anomaly_areas: List[Dict[str, Any]] = Field(default_factory=list)
    time_series: Dict[str, float] = Field(default_factory=dict)
    output_tiff_path: Optional[str] = None


class WaterQualityResult(BaseModel):
    """水质参数反演结果"""

    request_id: str
    parameters: Dict[str, float] = Field(default_factory=dict)  # Chl-a, TSS, COD 等
    spatial_distribution: Dict[str, Any] = Field(default_factory=dict)
    anomaly_detected: bool
    anomaly_areas: List[Dict[str, Any]] = Field(default_factory=list)
    output_tiff_path: Optional[str] = None


class SoilErosionResult(BaseModel):
    """土壤侵蚀模数结果"""

    request_id: str
    rusle_factors: Dict[str, float] = Field(default_factory=dict)  # R, K, LS, C, P
    erosion_modulus_t_per_ha_per_year: float
    erosion_risk_level: str  # low, medium, high, severe
    affected_area_sqm: float
    spatial_distribution: Dict[str, Any] = Field(default_factory=dict)
    output_tiff_path: Optional[str] = None