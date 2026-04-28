"""PY-06~08 遥感影像处理 API 路由"""

from typing import Any, Dict, List, Optional

from fastapi import APIRouter, HTTPException, status
from loguru import logger

from cgbase_ai.remote_sensing.models import (
    ChangeDetectionRequest,
    ChangeDetectionResult,
    ChangeType,
    ImageFormat,
    InSARResult,
    InversionRequest,
    NDVIResult,
    PreprocessConfig,
    PreprocessRequest,
    PreprocessResult,
    ResampleMethod,
    SoilErosionResult,
    WaterQualityResult,
)
from cgbase_ai.remote_sensing.preprocessing.pipeline import ImageProcessor, PreprocessPipeline
from cgbase_ai.remote_sensing.change_detection.detector import (
    BuildingChangeDetector,
    ChangeDetector,
    FarmlandChangeDetector,
    WaterChangeDetector,
)
from cgbase_ai.remote_sensing.inversion.models import (
    InSARProcessor,
    NDVIProcessor,
    WaterQualityProcessor,
    SoilErosionProcessor,
)

router = APIRouter()

# 全局实例
_processor: Optional[ImageProcessor] = None
_pipeline: Optional[PreprocessPipeline] = None
_change_detector: Optional[ChangeDetector] = None


def get_processor() -> ImageProcessor:
    """获取影像处理器"""
    global _processor
    if _processor is None:
        _processor = ImageProcessor()
    return _processor


def get_pipeline() -> PreprocessPipeline:
    """获取预处理流水线"""
    global _pipeline
    if _pipeline is None:
        _pipeline = PreprocessPipeline()
    return _pipeline


def get_change_detector() -> ChangeDetector:
    """获取变化检测器"""
    global _change_detector
    if _change_detector is None:
        _change_detector = ChangeDetector()
    return _change_detector


# ==================== PY-06 遥感影像预处理 ====================


@router.post("/preprocess", response_model=PreprocessResult)
async def preprocess_images(request: PreprocessRequest):
    """
    PY-06-008: 预处理流水线

    支持:
    - 镶嵌
    - 正射校正
    - 大气校正
    - 波段合成
    - 重采样
    """
    pipeline = get_pipeline()
    return await pipeline.execute(request)


@router.post("/preprocess/mosaic")
async def mosaic_images(
    image_paths: List[str],
    output_path: str,
    method: str = "first",
):
    """
    PY-06-003: 多影像镶嵌
    """
    processor = get_processor()
    result = processor.mosaic_images(image_paths, output_path, method)
    return {"output_path": result}


@router.post("/preprocess/ortho-correct")
async def ortho_correct(
    image_path: str,
    output_path: str,
    rpc_file: str = None,
    dem_file: str = None,
):
    """
    PY-06-004: 正射校正
    """
    processor = get_processor()
    result = processor.ortho_correct(image_path, output_path, rpc_file, dem_file)
    return {"output_path": result}


@router.post("/preprocess/atmospheric-correct")
async def atmospheric_correct(
    image_path: str,
    output_path: str,
    method: str = "flaash",
    aod_estimate: bool = True,
):
    """
    PY-06-005: 大气校正
    """
    processor = get_processor()
    result = processor.atmospheric_correct(image_path, output_path, method, aod_estimate)
    return {"output_path": result}


@router.post("/preprocess/band-combine")
async def combine_bands(
    image_path: str,
    output_path: str,
    band_selection: List[int],
):
    """
    PY-06-006: 波段合成
    """
    processor = get_processor()
    result = processor.combine_bands(image_path, output_path, band_selection)
    return {"output_path": result}


@router.post("/preprocess/resample")
async def resample_image(
    image_path: str,
    output_path: str,
    target_resolution: tuple[float, float],
    method: ResampleMethod = ResampleMethod.BILINEAR,
    target_crs: str = None,
):
    """
    PY-06-007: 重采样
    """
    processor = get_processor()
    result = processor.resample(image_path, output_path, target_resolution, method, target_crs)
    return {"output_path": result}


