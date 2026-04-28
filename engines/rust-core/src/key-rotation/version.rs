//! 密钥版本管理模块

use crate::{Error, Result};
use crate::crypto::SM4_KEY_SIZE;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;
use zeroize::{Zeroize, ZeroizeOnDrop};

/// 密钥版本信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyVersion {
    /// 版本号
    pub version: u32,
    /// 创建时间 (Unix timestamp)
    pub created_at: u64,
    /// 状态
    pub status: KeyVersionStatus,
}

impl KeyVersion {
    /// 创建版本信息
    pub fn new(version: u32) -> Self {
        Self {
            version,
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            status: KeyVersionStatus::Active,
        }
    }

    /// 获取年龄 (天数)
    pub fn age_days(&self) -> u32 {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        ((now - self.created_at) / 86400) as u32
    }

    /// 标记为已弃用
    pub fn deprecate(&mut self) {
        self.status = KeyVersionStatus::Deprecated;
    }
}

/// 密钥版本状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum KeyVersionStatus {
    /// 活跃 (当前使用)
    Active,
    /// 已弃用 (可用于解密历史数据)
    Deprecated,
    /// 已删除
    Deleted,
}

/// 版本化密钥 (包含实际密钥数据)
#[derive(Clone, ZeroizeOnDrop)]
pub struct VersionedKey {
    /// 密钥数据
    key: [u8; SM4_KEY_SIZE],
    /// 版本信息
    version_info: KeyVersion,
}

impl VersionedKey {
    /// 创建版本化密钥
    pub fn new(key: [u8; SM4_KEY_SIZE], version: u32) -> Self {
        Self {
            key,
            version_info: KeyVersion::new(version),
        }
    }

    /// 获取密钥
    pub fn key(&self) -> &[u8] {
        &self.key
    }

    /// 获取版本信息
    pub fn version_info(&self) -> &KeyVersion {
        &self.version_info
    }

    /// 获取版本号
    pub fn version(&self) -> u32 {
        self.version_info.version
    }
}

/// 密钥版本管理器
pub struct KeyVersionManager {
    /// 密钥版本表: key_id -> versions
    versions: RwLock<HashMap<String, Vec<VersionedKey>>>,
    /// 当前版本表: key_id -> current_version
    current_versions: RwLock<HashMap<String, u32>>,
}

impl KeyVersionManager {
    /// 创建版本管理器
    pub fn new() -> Self {
        Self {
            versions: RwLock::new(HashMap::new()),
            current_versions: RwLock::new(HashMap::new()),
        }
    }

    /// 添加新版本密钥
    pub fn add_version(&self, key_id: &str, version: u32, key: [u8; SM4_KEY_SIZE]) -> Result<()> {
        let mut versions = self.versions.write();
        let mut current = self.current_versions.write();

        let versioned_key = VersionedKey::new(key, version);

        // 检查版本是否已存在
        let key_versions = versions.entry(key_id.to_string()).or_insert_with(Vec::new);
        if key_versions.iter().any(|v| v.version() == version) {
            return Err(Error::InvalidKeyVersion(version));
        }

        // 添加新版本
        key_versions.push(versioned_key);

        // 更新当前版本
        current.insert(key_id.to_string(), version);

        Ok(())
    }

    /// 获取下一个版本号
    pub fn next_version(&self, key_id: &str) -> u32 {
        let versions = self.versions.read();
        versions.get(key_id)
            .and_then(|v| v.iter().map(|k| k.version()).max())
            .map(|max| max + 1)
            .unwrap_or(1)
    }

    /// 获取当前版本号
    pub fn get_current_version(&self, key_id: &str) -> Result<u32> {
        let current = self.current_versions.read();
        current.get(key_id)
            .copied()
            .ok_or_else(|| Error::KeyRetrieval(format!("No current version for key {}", key_id)))
    }

    /// 设置当前版本号
    pub fn set_current_version(&self, key_id: &str, version: u32) -> Result<()> {
        // 验证版本存在
        if !self.has_version(key_id, version) {
            return Err(Error::InvalidKeyVersion(version));
        }

        self.current_versions.write().insert(key_id.to_string(), version);
        Ok(())
    }

    /// 获取指定版本密钥
    pub fn get_key(&self, key_id: &str, version: u32) -> Result<[u8; SM4_KEY_SIZE]> {
        let versions = self.versions.read();
        versions.get(key_id)
            .and_then(|v| v.iter().find(|k| k.version() == version))
            .map(|k| k.key.clone())
            .ok_or_else(|| Error::InvalidKeyVersion(version))
    }

    /// 获取当前版本密钥
    pub fn get_current_key(&self, key_id: &str) -> Result<(u32, [u8; SM4_KEY_SIZE])> {
        let version = self.get_current_version(key_id)?;
        let key = self.get_key(key_id, version)?;
        Ok((version, key))
    }

    /// 检查版本是否存在
    pub fn has_version(&self, key_id: &str, version: u32) -> bool {
        let versions = self.versions.read();
        versions.get(key_id)
            .map(|v| v.iter().any(|k| k.version() == version))
            .unwrap_or(false)
    }

    /// 获取版本数量
    pub fn version_count(&self, key_id: &str) -> u32 {
        let versions = self.versions.read();
        versions.get(key_id)
            .map(|v| v.len() as u32)
            .unwrap_or(0)
    }

    /// 获取最旧版本号
    pub fn get_oldest_version(&self, key_id: &str) -> Result<u32> {
        let versions = self.versions.read();
        versions.get(key_id)
            .and_then(|v| v.iter().map(|k| k.version()).min())
            .ok_or_else(|| Error::KeyRetrieval(format!("No versions for key {}", key_id)))
    }

