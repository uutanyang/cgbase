//! 链式审计核心实现

use crate::{Error, Result};
use crate::crypto::sm3::Sm3;
use crate::audit::{CHAIN_HASH_SIZE, CHAIN_NODE_ID_SIZE, AuditLogEntry};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// 链节点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainNode {
    /// 节点 ID
    pub id: [u8; CHAIN_NODE_ID_SIZE],
    /// 前一节点哈希
    pub prev_hash: [u8; CHAIN_HASH_SIZE],
    /// 当前节点哈希
    pub hash: [u8; CHAIN_HASH_SIZE],
    /// 时间戳 (Unix timestamp)
    pub timestamp: u64,
    /// 序号
    pub sequence: u64,
    /// 日志条目
    pub entry: AuditLogEntry,
}

impl ChainNode {
    /// 创建链节点
    pub fn new(
        prev_hash: [u8; CHAIN_HASH_SIZE],
        entry: AuditLogEntry,
        sequence: u64,
    ) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        // 生成节点 ID
        let id = Self::generate_node_id(sequence, timestamp);

        // 计算当前哈希: Hash(prev_hash + entry + timestamp)
        let hash = Self::compute_hash(&prev_hash, &entry, timestamp);

        Self {
            id,
            prev_hash,
            hash,
            timestamp,
            sequence,
            entry,
        }
    }

    /// 计算链式哈希
    fn compute_hash(
        prev_hash: &[u8; CHAIN_HASH_SIZE],
        entry: &AuditLogEntry,
        timestamp: u64,
    ) -> [u8; CHAIN_HASH_SIZE] {
        let mut input = Vec::new();
        input.extend_from_slice(prev_hash);
        input.extend_from_slice(&entry.to_bytes());
        input.extend_from_slice(&timestamp.to_be_bytes());

        Sm3::hash(&input)
    }

    /// 生成节点 ID
    fn generate_node_id(sequence: u64, timestamp: u64) -> [u8; CHAIN_NODE_ID_SIZE] {
        let mut input = Vec::new();
        input.extend_from_slice(&sequence.to_be_bytes());
        input.extend_from_slice(&timestamp.to_be_bytes());

        let hash = Sm3::hash(&input);
        let mut id = [0u8; CHAIN_NODE_ID_SIZE];
        id.copy_from_slice(&hash[..CHAIN_NODE_ID_SIZE]);
        id
    }

    /// 验证节点哈希
    pub fn verify_hash(&self) -> bool {
        let computed = Self::compute_hash(&self.prev_hash, &self.entry, self.timestamp);
        computed == self.hash
    }

    /// 获取节点 ID 字符串
    pub fn id_string(&self) -> String {
        hex::encode(self.id)
    }

    /// 获取哈希字符串
    pub fn hash_string(&self) -> String {
        hex::encode(self.hash)
    }
}

/// 链状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChainState {
    /// 当前序列号
    pub current_sequence: u64,
    /// 最后哈希
    pub last_hash: [u8; CHAIN_HASH_SIZE],
    /// 节点总数
    pub total_nodes: u64,
    /// 创建时间
    pub created_at: u64,
    /// 最后更新时间
    pub last_updated_at: u64,
    /// 链状态
    pub status: ChainStatus,
}

impl Default for ChainState {
    fn default() -> Self {
        Self {
            current_sequence: 0,
            last_hash: [0u8; CHAIN_HASH_SIZE],
            total_nodes: 0,
            created_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            last_updated_at: 0,
            status: ChainStatus::Active,
        }
    }
}

/// 链状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChainStatus {
    /// 活跃
    Active,
    /// 归档中
    Archiving,
    /// 已归档
    Archived,
    /// 异常 (检测到篡改)
    Compromised,
}

