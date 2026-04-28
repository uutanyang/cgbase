"""AG-04 应用构建 Agent

解析需求 → 生成 Schema → 创建表/流程 → 渲染设计器。
"""

from agents.builder.core import BuilderAgent

__all__ = ["BuilderAgent"]