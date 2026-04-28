//! 审计验证模块

use crate::{Error, Result};
use crate::audit::{AuditChain, ChainNode, ChainState};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 验证结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationResult {
    /// 是否验证通过
    pub is_valid: bool,
    /// 验证的节点数量
    pub nodes_verified: u64,
    /// 篡改节点数量
    pub tampered_nodes: u64,
    /// 篡改位置列表
    pub tampering_positions: Vec<u64>,
    /// 验证时间
    pub verification_time: u64,
}

impl VerificationResult {
    /// 创建成功的验证结果
    pub fn success(nodes_verified: u64) -> Self {
        Self {
            is_valid: true,
            nodes_verified,
            tampered_nodes: 0,
            tampering_positions: Vec::new(),
            verification_time: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }

    /// 创建失败的验证结果
    pub fn failure(nodes_verified: u64, tampering_positions: Vec<u64>) -> Self {
        Self {
            is_valid: false,
            nodes_verified,
            tampered_nodes: tampering_positions.len() as u64,
            tampering_positions,
            verification_time: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }
    }
}

/// 篡改报告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TamperingReport {
    /// 篡改时间戳
    pub detected_at: u64,
    /// 篡改位置 (序号)
    pub position: u64,
    /// 篡改类型
    pub tampering_type: TamperingType,
    /// 原始哈希 (如果有)
    pub original_hash: Option<String>,
    /// 当前哈希
    pub current_hash: String,
    /// 证据详情
    pub evidence: HashMap<String, String>,
}

/// 篡改类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TamperingType {
    /// 节点哈希被修改
    HashModified,
    /// 链连接断裂
    ChainBroken,
    /// 内容被修改
    ContentModified,
    /// 时间戳被修改
    TimestampModified,
    /// 节点被删除
    NodeDeleted,
    /// 节点被插入
    NodeInserted,
}

/// 审计验证器
pub struct AuditVerifier {
    /// 审计链引用
    chain: AuditChain,
}

impl AuditVerifier {
    /// 创建验证器
    pub fn new(chain: AuditChain) -> Self {
        Self { chain }
    }

    /// 快速验证 (O(1))
    ///
    /// 仅验证最后节点与前一节点的连接
    pub fn quick_verify(&self, node: &ChainNode) -> bool {
        self.chain.verify_node(node)
    }

    /// 完整验证
    ///
    /// 验证整个链的完整性
    pub fn full_verify(&self, nodes: &[ChainNode]) -> Result<VerificationResult> {
        if nodes.is_empty() {
            return Ok(VerificationResult::success(0));
        }

        // 验证连续性
        let is_continuous = self.chain.verify_continuity(nodes)?;

        if is_continuous {
            Ok(VerificationResult::success(nodes.len() as u64))
        } else {
            // 检测篡改位置
            let positions = self.detect_all_tampering(nodes);
            Ok(VerificationResult::failure(nodes.len() as u64, positions))
        }
    }

    /// 检测所有篡改位置
    fn detect_all_tampering(&self, nodes: &[ChainNode]) -> Vec<u64> {
        let mut positions = Vec::new();

        for (i, node) in nodes.iter().enumerate() {
            // 检查节点哈希
            if !node.verify_hash() {
                positions.push(node.sequence);
                continue;
            }

            // 检查链连接
            if i > 0 {
                if node.prev_hash != nodes[i - 1].hash {
                    positions.push(node.sequence);
                }
            }
        }

        positions
    }

    /// 定点验证
    ///
    /// 验证指定序号节点的完整性
    pub fn verify_at(&self, sequence: u64) -> Result<bool> {
        let node = self.chain.get_node(sequence)
            .ok_or_else(|| Error::ChainVerificationFailed { index: sequence })?;

        Ok(self.quick_verify(&node))
    }

    /// 范围验证
    ///
    /// 验证从 start 到 end 的节点
    pub fn verify_range(&self, nodes: &[ChainNode], start: u64, end: u64) -> Result<VerificationResult> {
        let range_nodes: Vec<ChainNode> = nodes.iter()
            .filter(|n| n.sequence >= start && n.sequence <= end)
            .cloned()
            .collect();

        self.full_verify(&range_nodes)
    }

    /// 生成篡改报告
    pub fn generate_tampering_report(&self, node: &ChainNode, tampering_type: TamperingType) -> TamperingReport {
        TamperingReport {
            detected_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            position: node.sequence,
            tampering_type,
            original_hash: None,
            current_hash: node.hash_string(),
            evidence: HashMap::new(),
        }
    }

    /// 详细篡改报告
    pub fn detailed_tampering_report(&self, nodes: &[ChainNode]) -> Vec<TamperingReport> {
        let mut reports = Vec::new();

        for (i, node) in nodes.iter().enumerate() {
            if !node.verify_hash() {
                let report = TamperingReport {
                    detected_at: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                    position: node.sequence,
                    tampering_type: TamperingType::HashModified,
                    original_hash: None,
                    current_hash: node.hash_string(),
                    evidence: HashMap::from([
                        ("reason".to_string(), "hash_verification_failed".to_string()),
                    ]),
                };
                reports.push(report);
                continue;
            }

            if i > 0 && node.prev_hash != nodes[i - 1].hash {
                let report = TamperingReport {
                    detected_at: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                    position: node.sequence,
                    tampering_type: TamperingType::ChainBroken,
                    original_hash: Some(nodes[i - 1].hash_string()),
                    current_hash: node.hash_string(),
                    evidence: HashMap::from([
                        ("expected_prev_hash".to_string(), nodes[i - 1].hash_string()),
                        ("actual_prev_hash".to_string(), hex::encode(node.prev_hash)),
                    ]),
                };
                reports.push(report);
            }
        }

        reports
    }

