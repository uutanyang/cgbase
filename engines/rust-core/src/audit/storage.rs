//! 审计日志存储模块

use crate::{Error, Result};
use crate::audit::{AuditLogEntry, ChainNode, ChainState, MAX_LOGS_PER_FILE, DEFAULT_ARCHIVE_PERIOD_DAYS};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::collections::VecDeque;

/// 审计存储配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditStorageConfig {
    /// 存储路径
    pub storage_path: PathBuf,
    /// 单文件最大日志数
    pub max_logs_per_file: usize,
    /// 归档周期 (天)
    pub archive_period_days: u32,
    /// 是否压缩归档
    pub compress_archive: bool,
    /// 最大存储大小 (MB)
    pub max_storage_size_mb: u64,
    /// 是否同步写入
    pub sync_write: bool,
}

impl Default for AuditStorageConfig {
    fn default() -> Self {
        Self {
            storage_path: PathBuf::from("./audit_logs"),
            max_logs_per_file: MAX_LOGS_PER_FILE,
            archive_period_days: DEFAULT_ARCHIVE_PERIOD_DAYS,
            compress_archive: true,
            max_storage_size_mb: 1024,
            sync_write: true,
        }
    }
}

impl AuditStorageConfig {
    /// 创建配置
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            storage_path: path.into(),
            ..Default::default()
        }
    }

    /// 设置单文件最大日志数
    pub fn with_max_logs(mut self, max: usize) -> Self {
        self.max_logs_per_file = max;
        self
    }

    /// 设置归档周期
    pub fn with_archive_period(mut self, days: u32) -> Self {
        self.archive_period_days = days;
        self
    }
}

/// 审计存储
pub struct AuditStorage {
    /// 配置
    config: AuditStorageConfig,
    /// 当前写入文件
    current_file: RwLock<Option<PathBuf>>,
    /// 内存缓冲区
    buffer: RwLock<VecDeque<ChainNode>>,
    /// 缓冲区大小
    buffer_size: usize,
    /// 链状态
    chain_state: RwLock<ChainState>,
}

impl AuditStorage {
    /// 创建审计存储
    pub fn new(config: AuditStorageConfig) -> Self {
        Self {
            config,
            current_file: RwLock::new(None),
            buffer: RwLock::new(VecDeque::new()),
            buffer_size: 1000,
            chain_state: RwLock::new(ChainState::default()),
        }
    }

    /// 初始化存储
    pub fn initialize(&self) -> Result<()> {
        // 创建存储目录
        if !self.config.storage_path.exists() {
            std::fs::create_dir_all(&self.config.storage_path)
                .map_err(|e| Error::LogArchive(e.to_string()))?;
        }

        // 查找或创建当前文件
        self.find_or_create_current_file()?;

        // 加载链状态
        self.load_chain_state()?;

        Ok(())
    }

    /// 查找或创建当前文件
    fn find_or_create_current_file(&self) -> Result<()> {
        let mut current = self.current_file.write();

        // 查找最新文件
        let files = self.list_log_files()?;
        if let Some(latest) = files.last() {
            *current = Some(latest.clone());
        } else {
            // 创建新文件
            let filename = self.generate_filename();
            let path = self.config.storage_path.join(filename);
            *current = Some(path);
        }

        Ok(())
    }

    /// 生成日志文件名
    fn generate_filename(&self) -> String {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        format!("audit_{}.log", timestamp)
    }

    /// 列出所有日志文件
    fn list_log_files(&self) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();

        if self.config.storage_path.exists() {
            for entry in std::fs::read_dir(&self.config.storage_path)
                .map_err(|e| Error::LogArchive(e.to_string()))?
            {
                let entry = entry.map_err(|e| Error::LogArchive(e.to_string()))?;
                let path = entry.path();
                if path.extension().map(|e| e == "log").unwrap_or(false) {
                    files.push(path);
                }
            }
        }

