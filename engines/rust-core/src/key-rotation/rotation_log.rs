//! 密钥轮换日志模块

use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use parking_lot::RwLock;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// 轮换记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RotationRecord {
    /// 密钥 ID
    pub key_id: String,
    /// 新版本号
    pub new_version: u32,
    /// 触发方式
    pub trigger: crate::key_rotation::RotationTrigger,
    /// 轮换时间 (Unix timestamp)
    pub rotated_at: u64,
    /// 旧版本号 (如果有)
    pub old_version: Option<u32>,
    /// 操作者 (手动轮换时)
    pub operator: Option<String>,
    /// 备注
    pub notes: Option<String>,
}

impl RotationRecord {
    /// 创建轮换记录
    pub fn new(
        key_id: impl Into<String>,
        new_version: u32,
        trigger: crate::key_rotation::RotationTrigger,
        instant: Instant,
    ) -> Self {
        let rotated_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Self {
            key_id: key_id.into(),
            new_version,
            trigger,
            rotated_at,
            old_version: None,
            operator: None,
            notes: None,
        }
    }

    /// 设置旧版本
    pub fn with_old_version(mut self, version: u32) -> Self {
        self.old_version = Some(version);
        self
    }

    /// 设置操作者
    pub fn with_operator(mut self, operator: impl Into<String>) -> Self {
        self.operator = Some(operator.into());
        self
    }

    /// 设置备注
    pub fn with_notes(mut self, notes: impl Into<String>) -> Self {
        self.notes = Some(notes.into());
        self
    }

    /// 获取年龄 (天数)
    pub fn age_days(&self) -> u32 {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        ((now - self.rotated_at) / 86400) as u32
    }
}

/// 轮换时间信息
#[derive(Debug, Clone)]
pub struct RotationTime {
    /// 最后轮换时间
    last_rotation: Instant,
    /// 轮换版本
    version: u32,
}

impl RotationTime {
    /// 创建轮换时间
    pub fn new(version: u32) -> Self {
        Self {
            last_rotation: Instant::now(),
            version,
        }
    }

    /// 获取距离上次轮换的天数
    pub fn elapsed_days(&self) -> u32 {
        (self.last_rotation.elapsed().as_secs() / 86400) as u32
    }

    /// 获取距离上次轮换的小时数
    pub fn elapsed_hours(&self) -> u32 {
        (self.last_rotation.elapsed().as_secs() / 3600) as u32
    }
}

/// 轮换日志
pub struct RotationLog {
    /// 轮换历史: key_id -> records
    history: RwLock<HashMap<String, Vec<RotationRecord>>>,
    /// 最后轮换时间: key_id -> RotationTime
    last_rotations: RwLock<HashMap<String, RotationTime>>,
}

impl RotationLog {
    /// 创建轮换日志
    pub fn new() -> Self {
        Self {
            history: RwLock::new(HashMap::new()),
            last_rotations: RwLock::new(HashMap::new()),
        }
    }

    /// 记录轮换
    pub fn record(
        &self,
        key_id: &str,
        new_version: u32,
        trigger: crate::key_rotation::RotationTrigger,
        instant: Instant,
    ) -> Result<()> {
        let record = RotationRecord::new(key_id, new_version, trigger, instant);

        // 添加到历史
        self.history
            .write()
            .entry(key_id.to_string())
            .or_insert_with(Vec::new)
            .push(record);

        // 更新最后轮换时间
        self.last_rotations
            .write()
            .insert(key_id.to_string(), RotationTime::new(new_version));

        Ok(())
    }

    /// 记录轮换 (带详细信息)
    pub fn record_with_details(
        &self,
        key_id: &str,
        new_version: u32,
        old_version: Option<u32>,
        trigger: crate::key_rotation::RotationTrigger,
        operator: Option<&str>,
        notes: Option<&str>,
    ) -> Result<()> {
        let mut record = RotationRecord::new(key_id, new_version, trigger, Instant::now());

        if let Some(v) = old_version {
            record = record.with_old_version(v);
        }
        if let Some(o) = operator {
            record = record.with_operator(o);
        }
        if let Some(n) = notes {
            record = record.with_notes(n);
        }

        self.history
            .write()
            .entry(key_id.to_string())
            .or_insert_with(Vec::new)
            .push(record);

        self.last_rotations
            .write()
            .insert(key_id.to_string(), RotationTime::new(new_version));

        Ok(())
    }

    /// 获取最后轮换时间
    pub fn last_rotation(&self, key_id: &str) -> Result<RotationTime> {
        let last = self.last_rotations.read();
        last.get(key_id)
            .cloned()
            .ok_or_else(|| Error::KeyRetrieval(format!("No rotation history for key {}", key_id)))
    }

    /// 获取轮换历史
    pub fn get_history(&self, key_id: &str) -> Result<Vec<RotationRecord>> {
        let history = self.history.read();
        history.get(key_id)
            .cloned()
            .ok_or_else(|| Error::KeyRetrieval(format!("No rotation history for key {}", key_id)))
    }

    /// 获取所有轮换历史
    pub fn get_all_history(&self) -> HashMap<String, Vec<RotationRecord>> {
        self.history.read().clone()
    }

    /// 获取最近 N 条轮换记录
    pub fn get_recent_history(&self, key_id: &str, n: usize) -> Result<Vec<RotationRecord>> {
        let history = self.history.read();
        history.get(key_id)
            .map(|records| {
                let start = records.len().saturating_sub(n);
                records[start..].to_vec()
            })
            .ok_or_else(|| Error::KeyRetrieval(format!("No rotation history for key {}", key_id)))
    }

