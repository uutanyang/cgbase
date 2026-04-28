//! 审计日志模块
//!
//! 记录 TDE 加解密操作日志，支持合规报告生成。

use crate::error::Result;
use crate::crypto::Sm3;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// 审计事件类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditEventType {
    /// 加密操作
    Encrypt = 1,
    
    /// 解密操作
    Decrypt = 2,
    
    /// 密钥生成
    KeyGenerate = 3,
    
    /// 密钥轮换
    KeyRotate = 4,
    
    /// 密钥删除
    KeyDelete = 5,
    
    /// 配置变更
    ConfigChange = 6,
    
    /// 异常告警
    Exception = 7,
    
    /// 访问拒绝
    AccessDenied = 8,
}

impl AuditEventType {
    /// 获取事件名称
    pub fn name(&self) -> &'static str {
        match self {
            AuditEventType::Encrypt => "ENCRYPT",
            AuditEventType::Decrypt => "DECRYPT",
            AuditEventType::KeyGenerate => "KEY_GENERATE",
            AuditEventType::KeyRotate => "KEY_ROTATE",
            AuditEventType::KeyDelete => "KEY_DELETE",
            AuditEventType::ConfigChange => "CONFIG_CHANGE",
            AuditEventType::Exception => "EXCEPTION",
            AuditEventType::AccessDenied => "ACCESS_DENIED",
        }
    }
}

/// TDE 审计日志条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TdeAuditEntry {
    /// 日志 ID
    id: u64,
    
    /// 事件类型
    event_type: AuditEventType,
    
    /// 表名
    table_name: String,
    
    /// 字段名
    field_name: String,
    
    /// 密钥 ID
    key_id: String,
    
    /// 密钥版本
    key_version: String,
    
    /// 操作用户
    user_id: String,
    
    /// 操作时间
    timestamp: i64,
    
    /// 操作结果
    result: AuditResult,
    
    /// 结果消息
    message: String,
    
    /// 前一条日志哈希（链式）
    prev_hash: String,
    
    /// 当前日志哈希
    hash: String,
    
    /// Trace ID
    trace_id: String,
}

/// 操作结果
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuditResult {
    /// 成功
    Success = 0,
    
    /// 失败
    Failure = 1,
    
    /// 警告
    Warning = 2,
}

/// TDE 审计日志
pub struct TdeAuditLog {
    /// 日志条目列表
    entries: VecDeque<TdeAuditEntry>,
    
    /// 当前日志 ID
    current_id: u64,
    
    /// 最后一条日志的哈希
    last_hash: String,
    
    /// 最大日志数量
    max_entries: usize,
    
    /// 是否启用链式哈希
    chain_hash_enabled: bool,
}

