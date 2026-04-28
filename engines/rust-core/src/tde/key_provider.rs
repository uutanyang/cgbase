//! 密钥提供者模块
//!
//! 定义密钥提供者接口，支持 KMS、HSM、本地密钥等多种来源。

use crate::error::{Error, Result};
use crate::crypto::{Sm4, Sm4Key, Sm4Mode};
use serde::{Deserialize, Serialize};
use std::fmt;
use zeroize::{Zeroize, ZeroizeOnDrop};
use std::collections::HashMap;
use std::sync::Arc;

/// 密钥 ID
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct KeyId(String);

impl KeyId {
    /// 创建密钥 ID
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
    
    /// 获取 ID 字符串
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for KeyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// 密钥版本
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyVersion {
    /// 版本号
    version: String,
    
    /// 创建时间
    created_at: i64,
    
    /// 是否为当前版本
    is_current: bool,
}

impl KeyVersion {
    /// 创建新版本
    pub fn new(version: impl Into<String>, created_at: i64, is_current: bool) -> Self {
        Self {
            version: version.into(),
            created_at,
            is_current,
        }
    }
    
    /// 获取版本号
    pub fn version(&self) -> &str {
        &self.version
    }
    
    /// 获取创建时间
    pub fn created_at(&self) -> i64 {
        self.created_at
    }
    
    /// 是否为当前版本
    pub fn is_current(&self) -> bool {
        self.is_current
    }
    
    /// 设置为当前版本
    pub fn set_current(&mut self, is_current: bool) {
        self.is_current = is_current;
    }
}

/// 加密密钥（带版本信息）
#[derive(Clone, ZeroizeOnDrop)]
pub struct EncryptedKey {
    /// 密钥数据
    key: Sm4Key,
    
    /// 密钥 ID
    key_id: KeyId,
    
    /// 密钥版本
    version: KeyVersion,
}

impl EncryptedKey {
    /// 创建加密密钥
    pub fn new(key: Sm4Key, key_id: KeyId, version: KeyVersion) -> Self {
        Self { key, key_id, version }
    }
    
    /// 获取密钥
    pub fn key(&self) -> &Sm4Key {
        &self.key
    }
    
    /// 获取密钥 ID
    pub fn key_id(&self) -> &KeyId {
        &self.key_id
    }
    
    /// 获取版本
    pub fn version(&self) -> &KeyVersion {
        &self.version
    }
}

impl fmt::Debug for EncryptedKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EncryptedKey")
            .field("key_id", &self.key_id)
            .field("version", &self.version.version())
            .field("key", &"<redacted>")
            .finish()
    }
}

/// 密钥提供者接口
pub trait KeyProvider: Send + Sync {
    /// 获取当前密钥
    fn get_current_key(&self, key_id: &KeyId) -> Result<EncryptedKey>;
    
    /// 获取指定版本的密钥
    fn get_key(&self, key_id: &KeyId, version: &str) -> Result<EncryptedKey>;
    
    /// 创建新密钥
    fn create_key(&self, key_id: &KeyId) -> Result<EncryptedKey>;
    
    /// 轮换密钥
    fn rotate_key(&self, key_id: &KeyId) -> Result<KeyVersion>;
    
    /// 获取密钥版本列表
    fn get_key_versions(&self, key_id: &KeyId) -> Result<Vec<KeyVersion>>;
    
    /// 删除密钥（软删除）
    fn delete_key(&self, key_id: &KeyId) -> Result<()>;
    
    /// 检查密钥是否存在
    fn key_exists(&self, key_id: &KeyId) -> bool;
}

/// 本地密钥提供者（用于测试或低敏感数据）
pub struct LocalKeyProvider {
    /// 密钥存储
    keys: HashMap<String, HashMap<String, EncryptedKey>>,
    
    /// 当前版本映射
    current_versions: HashMap<String, String>,
}

impl LocalKeyProvider {
    /// 创建本地密钥提供者
    pub fn new() -> Self {
        Self {
            keys: HashMap::new(),
            current_versions: HashMap::new(),
        }
    }
    
    /// 生成新密钥
    fn generate_key(&self) -> Sm4Key {
        Sm4Key::generate()
    }
}

impl Default for LocalKeyProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl KeyProvider for LocalKeyProvider {
    fn get_current_key(&self, key_id: &KeyId) -> Result<EncryptedKey> {
        let current_version = self.current_versions.get(key_id.as_str())
            .ok_or_else(|| Error::KeyVersionNotFound(key_id.to_string()))?;
        
        self.get_key(key_id, current_version)
    }
    