/// 链式审计引擎
pub struct AuditChain {
    /// 链状态
    state: RwLock<ChainState>,
    /// 节点缓存 (用于快速验证)
    node_cache: RwLock<HashMap<u64, ChainNode>>,
    /// 哈希索引 (哈希 -> 序号)
    hash_index: RwLock<HashMap<[u8; CHAIN_HASH_SIZE], u64>>,
    /// 最大缓存大小
    max_cache_size: usize,
}

impl AuditChain {
    /// 创建审计链
    pub fn new() -> Self {
        Self {
            state: RwLock::new(ChainState::default()),
            node_cache: RwLock::new(HashMap::new()),
            hash_index: RwLock::new(HashMap::new()),
            max_cache_size: 10000,
        }
    }

    /// 创建带初始哈希的审计链
    pub fn with_initial_hash(initial_hash: [u8; CHAIN_HASH_SIZE]) -> Self {
        let state = ChainState {
            last_hash: initial_hash,
            ..Default::default()
        };

        Self {
            state: RwLock::new(state),
            node_cache: RwLock::new(HashMap::new()),
            hash_index: RwLock::new(HashMap::new()),
            max_cache_size: 10000,
        }
    }

    /// 添加审计日志
    ///
    /// 返回新节点
    pub fn append(&self, entry: AuditLogEntry) -> Result<ChainNode> {
        let mut state = self.state.write();

        let sequence = state.current_sequence + 1;
        let node = ChainNode::new(state.last_hash, entry, sequence);

        // 更新状态
        state.current_sequence = sequence;
        state.last_hash = node.hash;
        state.total_nodes += 1;
        state.last_updated_at = node.timestamp;

        // 缓存节点
        let mut cache = self.node_cache.write();
        if cache.len() >= self.max_cache_size {
            // 移除最旧节点
            let oldest_seq = *cache.keys().min().unwrap();
            let oldest_node = cache.remove(&oldest_seq).unwrap();
            self.hash_index.write().remove(&oldest_node.hash);
        }
        cache.insert(sequence, node.clone());
        self.hash_index.write().insert(node.hash, sequence);

        Ok(node)
    }

    /// 批量添加日志
    pub fn append_batch(&self, entries: Vec<AuditLogEntry>) -> Result<Vec<ChainNode>> {
        entries.into_iter()
            .map(|entry| self.append(entry))
            .collect()
    }

    /// 获取当前状态
    pub fn state(&self) -> ChainState {
        self.state.read().clone()
    }

    /// 获取最后哈希
    pub fn last_hash(&self) -> [u8; CHAIN_HASH_SIZE] {
        self.state.read().last_hash
    }

    /// 获取节点数量
    pub fn node_count(&self) -> u64 {
        self.state.read().total_nodes
    }

    /// 通过序号获取节点
    pub fn get_node(&self, sequence: u64) -> Option<ChainNode> {
        self.node_cache.read().get(&sequence).cloned()
    }

    /// 通过哈希查找节点序号
    pub fn find_by_hash(&self, hash: &[u8; CHAIN_HASH_SIZE]) -> Option<u64> {
        self.hash_index.read().get(hash).copied()
    }

    /// 验证节点链
    ///
    /// O(1) 验证: 检查 prev_hash 是否存在于索引
    pub fn verify_node(&self, node: &ChainNode) -> bool {
        // 验证节点自身的哈希
        if !node.verify_hash() {
            return false;
        }

        // 对于第一个节点，prev_hash 应为全零
        if node.sequence == 1 {
            return node.prev_hash == [0u8; CHAIN_HASH_SIZE];
        }

        // 检查 prev_hash 是否存在于索引
        self.hash_index.read().contains_key(&node.prev_hash)
    }

    /// 验证连续性
    ///
    /// 验证从 seq_start 到 seq_end 的节点链连续性
    pub fn verify_continuity(&self, nodes: &[ChainNode]) -> Result<bool> {
        if nodes.is_empty() {
            return Ok(true);
        }

        // 验证第一个节点
        if !self.verify_node(&nodes[0]) {
            return Ok(false);
        }

        // 验证后续节点的 prev_hash 连接
        for i in 1..nodes.len() {
            if nodes[i].prev_hash != nodes[i - 1].hash {
                return Ok(false);
            }
            if !nodes[i].verify_hash() {
                return Ok(false);
            }
        }

        Ok(true)
    }