impl TdeAuditLog {
    /// 创建审计日志
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: VecDeque::new(),
            current_id: 0,
            last_hash: String::new(),
            max_entries,
            chain_hash_enabled: true,
        }
    }
    
    /// 记录加密操作
    pub fn log_encrypt(
        &mut self,
        table_name: &str,
        field_name: &str,
        key_id: &str,
        key_version: &str,
        user_id: &str,
        result: AuditResult,
        message: &str,
        trace_id: &str,
    ) -> Result<u64> {
        self.log(
            AuditEventType::Encrypt,
            table_name,
            field_name,
            key_id,
            key_version,
            user_id,
            result,
            message,
            trace_id,
        )
    }
    
    /// 记录解密操作
    pub fn log_decrypt(
        &mut self,
        table_name: &str,
        field_name: &str,
        key_id: &str,
        key_version: &str,
        user_id: &str,
        result: AuditResult,
        message: &str,
        trace_id: &str,
    ) -> Result<u64> {
        self.log(
            AuditEventType::Decrypt,
            table_name,
            field_name,
            key_id,
            key_version,
            user_id,
            result,
            message,
            trace_id,
        )
    }
    
    /// 记录密钥轮换
    pub fn log_key_rotate(
        &mut self,
        key_id: &str,
        old_version: &str,
        new_version: &str,
        user_id: &str,
        result: AuditResult,
        message: &str,
        trace_id: &str,
    ) -> Result<u64> {
        self.log(
            AuditEventType::KeyRotate,
            "",
            "",
            key_id,
            format!("{} -> {}", old_version, new_version).as_str(),
            user_id,
            result,
            message,
            trace_id,
        )
    }
    
    /// 记录异常
    pub fn log_exception(
        &mut self,
        table_name: &str,
        field_name: &str,
        message: &str,
        trace_id: &str,
    ) -> Result<u64> {
        self.log(
            AuditEventType::Exception,
            table_name,
            field_name,
            "",
            "",
            "",
            AuditResult::Failure,
            message,
            trace_id,
        )
    }
    
    /// 通用日志记录
    fn log(
        &mut self,
        event_type: AuditEventType,
        table_name: &str,
        field_name: &str,
        key_id: &str,
        key_version: &str,
        user_id: &str,
        result: AuditResult,
        message: &str,
        trace_id: &str,
    ) -> Result<u64> {
        self.current_id += 1;
        
        let timestamp = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        
        // 计算链式哈希
        let hash = if self.chain_hash_enabled {
            self.compute_chain_hash(
                self.current_id,
                event_type,
                table_name,
                field_name,
                key_id,
                key_version,
                user_id,
                timestamp,
                result,
                message,
                trace_id,
            )
        } else {
            String::new()
        };
        
        let entry = TdeAuditEntry {
            id: self.current_id,
            event_type,
            table_name: table_name.to_string(),
            field_name: field_name.to_string(),
            key_id: key_id.to_string(),
            key_version: key_version.to_string(),
            user_id: user_id.to_string(),
            timestamp,
            result,
            message: message.to_string(),
            prev_hash: self.last_hash.clone(),
            hash: hash.clone(),
            trace_id: trace_id.to_string(),
        };
        
        self.last_hash = hash;
        self.entries.push_back(entry);
        
        // 检查日志数量
        while self.entries.len() > self.max_entries {
            self.entries.pop_front();
        }
        
        Ok(self.current_id)
    }
    
    /// 计算链式哈希
    fn compute_chain_hash(
        &self,
        id: u64,
        event_type: AuditEventType,
        table_name: &str,
        field_name: &str,
        key_id: &str,
        key_version: &str,
        user_id: &str,
        timestamp: i64,
        result: AuditResult,
        message: &str,
        trace_id: &str,
    ) -> String {
        // 构造哈希输入
        let mut hash_input = Vec::new();
        hash_input.extend_from_slice(self.last_hash.as_bytes());
        hash_input.extend_from_slice(id.to_be_bytes().as_slice());
        hash_input.push(event_type as u8);
        hash_input.extend_from_slice(table_name.as_bytes());
        hash_input.extend_from_slice(field_name.as_bytes());
        hash_input.extend_from_slice(key_id.as_bytes());
        hash_input.extend_from_slice(key_version.as_bytes());
        hash_input.extend_from_slice(user_id.as_bytes());
        hash_input.extend_from_slice(timestamp.to_be_bytes().as_slice());
        hash_input.push(result as u8);
        hash_input.extend_from_slice(message.as_bytes());
        hash_input.extend_from_slice(trace_id.as_bytes());
        
        // 使用 SM3 计算哈希
        let hash_bytes = Sm3::hash_bytes(&hash_input);
        hex::encode(hash_bytes)
    }
    
    /// 验证链式完整性
    pub fn verify_chain(&self) -> Result<bool> {
        if !self.chain_hash_enabled {
            return Ok(true);
        }
        
        let mut prev_hash = String::new();
        
        for entry in &self.entries {
            // 计算当前条目的哈希
            let expected_hash = self.compute_chain_hash(
                entry.id,
                entry.event_type,
                &entry.table_name,
                &entry.field_name,
                &entry.key_id,
                &entry.key_version,
                &entry.user_id,
                entry.timestamp,
                entry.result,
                &entry.message,
                &entry.trace_id,
            );
            
            // 验证前一条哈希
            if entry.prev_hash != prev_hash {
                return Ok(false);
            }
            
            // 验证当前哈希
            if entry.hash != expected_hash {
                return Ok(false);
            }
            
            prev_hash = entry.hash.clone();
        }
        
        Ok(true)
    }
    
    /// 获取日志数量
    pub fn count(&self) -> usize {
        self.entries.len()
    }
    
    /// 获取所有日志
    pub fn all_entries(&self) -> Vec<&TdeAuditEntry> {
        self.entries.iter().collect()
    }
    
    /// 查询日志（按时间范围）
    pub fn query_by_time(&self, start: i64, end: i64) -> Vec<&TdeAuditEntry> {
        self.entries
            .iter()
            .filter(|e| e.timestamp >= start && e.timestamp <= end)
            .collect()
    }
    
    /// 查询日志（按表名）
    pub fn query_by_table(&self, table_name: &str) -> Vec<&TdeAuditEntry> {
        self.entries
            .iter()
            .filter(|e| e.table_name == table_name)
            .collect()
    }
    
    /// 查询日志（按事件类型）
    pub fn query_by_event(&self, event_type: AuditEventType) -> Vec<&TdeAuditEntry> {
        self.entries
            .iter()
            .filter(|e| e.event_type == event_type)
            .collect()
    }
    
    /// 生成合规报告
    pub fn generate_compliance_report(&self, start: i64, end: i64) -> ComplianceReport {
        let entries = self.query_by_time(start, end);
        
        let mut encrypt_count = 0;
        let mut decrypt_count = 0;
        let mut failure_count = 0;
        let mut exception_count = 0;
        
        for entry in &entries {
            match entry.event_type {
                AuditEventType::Encrypt => encrypt_count += 1,
                AuditEventType::Decrypt => decrypt_count += 1,
                AuditEventType::Exception => exception_count += 1,
                _ => {}
            }
            
            if entry.result == AuditResult::Failure {
                failure_count += 1;
            }
        }
        
        ComplianceReport {
            start_time: start,
            end_time: end,
            total_operations: entries.len(),
            encrypt_count,
            decrypt_count,
            failure_count,
            exception_count,
            chain_valid: self.verify_chain().unwrap_or(false),
        }
    }
    
    /// 导出日志（JSON）
    pub fn export_json(&self) -> Result<String> {
        Ok(serde_json::to_string(&self.entries)
            .map_err(|_| crate::error::Error::Serialization("审计日志导出失败".into()))?)
    }
}