    fn get_key(&self, key_id: &KeyId, version: &str) -> Result<EncryptedKey> {
        let key_versions = self.keys.get(key_id.as_str())
            .ok_or_else(|| Error::KeyVersionNotFound(key_id.to_string()))?;
        
        let key = key_versions.get(version)
            .ok_or_else(|| Error::KeyVersionNotFound(format!("{}.{}", key_id, version)))?;
        
        Ok(key.clone())
    }
    
    fn create_key(&self, key_id: &KeyId) -> Result<EncryptedKey> {
        // 本地密钥提供者不支持自动创建
        Err(Error::Key("本地密钥提供者不支持自动创建密钥".into()))
    }
    
    fn rotate_key(&self, key_id: &KeyId) -> Result<KeyVersion> {
        // 本地密钥提供者不支持自动轮换
        Err(Error::Key("本地密钥提供者不支持自动轮换密钥".into()))
    }
    
    fn get_key_versions(&self, key_id: &KeyId) -> Result<Vec<KeyVersion>> {
        let key_versions = self.keys.get(key_id.as_str())
            .ok_or_else(|| Error::KeyVersionNotFound(key_id.to_string()))?;
        
        Ok(key_versions.values().map(|k| k.version().clone()).collect())
    }
    
    fn delete_key(&self, key_id: &KeyId) -> Result<()> {
        // 本地密钥提供者不支持删除
        Err(Error::Key("本地密钥提供者不支持删除密钥".into()))
    }
    
    fn key_exists(&self, key_id: &KeyId) -> bool {
        self.keys.contains_key(key_id.as_str())
    }
}

/// 密钥缓存
pub struct KeyCache {
    /// 缓存的密钥
    cache: HashMap<String, HashMap<String, CachedKey>>,
    
    /// 缓存过期时间（秒）
    ttl: u64,
    
    /// 最大缓存大小
    max_size: usize,
}

/// 缓存的密钥
struct CachedKey {
    key: EncryptedKey,
    cached_at: i64,
}

impl KeyCache {
    /// 创建密钥缓存
    pub fn new(ttl: u64, max_size: usize) -> Self {
        Self {
            cache: HashMap::new(),
            ttl,
            max_size,
        }
    }
    
    /// 获取缓存的密钥
    pub fn get(&self, key_id: &KeyId, version: &str) -> Option<&EncryptedKey> {
        let key_versions = self.cache.get(key_id.as_str())?;
        let cached = key_versions.get(version)?;
        
        // 检查是否过期
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        
        if now - cached.cached_at > self.ttl as i64 {
            return None;
        }
        
        Some(&cached.key)
    }
    
    /// 缓存密钥
    pub fn put(&mut self, key: EncryptedKey) {
        let key_id = key.key_id().as_str();
        let version = key.version().version();
        
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        
        let cached = CachedKey {
            key,
            cached_at: now,
        };
        
        // 获取或创建版本映射
        let key_versions = self.cache.entry(key_id.to_string())
            .or_insert_with(HashMap::new);
        
        // 添加缓存
        key_versions.insert(version.to_string(), cached);
        
        // 检查缓存大小
        if self.cache.len() > self.max_size {
            // 清理最老的缓存（简化实现）
            self.evict_oldest();
        }
    }
    
    /// 清理最老的缓存
    fn evict_oldest(&mut self) {
        let mut oldest_key_id = None;
        let mut oldest_time = i64::MAX;
        
        for (key_id, versions) in &self.cache {
            for cached in versions.values() {
                if cached.cached_at < oldest_time {
                    oldest_time = cached.cached_at;
                    oldest_key_id = Some(key_id.clone());
                }
            }
        }
        
        if let Some(key_id) = oldest_key_id {
            self.cache.remove(&key_id);
        }
    }
    
    /// 清空缓存
    pub fn clear(&mut self) {
        self.cache.clear();
    }
    
    /// 获取缓存大小
    pub fn size(&self) -> usize {
        self.cache.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_key_id() {
        let id = KeyId::new("test-key");
        assert_eq!(id.as_str(), "test-key");
        assert_eq!(id.to_string(), "test-key");
    }
    
    #[test]
    fn test_key_version() {
        let version = KeyVersion::new("v1", 0, true);
        assert_eq!(version.version(), "v1");
        assert!(version.is_current());
    }
    
    #[test]
    fn test_key_cache() {
        let mut cache = KeyCache::new(60, 10);
        
        let key = Sm4Key::generate();
        let key_id = KeyId::new("test");
        let version = KeyVersion::new("v1", 0, true);
        let encrypted_key = EncryptedKey::new(key, key_id, version);
        
        cache.put(encrypted_key);
        
        assert!(cache.get(&KeyId::new("test"), "v1").is_some());
        assert_eq!(cache.size(), 1);
        
        cache.clear();
        assert_eq!(cache.size(), 0);
    }
}