    /// 统计验证
    ///
    /// 计算验证统计信息
    pub fn statistics(&self, nodes: &[ChainNode]) -> VerificationStatistics {
        let mut stats = VerificationStatistics::default();

        for (i, node) in nodes.iter().enumerate() {
            stats.total_nodes += 1;

            if node.verify_hash() {
                stats.valid_nodes += 1;
            } else {
                stats.invalid_nodes += 1;
                stats.hash_failures += 1;
            }

            if i > 0 {
                if node.prev_hash == nodes[i - 1].hash {
                    stats.valid_links += 1;
                } else {
                    stats.broken_links += 1;
                }
            }
        }

        stats.valid_percentage = if stats.total_nodes > 0 {
            (stats.valid_nodes as f64 / stats.total_nodes as f64) * 100.0
        } else {
            100.0
        };

        stats
    }

    /// 重新计算链哈希
    ///
    /// 从指定节点开始重新计算所有哈希
    pub fn recalculate_chain(&self, nodes: &mut [ChainNode], start_index: usize) -> Result<()> {
        if start_index >= nodes.len() {
            return Ok(());
        }

        for i in start_index..nodes.len() {
            let prev_hash = if i == 0 {
                [0u8; 32]
            } else {
                nodes[i - 1].hash
            };

            // 重新计算哈希
            let hash = ChainNode::compute_hash(
                &prev_hash,
                &nodes[i].entry,
                nodes[i].timestamp,
            );

            nodes[i].prev_hash = prev_hash;
            nodes[i].hash = hash;
        }

        Ok(())
    }
}

/// 验证统计
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VerificationStatistics {
    /// 总节点数
    pub total_nodes: u64,
    /// 有效节点数
    pub valid_nodes: u64,
    /// 无效节点数
    pub invalid_nodes: u64,
    /// 有效链接数
    pub valid_links: u64,
    /// 断裂链接数
    pub broken_links: u64,
    /// 哈希失败数
    pub hash_failures: u64,
    /// 有效百分比
    pub valid_percentage: f64,
}

/// 定期验证任务配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeriodicVerificationConfig {
    /// 验证间隔 (秒)
    pub interval_seconds: u64,
    /// 每次验证节点数
    pub batch_size: usize,
    /// 是否自动报告篡改
    pub auto_report: bool,
}

impl Default for PeriodicVerificationConfig {
    fn default() -> Self {
        Self {
            interval_seconds: 3600,  // 每小时
            batch_size: 1000,
            auto_report: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::{AuditLogEntry, AuditLevel, AuditChain};

    #[test]
    fn test_verification_result() {
        let success = VerificationResult::success(100);
        assert!(success.is_valid);
        assert_eq!(success.nodes_verified, 100);

        let failure = VerificationResult::failure(100, vec![50, 51]);
        assert!(!failure.is_valid);
        assert_eq!(failure.tampered_nodes, 2);
    }

    #[test]
    fn test_quick_verify() {
        let chain = AuditChain::new();
        let verifier = AuditVerifier::new(chain);

        let entry = AuditLogEntry::new(AuditLevel::Info, "test", "module", "action");
        let node = AuditChain::new().append(entry).unwrap();

        assert!(verifier.quick_verify(&node));
    }

    #[test]
    fn test_full_verify() {
        let chain = AuditChain::new();

        let entries = vec![
            AuditLogEntry::new(AuditLevel::Info, "e1", "m1", "a1"),
            AuditLogEntry::new(AuditLevel::Info, "e2", "m2", "a2"),
        ];

        let nodes = chain.append_batch(entries).unwrap();
        let verifier = AuditVerifier::new(chain);

        let result = verifier.full_verify(&nodes).unwrap();
        assert!(result.is_valid);
    }

    #[test]
    fn test_tampering_detection() {
        let chain = AuditChain::new();

        let entry = AuditLogEntry::new(AuditLevel::Info, "test", "module", "action");
        let node = chain.append(entry).unwrap();

        // 篡改节点
        let mut tampered = node.clone();
        tampered.hash = [1u8; 32];

        let verifier = AuditVerifier::new(chain);
        let reports = verifier.detailed_tampering_report(&[tampered]);

        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0].tampering_type, TamperingType::HashModified);
    }

    #[test]
    fn test_statistics() {
        let chain = AuditChain::new();

        let entries = vec![
            AuditLogEntry::new(AuditLevel::Info, "e1", "m1", "a1"),
            AuditLogEntry::new(AuditLevel::Info, "e2", "m2", "a2"),
        ];

        let nodes = chain.append_batch(entries).unwrap();
        let verifier = AuditVerifier::new(chain);

        let stats = verifier.statistics(&nodes);

        assert_eq!(stats.total_nodes, 2);
        assert_eq!(stats.valid_nodes, 2);
        assert_eq!(stats.valid_links, 1);
    }
}