    /// 获取轮换次数
    pub fn rotation_count(&self, key_id: &str) -> usize {
        self.history.read().get(key_id).map(|v| v.len()).unwrap_or(0)
    }

    /// 获取所有密钥的轮换统计
    pub fn get_rotation_stats(&self) -> RotationStats {
        let history = self.history.read();
        let last_rotations = self.last_rotations.read();

        let total_keys = history.len();
        let total_rotations: usize = history.values().map(|v| v.len()).sum();

        let auto_rotations = history.values()
            .flat_map(|v| v.iter())
            .filter(|r| r.trigger == crate::key_rotation::RotationTrigger::AutoScheduled)
            .count();

        let manual_rotations = history.values()
            .flat_map(|v| v.iter())
            .filter(|r| r.trigger == crate::key_rotation::RotationTrigger::Manual)
            .count();

        RotationStats {
            total_keys,
            total_rotations,
            auto_rotations,
            manual_rotations,
            leak_triggered_rotations: history.values()
                .flat_map(|v| v.iter())
                .filter(|r| r.trigger == crate::key_rotation::RotationTrigger::LeakDetected)
                .count(),
        }
    }

    /// 清除历史
    pub fn clear(&self) {
        self.history.write().clear();
        self.last_rotations.write().clear();
    }

    /// 序列化历史为 JSON
    pub fn to_json(&self) -> Result<String> {
        let history = self.history.read();
        serde_json::to_string(&*history)
            .map_err(|e| Error::Serialization(e.to_string()))
    }

    /// 从 JSON 加载历史
    pub fn from_json(&self, json: &str) -> Result<()> {
        let history: HashMap<String, Vec<RotationRecord>> = serde_json::from_str(json)
            .map_err(|e| Error::Deserialization(e.to_string()))?;

        *self.history.write() = history;

        // 重建最后轮换时间
        let mut last_rotations = self.last_rotations.write();
        for (key_id, records) in &*self.history.read() {
            if let Some(last) = records.last() {
                last_rotations.insert(
                    key_id.clone(),
                    RotationTime::new(last.new_version),
                );
            }
        }

        Ok(())
    }
}

impl Default for RotationLog {
    fn default() -> Self {
        Self::new()
    }
}

/// 轮换统计信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RotationStats {
    /// 密钥总数
    pub total_keys: usize,
    /// 轮换总次数
    pub total_rotations: usize,
    /// 自动轮换次数
    pub auto_rotations: usize,
    /// 手动轮换次数
    pub manual_rotations: usize,
    /// 泄露触发轮换次数
    pub leak_triggered_rotations: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::key_rotation::RotationTrigger;

    #[test]
    fn test_rotation_record() {
        let record = RotationRecord::new(
            "key_001",
            2,
            RotationTrigger::Manual,
            Instant::now(),
        );

        assert_eq!(record.key_id, "key_001");
        assert_eq!(record.new_version, 2);
        assert_eq!(record.trigger, RotationTrigger::Manual);
    }

    #[test]
    fn test_rotation_record_with_details() {
        let record = RotationRecord::new("key_001", 2, RotationTrigger::Manual, Instant::now())
            .with_old_version(1)
            .with_operator("admin")
            .with_notes("Scheduled rotation");

        assert_eq!(record.old_version, Some(1));
        assert_eq!(record.operator, Some("admin".to_string()));
        assert_eq!(record.notes, Some("Scheduled rotation".to_string()));
    }

    #[test]
    fn test_rotation_log() {
        let log = RotationLog::new();

        log.record("key_001", 1, RotationTrigger::AutoScheduled, Instant::now()).unwrap();
        log.record("key_001", 2, RotationTrigger::Manual, Instant::now()).unwrap();

        assert_eq!(log.rotation_count("key_001"), 2);

        let history = log.get_history("key_001").unwrap();
        assert_eq!(history.len(), 2);
    }

    #[test]
    fn test_last_rotation() {
        let log = RotationLog::new();

        log.record("key_001", 1, RotationTrigger::AutoScheduled, Instant::now()).unwrap();

        let last = log.last_rotation("key_001").unwrap();
        assert_eq!(last.version, 1);
        assert_eq!(last.elapsed_days(), 0);
    }

    #[test]
    fn test_rotation_stats() {
        let log = RotationLog::new();

        log.record("key_001", 1, RotationTrigger::AutoScheduled, Instant::now()).unwrap();
        log.record("key_001", 2, RotationTrigger::Manual, Instant::now()).unwrap();
        log.record("key_002", 1, RotationTrigger::AutoScheduled, Instant::now()).unwrap();

        let stats = log.get_rotation_stats();
        assert_eq!(stats.total_keys, 2);
        assert_eq!(stats.total_rotations, 3);
        assert_eq!(stats.auto_rotations, 2);
        assert_eq!(stats.manual_rotations, 1);
    }

    #[test]
    fn test_rotation_log_json() {
        let log = RotationLog::new();

        log.record("key_001", 1, RotationTrigger::AutoScheduled, Instant::now()).unwrap();

        let json = log.to_json().unwrap();
        assert!(json.contains("key_001"));

        let log2 = RotationLog::new();
        log2.from_json(&json).unwrap();

        assert_eq!(log2.rotation_count("key_001"), 1);
    }
}