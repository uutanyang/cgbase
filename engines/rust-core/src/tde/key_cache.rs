//! 密钥缓存模块

use crate::crypto::SM4_KEY_SIZE;
use parking_lot::RwLock;
use std::collections::HashMap;
use std::time::{Duration, Instant};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// 缓存的密钥
#[derive(Clone, ZeroizeOnDrop)]
pub struct CachedKey {
    /// 密钥数据
    pub key: [u8; SM4_KEY_SIZE],
    /// 密钥版本
    pub version: u32,
    /// 密钥 ID
    pub key_id: String,
    /// 缓存时间
    cached_at: Instant,
}

impl CachedKey {
    /// 创建缓存的密钥
    pub fn new(key: [u8; SM4_KEY_SIZE], version: u32, key_id: String) -> Self {
        Self {
            key,
            version,
            key_id,
            cached_at: Instant::now(),
        }
    }

    /// 检查是否过期
    pub fn is_expired(&self, ttl: Duration) -> bool {
        self.cached_at.elapsed() > ttl
    }

    /// 获取缓存时间
    pub fn cached_at(&self) -> Instant {
        self.cached_at
    }
}

/// 密钥缓存
pub struct KeyCache {
    /// 缓存存储
    cache: RwLock<HashMap<String, CachedKey>>,
    /// TTL 时长
    ttl: Duration,
    /// 最大缓存数量
    max_size: usize,
}

impl KeyCache {
    /// 创建密钥缓存
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
            ttl: Duration::from_secs(3600),  // 默认 1 小时
            max_size: 100,
        }
    }

    /// 创建带配置的密钥缓存
    pub fn with_config(ttl_seconds: u64, max_size: usize) -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
            ttl: Duration::from_secs(ttl_seconds),
            max_size,
        }
    }

    /// 插入密钥到缓存
    pub fn insert(&self, key: String, cached_key: CachedKey) {
        let mut cache = self.cache.write();
        
        // 如果超出最大大小，移除最旧的条目
        if cache.len() >= self.max_size {
            self.evict_oldest(&mut cache);
        }
        
        cache.insert(key, cached_key);
    }

    /// 从缓存获取密钥
    pub fn get(&self, key: &str) -> Option<CachedKey> {
        let cache = self.cache.read();
        cache.get(key).and_then(|cached| {
            if cached.is_expired(self.ttl) {
                None
            } else {
                Some(cached.clone())
            }
        })
    }

    /// 移除缓存条目
    pub fn remove(&self, key: &str) {
        self.cache.write().remove(key);
    }

    /// 清除所有缓存
    pub fn clear(&self) {
        let mut cache = self.cache.write();
        // 安全清除所有密钥
        for (_, mut cached) in cache.drain() {
            cached.key.zeroize();
        }
    }

    /// 检查缓存是否包含密钥
    pub fn contains(&self, key: &str) -> bool {
        self.cache.read().contains_key(key)
    }

    /// 获取缓存大小
    pub fn size(&self) -> usize {
        self.cache.read().len()
    }

    /// 清理过期条目
    pub fn cleanup_expired(&self) {
        let mut cache = self.cache.write();
        let expired_keys: Vec<String> = cache
            .iter()
            .filter(|(_, v)| v.is_expired(self.ttl))
            .map(|(k, _)| k.clone())
            .collect();

        for key in expired_keys {
            if let Some(mut cached) = cache.remove(&key) {
                cached.key.zeroize();
            }
        }
    }

    /// 移除最旧条目
    fn evict_oldest(&self, cache: &mut HashMap<String, CachedKey>) {
        if let Some((oldest_key, _)) = cache
            .iter()
            .min_by_key(|(_, v)| v.cached_at)
        {
            let key_to_remove = oldest_key.clone();
            if let Some(mut cached) = cache.remove(&key_to_remove) {
                cached.key.zeroize();
            }
        }
    }

    /// 设置 TTL
    pub fn set_ttl(&mut self, ttl: Duration) {
        self.ttl = ttl;
    }

    /// 设置最大大小
    pub fn set_max_size(&mut self, max_size: usize) {
        self.max_size = max_size;
    }

    /// 获取统计信息
    pub fn stats(&self) -> CacheStats {
        let cache = self.cache.read();
        let total = cache.len();
        let expired = cache.iter().filter(|(_, v)| v.is_expired(self.ttl)).count();
        
        CacheStats {
            total_entries: total,
            expired_entries: expired,
            active_entries: total - expired,
            max_size: self.max_size,
            ttl_seconds: self.ttl.as_secs(),
        }
    }
}

impl Default for KeyCache {
    fn default() -> Self {
        Self::new()
    }
}

/// 缓存统计信息
#[derive(Debug, Clone)]
pub struct CacheStats {
    /// 总条目数
    pub total_entries: usize,
    /// 过期条目数
    pub expired_entries: usize,
    /// 活跃条目数
    pub active_entries: usize,
    /// 最大大小
    pub max_size: usize,
    /// TTL (秒)
    pub ttl_seconds: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_cache_basic() {
        let cache = KeyCache::new();
        
        let key = CachedKey::new([1u8; 16], 1, "key_001");
        cache.insert("test:1".to_string(), key);
        
        assert!(cache.contains("test:1"));
        assert_eq!(cache.size(), 1);
        
        let retrieved = cache.get("test:1").unwrap();
        assert_eq!(retrieved.key, [1u8; 16]);
    }

    #[test]
    fn test_key_cache_remove() {
        let cache = KeyCache::new();
        
        let key = CachedKey::new([1u8; 16], 1, "key_001");
        cache.insert("test:1".to_string(), key);
        
        cache.remove("test:1");
        assert!(!cache.contains("test:1"));
        assert_eq!(cache.size(), 0);
    }

    #[test]
    fn test_key_cache_clear() {
        let cache = KeyCache::new();
        
        for i in 0..5 {
            let key = CachedKey::new([i as u8; 16], i, format!("key_{}", i));
            cache.insert(format!("test:{}", i), key);
        }
        
        cache.clear();
        assert_eq!(cache.size(), 0);
    }

    #[test]
    fn test_key_cache_max_size() {
        let cache = KeyCache::with_config(3600, 3);
        
        for i in 0..5 {
            let key = CachedKey::new([i as u8; 16], i, format!("key_{}", i));
            cache.insert(format!("test:{}", i), key);
        }
        
        // 应只保留 max_size 条目
        assert_eq!(cache.size(), 3);
    }

    #[test]
    fn test_cached_key_expiration() {
        let key = CachedKey::new([1u8; 16], 1, "key_001");
        
        // 未过期
        assert!(!key.is_expired(Duration::from_secs(3600)));
        
        // 过期 (使用很短的 TTL)
        assert!(key.is_expired(Duration::from_secs(0)));
    }

    #[test]
    fn test_cache_stats() {
        let cache = KeyCache::new();
        
        for i in 0..3 {
            let key = CachedKey::new([i as u8; 16], i, format!("key_{}", i));
            cache.insert(format!("test:{}", i), key);
        }
        
        let stats = cache.stats();
        assert_eq!(stats.total_entries, 3);
        assert_eq!(stats.active_entries, 3);
    }
}