@router.get("/preprocess/meta")
async def get_image_meta(image_path: str):
    """
    查询影像元数据
    """
    processor = get_processor()
    return processor.get_image_meta(image_path)


# ==================== PY-07 遥感变化检测 ====================


@router.post("/change-detect", response_model=ChangeDetectionResult)
async def detect_changes(request: ChangeDetectionRequest):
    """
    PY-07: 遥感变化检测

    支持:
    - Swin Transformer
    - SAM
    - 建筑物变化
    - 耕地变化
    - 水体变化
    """
    detector = get_change_detector()
    return await detector.detect(request)


@router.post("/change-detect/building")
async def detect_building_changes(
    before_path: str,
    after_path: str,
    threshold: float = 0.5,
):
    """
    PY-07-003: 建筑物变化检测

    检测新增/拆除/修改
    """
    detector = BuildingChangeDetector()
    return await detector.detect_building_changes(before_path, after_path, threshold)


@router.post("/change-detect/farmland")
async def detect_farmland_changes(
    before_path: str,
    after_path: str,
):
    """
    PY-07-004: 耕地变化检测
    """
    detector = FarmlandChangeDetector()
    return await detector.detect_farmland_changes(before_path, after_path)


@router.post("/change-detect/water")
async def detect_water_changes(
    before_path: str,
    after_path: str,
):
    """
    PY-07-005: 水体变化检测
    """
    detector = WaterChangeDetector()
    return await detector.detect_water_changes(before_path, after_path)


@router.post("/change-detect/visualize")
async def visualize_changes(
    result: ChangeDetectionResult,
    output_format: str = "png",
):
    """
    PY-07-007: 变化检测结果可视化
    """
    # TODO: 实现可视化
    return {
        "status": "pending",
        "output_format": output_format,
        "total_features": result.total_features,
    }


# ==================== PY-08 地灾/生态反演 ====================


@router.post("/inversion/insar", response_model=InSARResult)
async def process_insar(request: InversionRequest):
    """
    PY-08-001: InSAR 地表沉降反演

    时序沉降监测与速率计算
    """
    processor = InSARProcessor()
    return await processor.process_subsidence(request)


@router.post("/inversion/ndvi", response_model=NDVIResult)
async def process_ndvi(request: InversionRequest):
    """
    PY-08-002: NDVI 植被覆盖度分析

    异常区域检测与时序变化
    """
    processor = NDVIProcessor()
    return await processor.process_ndvi(request)


@router.post("/inversion/water-quality", response_model=WaterQualityResult)
async def process_water_quality(request: InversionRequest):
    """
    PY-08-003: 水体水质参数反演

    反演 Chl-a, TSS, COD 等
    """
    processor = WaterQualityProcessor()
    return await processor.process_water_quality(request)


@router.post("/inversion/soil-erosion", response_model=SoilErosionResult)
async def process_soil_erosion(request: InversionRequest):
    """
    PY-08-004: 土壤侵蚀模数计算

    RUSLE 模型
    """
    processor = SoilErosionProcessor()
    return await processor.process_soil_erosion(request)


@router.post("/inversion/batch")
async def batch_inversion(
    requests: List[InversionRequest],
    inversion_type: str,
):
    """
    批量反演处理
    """
    results = []

    for req in requests:
        if inversion_type == "insar":
            processor = InSARProcessor()
            results.append(await processor.process_subsidence(req))
        elif inversion_type == "ndvi":
            processor = NDVIProcessor()
            results.append(await processor.process_ndvi(req))
        elif inversion_type == "water_quality":
            processor = WaterQualityProcessor()
            results.append(await processor.process_water_quality(req))
        elif inversion_type == "soil_erosion":
            processor = SoilErosionProcessor()
            results.append(await processor.process_soil_erosion(req))

    return {"total_processed": len(results), "results": results}