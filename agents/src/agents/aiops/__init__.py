"""AG-05 AIOps 运维 Agent

监听 Trace → 定位异常 → 生成脚本 → 沙箱校验 → 执行自愈。
"""

from agents.aiops.core import AIOpsAgent

__all__ = ["AIOpsAgent"]