    /// 获取所有版本信息
    pub fn get_all_versions(&self, key_id: &str) -> Result<Vec<KeyVersion>> {
        let versions = self.versions.read();
        versions.get(key_id)
            .map(|v| v.iter().map(|k| k.version_info.clone()).collect())
            .ok_or_else(|| Error::KeyRetrieval(format!("No versions for key {}", key_id)))
    }

    /// 移除指定版本
    pub fn remove_version(&self, key_id: &str, version: u32) -> Result<()> {
        let mut versions = self.versions.write();

        if let Some(key_versions) = versions.get_mut(key_id) {
            let pos = key_versions.iter().position(|k| k.version() == version);
            if let Some(idx) = pos {
                key_versions.remove(idx);
                return Ok(());
            }
        }

        Err(Error::InvalidKeyVersion(version))
    }

    /// 弃用指定版本 (标记为 Deprecated，保留用于懒解密)
    pub fn deprecate_version(&self, key_id: &str, version: u32) -> Result<()> {
        let mut versions = self.versions.write();

        if let Some(key_versions) = versions.get_mut(key_id) {
            if let Some(vk) = key_versions.iter_mut().find(|k| k.version() == version) {
                vk.version_info.deprecate();
                return Ok(());
            }
        }

        Err(Error::InvalidKeyVersion(version))
    }

    /// 获取活跃版本列表
    pub fn get_active_versions(&self, key_id: &str) -> Result<Vec<KeyVersion>> {
        let versions = self.versions.read();
        versions.get(key_id)
            .map(|v| v.iter()
                .filter(|k| k.version_info.status == KeyVersionStatus::Active)
                .map(|k| k.version_info.clone())
                .collect())
            .ok_or_else(|| Error::KeyRetrieval(format!("No versions for key {}", key_id)))
    }

    /// 获取弃用版本列表 (用于懒解密)
    pub fn get_deprecated_versions(&self, key_id: &str) -> Result<Vec<KeyVersion>> {
        let versions = self.versions.read();
        versions.get(key_id)
            .map(|v| v.iter()
                .filter(|k| k.version_info.status == KeyVersionStatus::Deprecated)
                .map(|k| k.version_info.clone())
                .collect())
            .ok_or_else(|| Error::KeyRetrieval(format!("No versions for key {}", key_id)))
    }

    /// 清除所有版本
    pub fn clear(&self) {
        let mut versions = self.versions.write();
        let mut current = self.current_versions.write();

        // 安全清除密钥
        for (_, mut key_versions) in versions.drain() {
            for mut key in key_versions {
                key.key.zeroize();
            }
        }
        current.clear();
    }

    /// 获取管理的密钥数量
    pub fn key_count(&self) -> usize {
        self.versions.read().len()
    }

    /// 获取总版本数量
    pub fn total_version_count(&self) -> usize {
        self.versions.read().values().map(|v| v.len()).sum()
    }
}

impl Default for KeyVersionManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_version() {
        let version = KeyVersion::new(1);
        assert_eq!(version.version, 1);
        assert_eq!(version.status, KeyVersionStatus::Active);
    }

    #[test]
    fn test_version_manager_add() {
        let manager = KeyVersionManager::new();
        
        manager.add_version("key_001", 1, [1u8; 16]).unwrap();
        
        assert!(manager.has_version("key_001", 1));
        assert_eq!(manager.version_count("key_001"), 1);
        assert_eq!(manager.get_current_version("key_001").unwrap(), 1);
    }

    #[test]
    fn test_version_manager_multiple() {
        let manager = KeyVersionManager::new();
        
        manager.add_version("key_001", 1, [1u8; 16]).unwrap();
        manager.add_version("key_001", 2, [2u8; 16]).unwrap();
        manager.add_version("key_001", 3, [3u8; 16]).unwrap();

        assert_eq!(manager.version_count("key_001"), 3);
        assert_eq!(manager.get_current_version("key_001").unwrap(), 3);
        assert_eq!(manager.get_oldest_version("key_001").unwrap(), 1);
    }

    #[test]
    fn test_version_manager_get_key() {
        let manager = KeyVersionManager::new();
        
        manager.add_version("key_001", 1, [1u8; 16]).unwrap();
        
        let key = manager.get_key("key_001", 1).unwrap();
        assert_eq!(key, [1u8; 16]);
    }

    #[test]
    fn test_version_manager_remove() {
        let manager = KeyVersionManager::new();
        
        manager.add_version("key_001", 1, [1u8; 16]).unwrap();
        manager.add_version("key_001", 2, [2u8; 16]).unwrap();
        
        manager.remove_version("key_001", 1).unwrap();
        
        assert!(!manager.has_version("key_001", 1));
        assert_eq!(manager.version_count("key_001"), 1);
    }

    #[test]
    fn test_version_manager_deprecate() {
        let manager = KeyVersionManager::new();
        
        manager.add_version("key_001", 1, [1u8; 16]).unwrap();
        manager.add_version("key_001", 2, [2u8; 16]).unwrap();

        manager.deprecate_version("key_001", 1).unwrap();
        
        let deprecated = manager.get_deprecated_versions("key_001").unwrap();
        assert_eq!(deprecated.len(), 1);
        assert_eq!(deprecated[0].version, 1);
    }

    #[test]
    fn test_next_version() {
        let manager = KeyVersionManager::new();
        
        assert_eq!(manager.next_version("key_001"), 1);
        
        manager.add_version("key_001", 1, [1u8; 16]).unwrap();
        assert_eq!(manager.next_version("key_001"), 2);
        
        manager.add_version("key_001", 2, [2u8; 16]).unwrap();
        assert_eq!(manager.next_version("key_001"), 3);
    }
}