//! # SM3 链式防篡改审计 (RS-11)
//!
//! 每条审计日志写入前计算 Hash(前一条Hash+当前内容+时间戳) 形成链式结构。
//! O(1) 时间发现任何中间篡改。
//!
//! ## 特性
//!
//! - 链式哈希结构
//! - SM3 算法
//! - O(1) 篡改检测
//! - 日志归档支持
//!
//! ## 性能目标
//!
//! - 篡改检测: O(1)
//! - 日志写入延迟: ≤ 1ms

mod chain;
mod log_entry;
mod storage;
mod verification;

pub use chain::{AuditChain, ChainNode, ChainState};
pub use log_entry::{AuditLogEntry, AuditEventType, AuditLevel};
pub use storage::{AuditStorage, AuditStorageConfig};
pub use verification::{AuditVerifier, VerificationResult, TamperingReport};

/// SM3 哈希长度
pub const CHAIN_HASH_SIZE: usize = 32;

/// 链节点 ID 长度
pub const CHAIN_NODE_ID_SIZE: usize = 16;

/// 归档周期默认值 (天)
pub const DEFAULT_ARCHIVE_PERIOD_DAYS: u32 = 30;

/// 单文件最大日志数
pub const MAX_LOGS_PER_FILE: usize = 100_000;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constants() {
        assert_eq!(CHAIN_HASH_SIZE, 32);
        assert_eq!(DEFAULT_ARCHIVE_PERIOD_DAYS, 30);
    }
}