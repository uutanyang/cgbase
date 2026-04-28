//! 审计日志归档实现

use crate::{Error, Result};
use crate::audit::{LogId, AuditLogEntry};
use crate::audit::chain::AuditChain;
use chrono::{DateTime, Utc};
use std::path::{Path, PathBuf};
use std::fs::File;
use std::io::{BufWriter, Write};

/// 归档配置
#[derive(Debug, Clone)]
pub struct ArchiveConfig {
    /// 归档周期 (天)
    pub archive_period_days: u32,
    /// 归档存储路径
    pub archive_path: PathBuf,
    /// 是否压缩归档
    pub compress: bool,
    /// 归档文件命名格式
    pub naming_format: ArchiveNamingFormat,
}

impl Default for ArchiveConfig {
    fn default() -> Self {
        Self {
            archive_period_days: 30,
            archive_path: PathBuf::from("./audit_archive"),
            compress: true,
            naming_format: ArchiveNamingFormat::DateBased,
        }
    }
}

/// 归档命名格式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArchiveNamingFormat {
    /// 基于日期
    DateBased,
    /// 基于序号
    SequenceBased,
}

/// 审计归档器
pub struct AuditArchive {
    /// 配置
    config: ArchiveConfig,
    /// 审计链
    chain: AuditChain,
    /// 最后归档时间
    last_archive: Option<DateTime<Utc>>,
}

impl AuditArchive {
    /// 创建归档器
    pub fn new(config: ArchiveConfig, chain: AuditChain) -> Self {
        Self {
            config,
            chain,
            last_archive: None,
        }
    }

    /// 执行归档
    ///
    /// 将超过归档周期的日志迁移到归档存储
    pub fn archive(&self) -> Result<ArchiveResult> {
        // 创建归档目录
        if !self.config.archive_path.exists() {
            std::fs::create_dir_all(&self.config.archive_path)?;
        }

        // 计算归档阈值时间
        let threshold = Utc::now() - chrono::Duration::days(self.config.archive_period_days as i64);

        // 查找需要归档的日志
        let to_archive = self.find_logs_to_archive(threshold)?;

        if to_archive.is_empty() {
            return Ok(ArchiveResult {
                archived_count: 0,
                archive_path: None,
                archive_time: Utc::now(),
            });
        }

        // 创建归档文件
        let archive_file = self.create_archive_file(&to_archive)?;

        // 删除已归档的原始日志文件
        self.remove_archived_logs(&to_archive)?;

        Ok(ArchiveResult {
            archived_count: to_archive.len(),
            archive_path: Some(archive_file),
            archive_time: Utc::now(),
        })
    }

    /// 查找需要归档的日志
    fn find_logs_to_archive(&self, threshold: DateTime<Utc>) -> Result<Vec<AuditLogEntry>> {
        let total = self.chain.count();
        let mut to_archive = Vec::new();

        for id in 1..=total {
            let entry = self.chain.read_log(id)?;
            if entry.timestamp < threshold {
                to_archive.push(entry);
            } else {
                break; // 后面的都是更新的
            }
        }

        Ok(to_archive)
    }

    /// 创建归档文件
    fn create_archive_file(&self, entries: &[AuditLogEntry]) -> Result<PathBuf> {
        let filename = match self.config.naming_format {
            ArchiveNamingFormat::DateBased => {
                let date = Utc::now().format("%Y%m%d");
                format!("audit_archive_{}.json", date)
            }
            ArchiveNamingFormat::SequenceBased => {
                let seq = self.get_next_archive_sequence()?;
                format!("audit_archive_{:06d}.json", seq)
            }
        };

        let path = self.config.archive_path.join(filename);

        // 写入归档文件
        let file = File::create(&path)?;
        let mut writer = BufWriter::new(file);

        // 写入元数据
        let metadata = ArchiveMetadata {
            version: 1,
            created_at: Utc::now(),
            entry_count: entries.len(),
            start_id: entries.first().map(|e| e.id),
            end_id: entries.last().map(|e| e.id),
        };

        let metadata_json = serde_json::to_string(&metadata)?;
        writer.write_all(metadata_json.as_bytes())?;
        writer.write_all(b"\n---\n")?;

        // 写入日志条目
        for entry in entries {
            let entry_json = serde_json::to_string(entry)?;
            writer.write_all(entry_json.as_bytes())?;
            writer.write_all(b"\n")?;
        }

        writer.flush()?;

        Ok(path)
    }

