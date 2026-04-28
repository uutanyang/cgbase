//! 懒解密策略实现

use crate::{Error, Result};
use crate::crypto::{Sm4, Sm4Mode};
use crate::key_rotation::{KeyId, KeyVersion};
use crate::key_rotation::engine::KeyRotationEngine;
use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use std::time::{Duration, Instant};

/// 密钥版本缓存
pub struct KeyVersionCache {
    /// 缓存的密钥版本
    versions: RwLock<HashMap<KeyId, HashMap<KeyVersion, CachedKey>>>,
    /// 缓存 TTL
    ttl: Duration,
}

/// 缓存的密钥条目
struct CachedKey {
    /// 密钥字节
    key_bytes: Vec<u8>,
    /// 缓存时间
    cached_at: Instant,
}

impl KeyVersionCache {
    /// 创建密钥版本缓存
    pub fn new(ttl_secs: u64) -> Self {
        Self {
            versions: RwLock::new(HashMap::new()),
            ttl: Duration::from_secs(ttl_secs),
        }
    }

    /// 缓存密钥
    pub fn cache(&self, key_id: &KeyId, version: KeyVersion, key_bytes: Vec<u8>) {
        let mut versions = self.versions.write();
        versions.entry(key_id.clone())
            .or_insert_with(HashMap::new)
            .insert(version, CachedKey {
                key_bytes,
                cached_at: Instant::now(),
            });
    }

    /// 获取缓存的密钥
    pub fn get(&self, key_id: &KeyId, version: KeyVersion) -> Option<Vec<u8>> {
        let versions = self.versions.read();

        versions.get(key_id)
            .and_then(|v| v.get(&version))
            .filter(|cached| cached.cached_at.elapsed() < self.ttl)
            .map(|cached| cached.key_bytes.clone())
    }

    /// 检查密钥是否缓存且有效
    pub fn is_cached(&self, key_id: &KeyId, version: KeyVersion) -> bool {
        self.get(key_id, version).is_some()
    }

    /// 清除过期缓存
    pub fn clear_expired(&self) {
        let mut versions = self.versions.write();
        for (_, version_map) in versions.iter_mut() {
            version_map.retain(|_, cached| cached.cached_at.elapsed() < self.ttl);
        }
    }

    /// 清除所有缓存
    pub fn clear_all(&self) {
        self.versions.write().clear();
    }

    /// 获取缓存大小
    pub fn size(&self) -> usize {
        self.versions.read()
            .iter()
            .map(|(_, v)| v.len())
            .sum()
    }
}

/// 懒解密器
pub struct LazyDecryptor {
    /// 密钥版本缓存
    cache: KeyVersionCache,
    /// 当前活跃版本
    active_versions: RwLock<HashMap<KeyId, KeyVersion>>,
}

impl LazyDecryptor {
    /// 创建懒解密器
    pub fn new(ttl_secs: u64) -> Self {
        Self {
            cache: KeyVersionCache::new(ttl_secs),
            active_versions: RwLock::new(HashMap::new()),
        }
    }

    /// 解密数据
    ///
    /// 如果数据使用旧版本密钥加密，按需获取密钥并解密
    pub fn decrypt(&self, key_id: &KeyId, ciphertext: &[u8], data_version: KeyVersion, engine: &KeyRotationEngine) -> Result<Vec<u8>> {
        // 检查缓存
        if let Some(key) = self.cache.get(key_id, data_version) {
            return self.decrypt_with_key(ciphertext, &key);
        }

        // 从引擎获取密钥
        let key = engine.get_key(key_id, data_version)?;

        // 缓存密钥
        self.cache.cache(key_id, data_version, key.clone());

        // 解密
        self.decrypt_with_key(ciphertext, &key)
    }

    /// 使用密钥解密
    fn decrypt_with_key(&self, ciphertext: &[u8], key: &[u8]) -> Result<Vec<u8>> {
        let sm4 = Sm4::new(key, Sm4Mode::Cbc)?;
        sm4.decrypt(ciphertext)
    }

    /// 批量懒解密
    ///
    /// 对使用不同版本密钥加密的数据批量解密
    pub fn decrypt_batch(&self, items: &[LazyDecryptItem], engine: &KeyRotationEngine) -> Result<Vec<Vec<u8>>> {
        items.iter()
            .map(|item| self.decrypt(&item.key_id, &item.ciphertext, item.data_version, engine))
            .collect()
    }

    /// 重新加密数据到当前版本
    ///
    /// 将旧版本数据重新加密到最新版本密钥
    pub fn re_encrypt(&self, key_id: &KeyId, plaintext: &[u8], engine: &KeyRotationEngine) -> Result<(KeyVersion, Vec<u8>)> {
        // 获取当前版本密钥
        let (version, key) = engine.get_current_key(key_id)?;

        // 加密
        let sm4 = Sm4::new(&key, Sm4Mode::Cbc)?;
        let ciphertext = sm4.encrypt(plaintext)?;

        Ok((version, ciphertext))
    }

    /// 设置活跃版本
    pub fn set_active_version(&self, key_id: KeyId, version: KeyVersion) {
        self.active_versions.write().insert(key_id, version);
    }

    /// 获取活跃版本
    pub fn get_active_version(&self, key_id: &KeyId) -> Option<KeyVersion> {
        self.active_versions.read().get(key_id).copied()
    }

    /// 清理缓存
    pub fn cleanup(&self) {
        self.cache.clear_expired();
    }
}

/// 懒解密请求项
#[derive(Debug, Clone)]
pub struct LazyDecryptItem {
    /// 密钥 ID
    pub key_id: KeyId,
    /// 密文数据
    pub ciphertext: Vec<u8>,
    /// 数据密钥版本
    pub data_version: KeyVersion,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_version_cache() {
        let cache = KeyVersionCache::new(3600);

        cache.cache(&"key-001".to_string(), 1, vec![0u8; 16]);

        let key = cache.get(&"key-001".to_string(), 1).unwrap();
        assert_eq!(key.len(), 16);

        assert!(cache.is_cached(&"key-001".to_string(), 1));
    }

    #[test]
    fn test_cache_expiration() {
        let cache = KeyVersionCache::new(1); // 1 秒 TTL

        cache.cache(&"key-001".to_string(), 1, vec![0u8; 16]);

        // 等待过期
        std::thread::sleep(std::time::Duration::from_secs(2));

        // 应已过期
        assert!(!cache.is_cached(&"key-001".to_string(), 1));
    }

    #[test]
    fn test_cache_size() {
        let cache = KeyVersionCache::new(3600);

        cache.cache(&"key-001".to_string(), 1, vec![0u8; 16]);
        cache.cache(&"key-001".to_string(), 2, vec![1u8; 16]);
        cache.cache(&"key-002".to_string(), 1, vec![2u8; 16]);

        assert_eq!(cache.size(), 3);
    }
}