/// 合规报告
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceReport {
    /// 报告开始时间
    pub start_time: i64,
    
    /// 报告结束时间
    pub end_time: i64,
    
    /// 总操作数
    pub total_operations: usize,
    
    /// 加密操作数
    pub encrypt_count: usize,
    
    /// 解密操作数
    pub decrypt_count: usize,
    
    /// 失败操作数
    pub failure_count: usize,
    
    /// 异常数
    pub exception_count: usize,
    
    /// 链式完整性
    pub chain_valid: bool,
}

/// 线程安全的审计日志
pub struct SharedTdeAuditLog {
    inner: Arc<Mutex<TdeAuditLog>>,
}

impl SharedTdeAuditLog {
    /// 创建共享审计日志
    pub fn new(max_entries: usize) -> Self {
        Self {
            inner: Arc::new(Mutex::new(TdeAuditLog::new(max_entries))),
        }
    }
    
    /// 记录加密操作
    pub fn log_encrypt(
        &self,
        table_name: &str,
        field_name: &str,
        key_id: &str,
        key_version: &str,
        user_id: &str,
        result: AuditResult,
        message: &str,
        trace_id: &str,
    ) -> Result<u64> {
        self.inner.lock().unwrap().log_encrypt(
            table_name,
            field_name,
            key_id,
            key_version,
            user_id,
            result,
            message,
            trace_id,
        )
    }
    
    /// 记录解密操作
    pub fn log_decrypt(
        &self,
        table_name: &str,
        field_name: &str,
        key_id: &str,
        key_version: &str,
        user_id: &str,
        result: AuditResult,
        message: &str,
        trace_id: &str,
    ) -> Result<u64> {
        self.inner.lock().unwrap().log_decrypt(
            table_name,
            field_name,
            key_id,
            key_version,
            user_id,
            result,
            message,
            trace_id,
        )
    }
    
    /// 验证链式完整性
    pub fn verify_chain(&self) -> Result<bool> {
        self.inner.lock().unwrap().verify_chain()
    }
    
    /// 获取日志数量
    pub fn count(&self) -> usize {
        self.inner.lock().unwrap().count()
    }
    
    /// 生成合规报告
    pub fn generate_report(&self, start: i64, end: i64) -> ComplianceReport {
        self.inner.lock().unwrap().generate_compliance_report(start, end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_audit_event_type() {
        let event = AuditEventType::Encrypt;
        assert_eq!(event.name(), "ENCRYPT");
    }
    
    #[test]
    fn test_audit_log() {
        let mut log = TdeAuditLog::new(100);
        
        let id = log.log_encrypt(
            "user",
            "phone",
            "key-001",
            "v1",
            "admin",
            AuditResult::Success,
            "加密成功",
            "trace-001",
        ).unwrap();
        
        assert_eq!(id, 1);
        assert_eq!(log.count(), 1);
    }
    
    #[test]
    fn test_chain_hash() {
        let mut log = TdeAuditLog::new(100);
        
        log.log_encrypt(
            "user",
            "phone",
            "key-001",
            "v1",
            "admin",
            AuditResult::Success,
            "加密成功",
            "trace-001",
        ).unwrap();
        
        log.log_decrypt(
            "user",
            "phone",
            "key-001",
            "v1",
            "admin",
            AuditResult::Success,
            "解密成功",
            "trace-001",
        ).unwrap();
        
        assert!(log.verify_chain().unwrap());
    }
    
    #[test]
    fn test_compliance_report() {
        let mut log = TdeAuditLog::new(100);
        
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        
        log.log_encrypt(
            "user",
            "phone",
            "key-001",
            "v1",
            "admin",
            AuditResult::Success,
            "加密成功",
            "trace-001",
        ).unwrap();
        
        let report = log.generate_compliance_report(now - 100, now + 100);
        
        assert_eq!(report.encrypt_count, 1);
        assert!(report.chain_valid);
    }
}