    /// 检测篡改位置
    ///
    /// 找到链中断的位置
    pub fn detect_tampering(&self, nodes: &[ChainNode]) -> Option<u64> {
        for (i, node) in nodes.iter().enumerate() {
            // 检查节点哈希
            if !node.verify_hash() {
                return Some(node.sequence);
            }

            // 检查链连接
            if i > 0 && node.prev_hash != nodes[i - 1].hash {
                return Some(node.sequence);
            }
        }

        None
    }

    /// 清空缓存
    pub fn clear_cache(&self) {
        self.node_cache.write().clear();
        self.hash_index.write().clear();
    }

    /// 设置最大缓存大小
    pub fn set_max_cache_size(&mut self, size: usize) {
        self.max_cache_size = size;
    }

    /// 获取缓存统计
    pub fn cache_stats(&self) -> CacheStats {
        CacheStats {
            cached_nodes: self.node_cache.read().len(),
            indexed_hashes: self.hash_index.read().len(),
            max_size: self.max_cache_size,
        }
    }
}

impl Default for AuditChain {
    fn default() -> Self {
        Self::new()
    }
}

/// 缓存统计
#[derive(Debug, Clone)]
pub struct CacheStats {
    /// 缓存节点数
    pub cached_nodes: usize,
    /// 索引哈希数
    pub indexed_hashes: usize,
    /// 最大大小
    pub max_size: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::AuditLevel;

    #[test]
    fn test_chain_node_creation() {
        let entry = AuditLogEntry::new(
            AuditLevel::Info,
            "test_event",
            "test_module",
            "test action",
        );

        let node = ChainNode::new([0u8; 32], entry, 1);

        assert_eq!(node.sequence, 1);
        assert!(node.verify_hash());
    }

    #[test]
    fn test_chain_append() {
        let chain = AuditChain::new();

        let entry1 = AuditLogEntry::new(
            AuditLevel::Info,
            "event1",
            "module1",
            "action1",
        );
        let entry2 = AuditLogEntry::new(
            AuditLevel::Warning,
            "event2",
            "module2",
            "action2",
        );

        let node1 = chain.append(entry1).unwrap();
        let node2 = chain.append(entry2).unwrap();

        assert_eq!(chain.node_count(), 2);
        assert_eq!(node2.prev_hash, node1.hash);
    }

    #[test]
    fn test_chain_verification() {
        let chain = AuditChain::new();

        let entry = AuditLogEntry::new(
            AuditLevel::Info,
            "event",
            "module",
            "action",
        );

        let node = chain.append(entry).unwrap();

        assert!(chain.verify_node(&node));
    }

    #[test]
    fn test_chain_continuity() {
        let chain = AuditChain::new();

        let entries = vec![
            AuditLogEntry::new(AuditLevel::Info, "e1", "m1", "a1"),
            AuditLogEntry::new(AuditLevel::Info, "e2", "m2", "a2"),
            AuditLogEntry::new(AuditLevel::Info, "e3", "m3", "a3"),
        ];

        let nodes = chain.append_batch(entries).unwrap();

        assert!(chain.verify_continuity(&nodes).unwrap());
    }

    #[test]
    fn test_tampering_detection() {
        let chain = AuditChain::new();

        let entry = AuditLogEntry::new(
            AuditLevel::Info,
            "event",
            "module",
            "action",
        );

        let node = chain.append(entry).unwrap();

        // 篡改节点
        let mut tampered = node.clone();
        tampered.hash = [1u8; 32];  // 修改哈希

        let nodes = vec![tampered];
        let tampering_pos = chain.detect_tampering(&nodes);

        assert_eq!(tampering_pos, Some(1));
    }
}