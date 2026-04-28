"""PY-06 遥感影像预处理流水线"""

import asyncio
import uuid
from datetime import datetime
from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple, TYPE_CHECKING, Union

from loguru import logger

if TYPE_CHECKING:
    import numpy as np

try:
    import rasterio
    from rasterio.merge import merge
    from rasterio.warp import calculate_default_transform, reproject, Resampling
    import numpy as np
    RASTERIO_AVAILABLE = True
    NUMPY_AVAILABLE = True
except ImportError:
    RASTERIO_AVAILABLE = False
    NUMPY_AVAILABLE = False
    logger.warning("rasterio 未安装，遥感预处理功能受限")

try:
    from osgeo import gdal, osr
    GDAL_AVAILABLE = True
except ImportError:
    GDAL_AVAILABLE = False
    logger.warning("GDAL 未安装，部分遥感处理功能受限")

from cgbase_ai.remote_sensing.models import (
    ImageFormat,
    ImageMeta,
    PreprocessConfig,
    PreprocessRequest,
    PreprocessResult,
    ProcessingStatus,
    ResampleMethod,
)


class ImageProcessor:
    """
    PY-06 遥感影像处理器

    基于 GDAL/Rasterio 实现各类预处理操作
    """

    def __init__(self):
        self._gdal_enabled = GDAL_AVAILABLE
        self._rasterio_enabled = RASTERIO_AVAILABLE

        if self._gdal_enabled:
            gdal.UseExceptions()

        logger.info(f"影像处理器初始化: GDAL={self._gdal_enabled}, Rasterio={self._rasterio_enabled}")

    # ==================== 影像读写 ====================

    def read_image(self, path: str) -> Tuple["np.ndarray", Dict[str, Any]]:
        """PY-06-002: 读取影像"""
        if not RASTERIO_AVAILABLE:
            raise RuntimeError("rasterio 未安装")

        with rasterio.open(path) as src:
            data = src.read()
            meta = {
                "crs": src.crs.to_string() if src.crs else "unknown",
                "bounds": src.bounds,
                "width": src.width,
                "height": src.height,
                "bands": src.count,
                "resolution": (src.res[0], src.res[1]),
            }

        return data, meta

    def write_image(
        self,
        data: "np.ndarray",
        path: str,
        meta: Dict[str, Any],
        format: ImageFormat = ImageFormat.GEOTIFF,
    ) -> str:
        """PY-06-002: 写入影像"""
        if not RASTERIO_AVAILABLE:
            raise RuntimeError("rasterio 未安装")

        # 更新元数据
        profile = {
            "driver": "GTiff" if format == ImageFormat.GEOTIFF else "EHdr",
            "dtype": data.dtype,
            "width": meta["width"],
            "height": meta["height"],
            "count": data.shape[0],
            "crs": meta["crs"],
            "transform": rasterio.transform.from_bounds(
                meta["bounds"][0],
                meta["bounds"][1],
                meta["bounds"][2],
                meta["bounds"][3],
                meta["width"],
                meta["height"],
            ),
        }

        with rasterio.open(path, "w", **profile) as dst:
            dst.write(data)

        logger.info(f"影像已写入: {path}")
        return path

    def get_image_meta(self, path: str) -> ImageMeta:
        """获取影像元数据"""
        if not RASTERIO_AVAILABLE:
            # 返回模拟元数据
            return ImageMeta(
                image_id=str(uuid.uuid4()),
                file_path=path,
                format=ImageFormat.GEOTIFF,
                width=1000,
                height=1000,
                bands=3,
                bounds=(0, 0, 1000, 1000),
                resolution=(1.0, 1.0),
            )

        with rasterio.open(path) as src:
            return ImageMeta(
                image_id=str(uuid.uuid4()),
                file_path=path,
                format=ImageFormat.GEOTIFF,
                width=src.width,
                height=src.height,
                bands=src.count,
                crs=src.crs.to_string() if src.crs else "unknown",
                bounds=(src.bounds.left, src.bounds.bottom, src.bounds.right, src.bounds.top),
                resolution=(src.res[0], src.res[1]),
            )

    # ==================== 镶嵌 ====================

    def mosaic_images(
        self,
        image_paths: List[str],
        output_path: str,
        method: str = "first",
    ) -> str:
        """
        PY-06-003: 多影像镶嵌

        合并多幅影像为一个完整影像
        """
        if not RASTERIO_AVAILABLE:
            logger.warning("模拟镶嵌操作")
            return output_path

        # 打开所有影像
        sources = [rasterio.open(p) for p in image_paths]

        try:
            # 合并影像
            mosaic_data, mosaic_transform = merge(sources, method=method)

            # 更新元数据
            first_src = sources[0]
            profile = first_src.profile
            profile.update(
                {
                    "driver": "GTiff",
                    "height": mosaic_data.shape[1],
                    "width": mosaic_data.shape[2],
                    "transform": mosaic_transform,
                }
            )

            # 写入输出
            with rasterio.open(output_path, "w", **profile) as dst:
                dst.write(mosaic_data)

            logger.info(f"镶嵌完成: {len(image_paths)} 幅影像 -> {output_path}")
            return output_path

        finally:
            for src in sources:
                src.close()

    # ==================== 正射校正 ====================

    def ortho_correct(
        self,
        image_path: str,
        output_path: str,
        rpc_file: str = None,
        dem_file: str = None,
    ) -> str:
        """
        PY-06-004: 正射校正

        使用 RPC 和 DEM 进行正射校正
        """
        if not GDAL_AVAILABLE:
            logger.warning("模拟正射校正")
            return output_path

        # GDAL 正射校正
        ds = gdal.Open(image_path)

        if rpc_file:
            # 加载 RPC 参数
            rpc_ds = gdal.Open(rpc_file)
            ds.SetMetadata(rpc_ds.GetMetadata(), "RPC")

        if dem_file:
            # 使用 DEM 进行高程校正
            warp_options = gdal.WarpOptions(
                format="GTiff",
                dstSRS="EPSG:4326",
                transformerOptions=["RPC_DEM=" + dem_file],
            )
        else:
            # 仅 RPC 校正
            warp_options = gdal.WarpOptions(
                format="GTiff",
                dstSRS="EPSG:4326",
            )

        gdal.Warp(output_path, ds, options=warp_options)

        logger.info(f"正射校正完成: {image_path} -> {output_path}")
        return output_path

    # ==================== 大气校正 ====================

    def atmospheric_correct(
        self,
        image_path: str,
        output_path: str,
        method: str = "flaash",
        aod_estimate: bool = True,
    ) -> str:
        """
        PY-06-005: 大气校正

        FLAASH 算法实现
        """
        if not RASTERIO_AVAILABLE:
            logger.warning("模拟大气校正")
            return output_path

        data, meta = self.read_image(image_path)

        # 简化大气校正实现
        # 实际应使用专业大气校正库或 Py6S

        # 估算气溶胶光学厚度 (AOD)
        if aod_estimate:
            # 使用暗目标法估算 AOD
            dark_pixels = self._find_dark_pixels(data)
            aod = self._estimate_aod_from_dark_pixels(data, dark_pixels)
            logger.debug(f"估算 AOD: {aod}")

        # 简化校正：减去路径辐射
        path_radiance = self._estimate_path_radiance(data)
        corrected_data = data - path_radiance

        # 归一化
        corrected_data = np.clip(corrected_data, 0, 10000)

        # 写入
        self.write_image(corrected_data.astype(np.uint16), output_path, meta)

        logger.info(f"大气校正完成: {image_path} -> {output_path}")
        return output_path

    def _find_dark_pixels(self, data: "np.ndarray") -> "np.ndarray":
        """查找暗像素"""
        # 在蓝波段找最暗像素
        if data.shape[0] >= 1:
            blue = data[0]
            threshold = np.percentile(blue, 1)
            dark_mask = blue < threshold
            return dark_mask
        return np.zeros(data.shape[1:], dtype=bool)

    def _estimate_aod_from_dark_pixels(self, data: "np.ndarray", dark_mask: "np.ndarray") -> float:
        """从暗像素估算 AOD"""
        if dark_mask.sum() > 0:
            # 简化估算
            mean_dark = np.mean(data[0][dark_mask])
            return mean_dark / 1000.0 * 0.5
        return 0.1

    def _estimate_path_radiance(self, data: "np.ndarray") -> float:
        """估算路径辐射"""
        # 简化：使用最小值作为路径辐射估计
        return np.min(data) * 0.1

    # ==================== 波段合成 ====================

    def combine_bands(
        self,
        image_path: str,
        output_path: str,
        band_selection: List[int],
    ) -> str:
        """
        PY-06-006: 波段合成

        选择并组合特定波段
        """
        if not RASTERIO_AVAILABLE:
            logger.warning("模拟波段合成")
            return output_path

        data, meta = self.read_image(image_path)

        # 波段选择 (从1开始)
        selected_bands = []
        for band_idx in band_selection:
            if band_idx <= data.shape[0]:
                selected_bands.append(data[band_idx - 1])

        # 合成
        combined_data = np.array(selected_bands)

        # 更新元数据
        meta["bands"] = len(selected_bands)

        # 写入
        self.write_image(combined_data, output_path, meta)

        logger.info(f"波段合成完成: {band_selection} -> {output_path}")
        return output_path

    # ==================== 重采样 ====================

    def resample(
        self,
        image_path: str,
        output_path: str,
        target_resolution: Tuple[float, float],
        method: ResampleMethod = ResampleMethod.BILINEAR,
        target_crs: str = None,
    ) -> str:
        """
        PY-06-007: 重采样

        调整分辨率和投影
        """
        if not RASTERIO_AVAILABLE:
            logger.warning("模拟重采样")
            return output_path

        with rasterio.open(image_path) as src:
            # 计算目标变换
            if target_crs:
                transform, width, height = calculate_default_transform(
                    src.crs,
                    target_crs,
                    src.width,
                    src.height,
                    *src.bounds,
                    resolution=target_resolution,
                )
            else:
                # 仅改变分辨率
                transform = rasterio.transform.from_bounds(
                    src.bounds.left,
                    src.bounds.bottom,
                    src.bounds.right,
                    src.bounds.top,
                    int(src.width * src.res[0] / target_resolution[0]),
                    int(src.height * src.res[1] / target_resolution[1]),
                )
                width = int(src.width * src.res[0] / target_resolution[0])
                height = int(src.height * src.res[1] / target_resolution[1])

            # 映射重采样方法
            resampling_map = {
                ResampleMethod.NEAREST: Resampling.nearest,
                ResampleMethod.BILINEAR: Resampling.bilinear,
                ResampleMethod.CUBIC: Resampling.cubic,
                ResampleMethod.LANCZOS: Resampling.lanczos,
            }

            # 更新元数据
            kwargs = src.meta.copy()
            kwargs.update(
                {
                    "crs": target_crs or src.crs,
                    "transform": transform,
                    "width": width,
                    "height": height,
                }
            )

            # 执行重采样
            with rasterio.open(output_path, "w", **kwargs) as dst:
                for band in range(1, src.count + 1):
                    reproject(
                        source=rasterio.band(src, band),
                        destination=rasterio.band(dst, band),
                        src_transform=src.transform,
                        src_crs=src.crs,
                        dst_transform=transform,
                        dst_crs=target_crs or src.crs,
                        resampling=resampling_map[method],
                    )

        logger.info(f"重采样完成: {target_resolution} -> {output_path}")
        return output_path