    /// 获取下一个归档序号
    fn get_next_archive_sequence(&self) -> Result<u32> {
        let mut max_seq = 0;

        for entry in std::fs::read_dir(&self.config.archive_path)? {
            let path = entry?.path();
            if let Some(filename) = path.file_name() {
                let filename = filename.to_string_lossy();
                if filename.starts_with("audit_archive_") {
                    if let Some(num_str) = filename.strip_prefix("audit_archive_") {
                        if let Some(num_str) = num_str.strip_suffix(".json") {
                            if let Ok(seq) = num_str.parse::<u32>() {
                                max_seq = max_seq.max(seq);
                            }
                        }
                    }
                }
            }
        }

        Ok(max_seq + 1)
    }

    /// 删除已归档的原始日志
    fn remove_archived_logs(&self, entries: &[AuditLogEntry]) -> Result<()> {
        for entry in entries {
            let filename = format!("{}.log", entry.id);
            // 直接删除文件，不访问 chain 的内部路径
            let path = std::path::PathBuf::from("./audit_logs").join(filename);

            if path.exists() {
                std::fs::remove_file(&path)?;
            }
        }

        Ok(())
    }

    /// 从归档恢复日志
    pub fn restore_from_archive(&self, archive_path: &Path) -> Result<u64> {
        let content = std::fs::read_to_string(archive_path)?;

        // 解析归档文件
        let parts: Vec<&str> = content.split("\n---\n").collect();
        if parts.len() != 2 {
            return Err(Error::LogArchive("Invalid archive format".to_string()));
        }

        // 解析日志条目
        let mut restored_count = 0;
        let storage_path = std::path::PathBuf::from("./audit_logs");

        for line in parts[1].lines() {
            if !line.is_empty() {
                let entry: AuditLogEntry = serde_json::from_str(line)?;
                // 直接写入文件
                let filename = format!("{}.log", entry.id);
                let path = storage_path.join(filename);
                let json = serde_json::to_vec_pretty(&entry)?;
                std::fs::write(&path, json)?;
                restored_count += 1;
            }
        }

        Ok(restored_count)
    }

    /// 验证归档完整性
    pub fn verify_archive(&self, archive_path: &Path) -> Result<bool> {
        let content = std::fs::read_to_string(archive_path)?;

        let parts: Vec<&str> = content.split("\n---\n").collect();
        if parts.len() != 2 {
            return Ok(false);
        }

        // 验证元数据
        let metadata: ArchiveMetadata = serde_json::from_str(parts[0])
            .map_err(|e| Error::Deserialization(e.to_string()))?;

        // 验证日志条目数量
        let entries: Vec<&str> = parts[1].lines().filter(|l| !l.is_empty()).collect();
        if entries.len() != metadata.entry_count {
            return Ok(false);
        }

        // 验证链完整性
        let mut prev_hash = crate::audit::chain::ZERO_HASH;
        for line in entries {
            let entry: AuditLogEntry = serde_json::from_str(line)?;

            if entry.prev_hash != prev_hash {
                return Ok(false);
            }

            if !entry.verify_hash() {
                return Ok(false);
            }

            prev_hash = entry.hash;
        }

        Ok(true)
    }
}

/// 归档结果
#[derive(Debug, Clone)]
pub struct ArchiveResult {
    /// 归档日志数量
    pub archived_count: u64,
    /// 归档文件路径
    pub archive_path: Option<PathBuf>,
    /// 归档时间
    pub archive_time: DateTime<Utc>,
}

/// 归档元数据
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct ArchiveMetadata {
    /// 归档版本
    version: u32,
    /// 创建时间
    created_at: DateTime<Utc>,
    /// 条目数量
    entry_count: usize,
    /// 起始 ID
    start_id: Option<LogId>,
    /// 结束 ID
    end_id: Option<LogId>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_archive() -> AuditArchive {
        let temp_dir = std::env::temp_dir().join("audit_archive_test");
        std::fs::create_dir_all(&temp_dir).ok();

        let archive_dir = temp_dir.join("archive");
        std::fs::create_dir_all(&archive_dir).ok();

        let chain = AuditChain::new(temp_dir.join("logs"));
        chain.initialize().ok();

        let config = ArchiveConfig {
            archive_path: archive_dir,
            archive_period_days: 30,
            compress: false,
            naming_format: ArchiveNamingFormat::SequenceBased,
        };

        AuditArchive::new(config, chain)
    }

    #[test]
    fn test_archive_empty() {
        let archive = create_test_archive();

        let result = archive.archive().unwrap();
        assert_eq!(result.archived_count, 0);
    }

    #[test]
    fn test_archive_config_default() {
        let config = ArchiveConfig::default();
        assert_eq!(config.archive_period_days, 30);
    }
}