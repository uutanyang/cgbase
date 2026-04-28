//! 篡改检测器实现

use crate::{Error, Result};
use crate::audit::{LogId, AuditLogEntry};
use crate::audit::chain::{AuditChain, ChainHash, ZERO_HASH};
use chrono::{DateTime, Utc};

/// 检测结果
#[derive(Debug, Clone)]
pub struct DetectionResult {
    /// 是否检测到篡改
    pub tampering_detected: bool,
    /// 篡改位置 (日志 ID)
    pub tampered_log_id: Option<LogId>,
    /// 检测时间
    pub detection_time: DateTime<Utc>,
    /// 检测详情
    pub details: String,
}

impl DetectionResult {
    /// 正常结果
    pub fn ok() -> Self {
        Self {
            tampering_detected: false,
            tampered_log_id: None,
            detection_time: Utc::now(),
            details: "Chain integrity verified".to_string(),
        }
    }

    /// 检测到篡改
    pub fn tampered(log_id: LogId, details: String) -> Self {
        Self {
            tampering_detected: true,
            tampered_log_id: Some(log_id),
            detection_time: Utc::now(),
            details,
        }
    }
}

/// 篡改检测器
pub struct TamperingDetector {
    /// 审计链
    chain: AuditChain,
}

impl TamperingDetector {
    /// 创建检测器
    pub fn new(chain: AuditChain) -> Self {
        Self { chain }
    }

    /// O(1) 快速检测
    ///
    /// 通过比较链首哈希与存储的最新哈希，快速检测是否有篡改
    pub fn quick_detect(&self) -> Result<DetectionResult> {
        let head_hash = self.chain.head_hash();

        // 如果链为空，返回正常
        if head_hash == ZERO_HASH {
            return Ok(DetectionResult::ok());
        }

        // 获取最新日志
        let latest_id = self.chain.count();
        if latest_id == 0 {
            return Ok(DetectionResult::ok());
        }

        let latest_entry = self.chain.read_log(latest_id)?;

        // 比较链首哈希
        if latest_entry.hash == head_hash {
            Ok(DetectionResult::ok())
        } else {
            Ok(DetectionResult::tampered(latest_id, "Head hash mismatch".to_string()))
        }
    }

    /// 全链检测
    ///
    /// 逐条验证所有日志的哈希和链链接
    pub fn full_detect(&self) -> Result<DetectionResult> {
        let total = self.chain.count();

        if total == 0 {
            return Ok(DetectionResult::ok());
        }

        // 验证完整链
        let valid = self.chain.verify_chain(1, total)?;

        if valid {
            Ok(DetectionResult::ok())
        } else {
            // 定位篡改位置
            self.locate_tampering(1, total)
        }
    }

    /// 定位篡改位置
    ///
    /// 使用二分法快速定位篡改的日志条目
    fn locate_tampering(&self, start: LogId, end: LogId) -> Result<DetectionResult> {
        if start == end {
            let entry = self.chain.read_log(start)?;

            if !entry.verify_hash() {
                return Ok(DetectionResult::tampered(start, "Hash verification failed".to_string()));
            }

            // 检查链接
            let prev_hash = if start == 1 {
                ZERO_HASH
            } else {
                self.chain.read_log(start - 1)?.hash
            };

            if entry.prev_hash != prev_hash {
                return Ok(DetectionResult::tampered(start, "Chain link broken".to_string()));
            }

            return Ok(DetectionResult::tampered(start, "Unknown tampering".to_string()));
        }

        let mid = (start + end) / 2;

        // 检查前半段
        let first_half_valid = self.chain.verify_chain(start, mid)?;

        if !first_half_valid {
            return self.locate_tampering(start, mid);
        }

        // 检查后半段
        return self.locate_tampering(mid + 1, end);
    }

    /// 范围检测
    pub fn detect_range(&self, start_id: LogId, end_id: LogId) -> Result<DetectionResult> {
        let valid = self.chain.verify_chain(start_id, end_id)?;

        if valid {
            Ok(DetectionResult::ok())
        } else {
            self.locate_tampering(start_id, end_id)
        }
    }

    /// 生成安全报告
    pub fn generate_report(&self) -> Result<SecurityReport> {
        let quick_result = self.quick_detect()?;
        let full_result = self.full_detect()?;

        Ok(SecurityReport {
            total_logs: self.chain.count(),
            quick_check_passed: !quick_result.tampering_detected,
            full_check_passed: !full_result.tampering_detected,
            tampered_log_ids: if full_result.tampered_log_id.is_some() {
                vec![full_result.tampered_log_id.unwrap()]
            } else {
                vec![]
            },
            report_time: Utc::now(),
        })
    }
}

/// 安全报告
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SecurityReport {
    /// 总日志数
    pub total_logs: LogId,
    /// 快速检测通过
    pub quick_check_passed: bool,
    /// 全链检测通过
    pub full_check_passed: bool,
    /// 篡改日志 ID 列表
    pub tampered_log_ids: Vec<LogId>,
    /// 报告时间
    pub report_time: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_detector() -> TamperingDetector {
        let temp_dir = std::env::temp_dir().join("audit_detect_test");
        std::fs::create_dir_all(&temp_dir).ok();
        let chain = AuditChain::new(temp_dir);
        chain.initialize().ok();
        TamperingDetector::new(chain)
    }

    #[test]
    fn test_quick_detect_empty() {
        let detector = create_test_detector();

        let result = detector.quick_detect().unwrap();
        assert!(!result.tampering_detected);
    }

    #[test]
    fn test_full_detect() {
        let detector = create_test_detector();

        // 写入几条日志
        for i in 0..3 {
            let content = crate::audit::AuditContent::new(
                crate::audit::AuditEventType::DataAccess,
                format!("user-{}", i),
                "table:users".to_string(),
                "read".to_string(),
            );
            detector.chain.write_log(content).unwrap();
        }

        let result = detector.full_detect().unwrap();
        assert!(!result.tampering_detected);
    }

    #[test]
    fn test_generate_report() {
        let detector = create_test_detector();

        let report = detector.generate_report().unwrap();
        assert!(report.quick_check_passed);
    }
}