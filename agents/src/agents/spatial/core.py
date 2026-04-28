"""AG-03 时空感知 Agent 实现

接收多模态输入(照片/坐标) → 调用 Python(遥感提取) → 调用 Rust(空间算子) → 调用 Java(创建工单)。
"""

import asyncio
import time
from typing import Any, Dict, List

from pydantic import BaseModel, Field


class MultiModalInput(BaseModel):
    """多模态输入"""
    input_type: str
    content: Any
    metadata: Dict[str, Any] = Field(default_factory=dict)


class RemoteSensingResult(BaseModel):
    """遥感处理结果"""
    image_id: str
    detected_features: List[Dict] = Field(default_factory=list)
    confidence: float = 0.0


class SpatialAnalysisResult(BaseModel):
    """空间分析结果"""
    area: float = 0.0
    violations: List[Dict] = Field(default_factory=list)
    coordinates: List[List[float]] = Field(default_factory=list)


class WorkOrder(BaseModel):
    """工单"""
    order_id: str
    order_type: str
    description: str
    priority: str = "medium"


class SpatialAgent:
    """时空感知 Agent
    
    功能:
    - 多模态输入解析
    - 遥感影像处理
    - 空间计算
    - 工单创建
    """
    
    def __init__(self, config: Dict[str, Any]):
        self.config = config
        self.id = config.get("id", "")
        self.name = config.get("name", "SpatialAgent")
        self.tools = config.get("tools", [])
        self._tools_called: List[str] = []
    
    async def execute(
        self,
        input_data: Dict[str, Any],
        timeout: float = 60.0,
    ) -> Dict[str, Any]:
        """执行时空感知分析"""
        start_time = time.monotonic()
        
        try:
            # 1. 解析多模态输入
            inputs = await self.parse_input(input_data)
            
            # 2. 遥感处理
            sensing_results = []
            for inp in inputs:
                if inp.input_type in ["photo", "coordinates"]:
                    result = await self.process_remote_sensing(inp)
                    sensing_results.append(result)
            
            # 3. 空间分析
            spatial_results = []
            for sensing in sensing_results:
                for feature in sensing.detected_features:
                    spatial = await self.analyze_spatial(feature)
                    spatial_results.append(spatial)
            
            # 4. 工单创建
            work_orders = []
            for spatial in spatial_results:
                if spatial.violations:
                    order = await self.create_work_order(spatial)
                    work_orders.append(order)
            
            duration_ms = (time.monotonic() - start_time) * 1000
            
            return {
                "success": True,
                "sensing_results": [s.dict() for s in sensing_results],
                "spatial_results": [s.dict() for s in spatial_results],
                "work_orders": [w.dict() for w in work_orders],
                "tools_used": self._tools_called,
                "duration_ms": duration_ms,
            }
            
        except Exception as e:
            duration_ms = (time.monotonic() - start_time) * 1000
            return {"success": False, "error": str(e), "duration_ms": duration_ms}
    
    async def parse_input(self, data: Dict) -> List[MultiModalInput]:
        """解析多模态输入"""
        inputs = []
        if "photo" in data:
            inputs.append(MultiModalInput(input_type="photo", content=data["photo"]))
        if "coordinates" in data:
            inputs.append(MultiModalInput(input_type="coordinates", content=data["coordinates"]))
        return inputs
    
    async def process_remote_sensing(self, inp: MultiModalInput) -> RemoteSensingResult:
        """遥感处理"""
        self._tools_called.append("python_remote_sensing")
        return RemoteSensingResult(
            image_id="img_001",
            detected_features=[{"type": "building", "geometry": {}}],
        )
    
    async def analyze_spatial(self, feature: Dict) -> SpatialAnalysisResult:
        """空间分析"""
        self._tools_called.append("rust_calculate_area")
        self._tools_called.append("rust_boundary_check")
        return SpatialAnalysisResult(
            area=100.0,
            violations=[],
            coordinates=[[0, 0], [1, 1]],
        )
    
    async def create_work_order(self, spatial: SpatialAnalysisResult) -> WorkOrder:
        """创建工单"""
        self._tools_called.append("java_create_work_order")
        return WorkOrder(
            order_id="order_001",
            order_type="violation",
            description=f"面积 {spatial.area} 平方米",
            priority="high" if spatial.area > 1000 else "medium",
        )