        files.sort();
        Ok(files)
    }

    /// 写入节点
    pub fn write_node(&self, node: &ChainNode) -> Result<()> {
        // 添加到缓冲区
        self.buffer.write().push_back(node.clone());

        // 如果缓冲区满，刷新到磁盘
        if self.buffer.read().len() >= self.buffer_size {
            self.flush()?;
        }

        // 更新链状态
        self.update_chain_state(node)?;

        Ok(())
    }

    /// 批量写入
    pub fn write_batch(&self, nodes: &[ChainNode]) -> Result<()> {
        for node in nodes {
            self.write_node(node)?;
        }
        Ok(())
    }

    /// 刷新缓冲区到磁盘
    pub fn flush(&self) -> Result<()> {
        let buffer = self.buffer.write();
        if buffer.is_empty() {
            return Ok(());
        }

        let current_file = self.current_file.read();
        let file_path = current_file.as_ref()
            .ok_or_else(|| Error::LogArchive("No current file".to_string()))?;

        // 写入文件
        let mut file_content = String::new();
        for node in buffer.iter() {
            let json = serde_json::to_string(node)
                .map_err(|e| Error::Serialization(e.to_string()))?;
            file_content.push_str(&json);
            file_content.push('\n');
        }

        std::fs::write(file_path, file_content)
            .map_err(|e| Error::LogArchive(e.to_string()))?;

        buffer.clear();

        // 检查是否需要创建新文件
        self.check_file_rotation()?;

        Ok(())
    }

    /// 检查文件轮换
    fn check_file_rotation(&self) -> Result<()> {
        let current = self.current_file.read();
        if let Some(path) = current.as_ref() {
            // 获取文件行数 (简化实现)
            if path.exists() {
                let content = std::fs::read_to_string(path)
                    .map_err(|e| Error::LogArchive(e.to_string()))?;
                let line_count = content.lines().count();

                if line_count >= self.config.max_logs_per_file {
                    // 创建新文件
                    drop(current);
                    let mut current = self.current_file.write();
                    let filename = self.generate_filename();
                    *current = Some(self.config.storage_path.join(filename));
                }
            }
        }

        Ok(())
    }

    /// 更新链状态
    fn update_chain_state(&self, node: &ChainNode) -> Result<()> {
        let mut state = self.chain_state.write();
        state.current_sequence = node.sequence;
        state.last_hash = node.hash;
        state.total_nodes += 1;
        state.last_updated_at = node.timestamp;
    }

    /// 加载链状态
    fn load_chain_state(&self) -> Result<()> {
        let state_path = self.config.storage_path.join("chain_state.json");

        if state_path.exists() {
            let content = std::fs::read_to_string(&state_path)
                .map_err(|e| Error::LogArchive(e.to_string()))?;
            let state: ChainState = serde_json::from_str(&content)
                .map_err(|e| Error::Deserialization(e.to_string()))?;
            *self.chain_state.write() = state;
        }

        Ok(())
    }

    /// 保存链状态
    pub fn save_chain_state(&self) -> Result<()> {
        let state_path = self.config.storage_path.join("chain_state.json");
        let state = self.chain_state.read();

        let content = serde_json::to_string(&state)
            .map_err(|e| Error::Serialization(e.to_string()))?;

        std::fs::write(&state_path, content)
            .map_err(|e| Error::LogArchive(e.to_string()))?;

        Ok(())
    }

    /// 获取链状态
    pub fn chain_state(&self) -> ChainState {
        self.chain_state.read().clone()
    }

    /// 归档日志
    pub fn archive(&self) -> Result<PathBuf> {
        // 刷新缓冲区
        self.flush()?;

        // 获取归档文件列表
        let files = self.list_log_files()?;
        let archive_files: Vec<PathBuf> = files.iter()
            .filter(|f| {
                // 根据时间判断是否需要归档
                let filename = f.file_name().unwrap().to_string_lossy();
                if let Some(timestamp_str) = filename.strip_prefix("audit_").and_then(|s| s.strip_suffix(".log")) {
                    if let Ok(timestamp) = timestamp_str.parse::<u64>() {
                        let now = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_secs();
                        let age_days = (now - timestamp) / 86400;
                        return age_days >= self.config.archive_period_days as u64;
                    }
                }
                false
            })
            .cloned()
            .collect();

        // 创建归档目录
        let archive_dir = self.config.storage_path.join("archive");
        if !archive_dir.exists() {
            std::fs::create_dir_all(&archive_dir)
                .map_err(|e| Error::LogArchive(e.to_string()))?;
        }

        // 移动文件到归档目录
        let archive_name = format!("archive_{}.tar.gz", std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs());

        let archive_path = archive_dir.join(&archive_name);

        // 简化实现: 仅移动文件
        for file in archive_files {
            let dest = archive_dir.join(file.file_name().unwrap());
            std::fs::rename(&file, &dest)
                .map_err(|e| Error::LogArchive(e.to_string()))?;
        }

        Ok(archive_path)
    }

    /// 读取节点
    pub fn read_nodes(&self, start_seq: u64, count: usize) -> Result<Vec<ChainNode>> {
        let files = self.list_log_files()?;
        let mut nodes = Vec::new();

        for file in files {
            let content = std::fs::read_to_string(&file)
                .map_err(|e| Error::LogArchive(e.to_string()))?;

            for line in content.lines() {
                if let Ok(node) = serde_json::from_str::<ChainNode>(line) {
                    if node.sequence >= start_seq {
                        nodes.push(node);
                        if nodes.len() >= count {
                            return Ok(nodes);
                        }
                    }
                }
            }
        }

        Ok(nodes)
    }

    /// 搜索日志
    pub fn search(&self, query: AuditSearchQuery) -> Result<Vec<ChainNode>> {
        let files = self.list_log_files()?;
        let mut results = Vec::new();

        for file in files {
            let content = std::fs::read_to_string(&file)
                .map_err(|e| Error::LogArchive(e.to_string()))?;

            for line in content.lines() {
                if let Ok(node) = serde_json::from_str::<ChainNode>(line) {
                    if self.matches_query(&node, &query) {
                        results.push(node);
                        if results.len() >= query.limit.unwrap_or(1000) {
                            return Ok(results);
                        }
                    }
                }
            }
        }

        Ok(results)
    }

    /// 匹配查询条件
    fn matches_query(&self, node: &ChainNode, query: &AuditSearchQuery) -> bool {
        if let Some(level) = query.level {
            if node.entry.level != level {
                return false;
            }
        }

        if let Some(module) = &query.module {
            if node.entry.module != *module {
                return false;
            }
        }

        if let Some(operator) = &query.operator {
            if node.entry.operator.as_deref() != Some(operator.as_str()) {
                return false;
            }
        }

        if let Some(start_time) = query.start_time {
            if node.timestamp < start_time {
                return false;
            }
        }

        if let Some(end_time) = query.end_time {
            if node.timestamp > end_time {
                return false;
            }
        }

        true
    }

    /// 获取存储统计
    pub fn stats(&self) -> StorageStats {
        let files = self.list_log_files().unwrap_or_default();
        let buffer = self.buffer.read();

        let total_size: u64 = files.iter()
            .filter_map(|f| f.metadata().ok())
            .map(|m| m.len())
            .sum();

        StorageStats {
            file_count: files.len(),
            buffer_count: buffer.len(),
            total_size_bytes: total_size,
            total_nodes: self.chain_state.read().total_nodes,
        }
    }

    /// 清理存储
    pub fn cleanup(&self) -> Result<()> {
        self.flush()?;
        self.save_chain_state()?;
        Ok(())
    }

    /// 获取配置
    pub fn config(&self) -> &AuditStorageConfig {
        &self.config
    }
}