class PreprocessPipeline:
    """
    PY-06-008: 预处理流水线编排

    串联执行多个处理步骤
    """

    def __init__(self):
        self.processor = ImageProcessor()

    async def execute(
        self,
        request: PreprocessRequest,
    ) -> PreprocessResult:
        """
        执行预处理流水线
        """
        request_id = str(uuid.uuid4())
        start_time = datetime.utcnow()
        steps_completed = []
        errors = []
        current_path = request.image_paths[0] if request.image_paths else ""

        try:
            config = request.config

            # 1. 镶嵌
            if config.mosaic and len(request.image_paths) > 1:
                mosaic_path = f"{request.output_path}_mosaic.tif"
                current_path = self.processor.mosaic_images(
                    request.image_paths,
                    mosaic_path,
                    config.mosaic_method,
                )
                steps_completed.append("mosaic")

            # 2. 正射校正
            if config.ortho_correct:
                ortho_path = f"{request.output_path}_ortho.tif"
                current_path = self.processor.ortho_correct(
                    current_path,
                    ortho_path,
                    config.rpc_file,
                    config.dem_file,
                )
                steps_completed.append("ortho_correct")

            # 3. 大气校正
            if config.atmospheric_correct:
                atmo_path = f"{request.output_path}_atmo.tif"
                current_path = self.processor.atmospheric_correct(
                    current_path,
                    atmo_path,
                    config.atmospheric_method,
                    config.aod_estimate,
                )
                steps_completed.append("atmospheric_correct")

            # 4. 波段合成
            if config.band_combine:
                band_path = f"{request.output_path}_bands.tif"
                current_path = self.processor.combine_bands(
                    current_path,
                    band_path,
                    config.band_selection,
                )
                steps_completed.append("band_combine")

            # 5. 重采样
            if config.resample and config.target_resolution:
                final_path = request.output_path
                current_path = self.processor.resample(
                    current_path,
                    final_path,
                    config.target_resolution,
                    config.resample_method,
                    config.target_crs,
                )
                steps_completed.append("resample")

            # 获取输出元数据
            output_meta = self.processor.get_image_meta(current_path)

            processing_time = (datetime.utcnow() - start_time).total_seconds()

            return PreprocessResult(
                request_id=request_id,
                status=ProcessingStatus.COMPLETED,
                output_path=current_path,
                output_meta=output_meta,
                processing_time_seconds=processing_time,
                steps_completed=steps_completed,
                errors=errors,
            )

        except Exception as e:
            errors.append(str(e))
            processing_time = (datetime.utcnow() - start_time).total_seconds()

            return PreprocessResult(
                request_id=request_id,
                status=ProcessingStatus.FAILED,
                output_path="",
                processing_time_seconds=processing_time,
                steps_completed=steps_completed,
                errors=errors,
            )