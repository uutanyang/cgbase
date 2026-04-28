"""PY-10 Agentic RAG API 路由"""

from typing import Any, Dict, List, Optional

from fastapi import APIRouter, HTTPException, status
from loguru import logger

from cgbase_ai.rag.models import (
    Document,
    DocumentChunk,
    KnowledgeGraph,
    KnowledgeGraphEdge,
    KnowledgeGraphNode,
    RAGRequest,
    RAGResponse,
    RetrievalRequest,
    RetrievalResult,
)
from cgbase_ai.rag.engine import (
    RAGEngine,
    HybridRetriever,
    VectorRetriever,
    KnowledgeGraphRetriever,
    DocumentProcessor,
)

router = APIRouter()

# 全局实例
_rag_engine: Optional[RAGEngine] = None
_retriever: Optional[HybridRetriever] = None
_doc_processor: Optional[DocumentProcessor] = None


def get_rag_engine() -> RAGEngine:
    """获取 RAG 引擎"""
    global _rag_engine
    if _rag_engine is None:
        _rag_engine = RAGEngine()
    return _rag_engine


def get_retriever() -> HybridRetriever:
    """获取检索器"""
    global _retriever
    if _retriever is None:
        _retriever = HybridRetriever()
    return _retriever


def get_doc_processor() -> DocumentProcessor:
    """获取文档处理器"""
    global _doc_processor
    if _doc_processor is None:
        _doc_processor = DocumentProcessor()
    return _doc_processor


@router.post("/query", response_model=RAGResponse)
async def rag_query(request: RAGRequest):
    """
    PY-10: RAG 查询

    目标: 法规问答准确率 95%+
    """
    engine = get_rag_engine()
    return await engine.query(request)


@router.post("/retrieve")
async def retrieve_documents(request: RetrievalRequest):
    """
    PY-10-005: 混合检索

    向量 + 知识图谱
    """
    retriever = get_retriever()
    return await retriever.search(request)


@router.post("/documents/process")
async def process_document(
    content: str,
    source: str,
):
    """
    PY-10-006: 处理法规文档

    解析、分块、向量化
    """
    processor = get_doc_processor()
    chunks = processor.process_document(content, source)
    return {"chunks": len(chunks), "processed": True}


@router.post("/documents/add")
async def add_chunks(chunks: List[DocumentChunk]):
    """
    PY-10-002: 添加文档块到向量库
    """
    retriever = get_retriever()
    retriever.vector_retriever.add_chunks(chunks)
    return {"added": len(chunks)}


@router.post("/kg/add-nodes")
async def add_kg_nodes(nodes: List[KnowledgeGraphNode]):
    """
    PY-10-003: 添加知识图谱节点
    """
    retriever = get_retriever()
    retriever.kg_retriever.add_nodes(nodes)
    return {"added_nodes": len(nodes)}


@router.post("/kg/add-edges")
async def add_kg_edges(edges: List[KnowledgeGraphEdge]):
    """
    PY-10-003: 添加知识图谱边
    """
    retriever = get_retriever()
    retriever.kg_retriever.add_edges(edges)
    return {"added_edges": len(edges)}


@router.get("/kg/graph")
async def get_knowledge_graph():
    """
    PY-10-003: 获取知识图谱
    """
    retriever = get_retriever()
    return retriever.kg_retriever._graph


@router.post("/accuracy/optimize")
async def optimize_accuracy():
    """
    PY-10-007: 优化检索准确率

    调整权重、重排序策略
    """
    engine = get_rag_engine()
    engine.optimize_for_accuracy()
    return {"status": "optimized", "target_accuracy": "95%+"}


@router.get("/stats")
async def get_rag_stats():
    """
    获取 RAG 统计信息
    """
    retriever = get_retriever()

    return {
        "vector_chunks": len(retriever.vector_retriever._chunks),
        "kg_nodes": len(retriever.kg_retriever._graph.nodes),
        "kg_edges": len(retriever.kg_retriever._graph.edges),
    }