/// 审计搜索查询
#[derive(Debug, Clone, Default)]
pub struct AuditSearchQuery {
    /// 审计级别
    pub level: Option<crate::audit::AuditLevel>,
    /// 模块
    pub module: Option<String>,
    /// 操作者
    pub operator: Option<String>,
    /// 开始时间
    pub start_time: Option<u64>,
    /// 结束时间
    pub end_time: Option<u64>,
    /// 限制数量
    pub limit: Option<usize>,
}

impl AuditSearchQuery {
    /// 创建查询
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置级别
    pub fn with_level(mut self, level: crate::audit::AuditLevel) -> Self {
        self.level = Some(level);
        self
    }

    /// 设置模块
    pub fn with_module(mut self, module: impl Into<String>) -> Self {
        self.module = Some(module.into());
        self
    }

    /// 设置时间范围
    pub fn with_time_range(mut self, start: u64, end: u64) -> Self {
        self.start_time = Some(start);
        self.end_time = Some(end);
        self
    }

    /// 设置限制
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.limit = Some(limit);
        self
    }
}

/// 存储统计
#[derive(Debug, Clone)]
pub struct StorageStats {
    /// 文件数量
    pub file_count: usize,
    /// 缓冲区数量
    pub buffer_count: usize,
    /// 总大小 (字节)
    pub total_size_bytes: u64,
    /// 总节点数
    pub total_nodes: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_storage_config() {
        let config = AuditStorageConfig::new("./test_logs")
            .with_max_logs(1000)
            .with_archive_period(7);

        assert_eq!(config.max_logs_per_file, 1000);
        assert_eq!(config.archive_period_days, 7);
    }

    #[test]
    fn test_search_query() {
        let query = AuditSearchQuery::new()
            .with_level(AuditLevel::Warning)
            .with_module("auth")
            .with_limit(100);

        assert_eq!(query.level, Some(AuditLevel::Warning));
        assert_eq!(query.module, Some("auth".to_string()));
        assert_eq!(query.limit, Some(100));
    }
}