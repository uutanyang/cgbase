//! 密钥派生实现 (SM2+SM3)

use crate::{Error, Result};
use crate::crypto::{Sm3, SM4_KEY_SIZE, SM3_DIGEST_SIZE};
use crate::key_rotation::{KeyId, KeyVersion};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// 派生密钥
#[derive(Clone, ZeroizeOnDrop)]
pub struct DerivedKey {
    /// 密钥字节
    pub key_bytes: Vec<u8>,
    /// 版本号
    pub version: KeyVersion,
    /// 派生时间戳
    pub timestamp: u64,
}

/// 密钥派生器
pub struct KeyDerivation {
    /// 派生算法版本
    algorithm_version: u32,
}

impl KeyDerivation {
    /// 创建密钥派生器
    pub fn new() -> Self {
        Self {
            algorithm_version: 1,
        }
    }

    /// 派生密钥
    ///
    /// 使用 SM3-KDF (基于 SM3 的密钥派生函数)
    pub fn derive_key(&self, key_id: &KeyId, version: KeyVersion, master_key: &[u8]) -> Result<DerivedKey> {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| Error::KeyDerivation(e.to_string()))?
            .as_secs();

        // 构建派生输入
        let mut input = Vec::new();
        input.extend_from_slice(key_id.as_bytes());
        input.extend_from_slice(&version.to_be_bytes());
        input.extend_from_slice(&timestamp.to_be_bytes());
        input.extend_from_slice(&self.algorithm_version.to_be_bytes());
        input.extend_from_slice(master_key);

        // 使用 SM3-KDF 派生密钥
        let key_bytes = self.sm3_kdf(&input, SM4_KEY_SIZE)?;

        Ok(DerivedKey {
            key_bytes,
            version,
            timestamp,
        })
    }

    /// SM3-KDF 密钥派生函数
    ///
    /// 基于 GM/T 0004-2012 SM3 密码哈希算法的 KDF
    fn sm3_kdf(&self, z: &[u8], klen: usize) -> Result<Vec<u8>> {
        let mut result = Vec::with_capacity(klen);
        let ct_max = (klen + SM3_DIGEST_SIZE - 1) / SM3_DIGEST_SIZE;

        for ct in 1..=ct_max as u32 {
            let mut input = Vec::with_capacity(z.len() + 4);
            input.extend_from_slice(z);
            input.extend_from_slice(&ct.to_be_bytes());

            let hash = Sm3::hash(&input);

            let remaining = klen - result.len();
            let take = remaining.min(SM3_DIGEST_SIZE);
            result.extend_from_slice(&hash[..take]);
        }

        Ok(result)
    }

    /// 派生密钥树
    ///
    /// 从根密钥派生多层密钥树
    pub fn derive_key_tree(&self, root_key: &[u8], levels: u32, branching: u32) -> Result<Vec<Vec<DerivedKey>>> {
        let mut tree = Vec::with_capacity(levels as usize);

        // 第一层: 从根密钥派生
        let level1: Vec<DerivedKey> = (0..branching)
            .map(|i| {
                let mut input = Vec::new();
                input.extend_from_slice(root_key);
                input.extend_from_slice(&i.to_be_bytes());
                input.extend_from_slice(&1u32.to_be_bytes()); // level

                let key_bytes = self.sm3_kdf(&input, SM4_KEY_SIZE).unwrap();
                DerivedKey {
                    key_bytes,
                    version: 1,
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                }
            })
            .collect();

        tree.push(level1);

        // 后续层: 从上一层派生
        for level in 2..=levels {
            let parent_level = &tree[(level - 2) as usize];
            let current_level: Vec<DerivedKey> = parent_level.iter()
                .enumerate()
                .flat_map(|(parent_idx, parent_key)| {
                    (0..branching).map(|branch_idx| {
                        let mut input = Vec::new();
                        input.extend_from_slice(&parent_key.key_bytes);
                        input.extend_from_slice(&branch_idx.to_be_bytes());
                        input.extend_from_slice(&level.to_be_bytes());

                        let key_bytes = self.sm3_kdf(&input, SM4_KEY_SIZE).unwrap();
                        DerivedKey {
                            key_bytes,
                            version: (level * branching + parent_idx * branching + branch_idx) as u64,
                            timestamp: std::time::SystemTime::now()
                                .duration_since(std::time::UNIX_EPOCH)
                                .unwrap()
                                .as_secs(),
                        }
                    })
                })
                .collect();

            tree.push(current_level);
        }

        Ok(tree)
    }

    /// 密钥派生链验证
    ///
    /// 验证派生链的完整性
    pub fn verify_derivation_chain(&self, root_key: &[u8], derived_keys: &[DerivedKey]) -> Result<bool> {
        for (i, derived) in derived_keys.iter().enumerate() {
            let mut input = Vec::new();
            input.extend_from_slice(root_key);
            input.extend_from_slice(&derived.version.to_be_bytes());
            input.extend_from_slice(&derived.timestamp.to_be_bytes());
            input.extend_from_slice(&self.algorithm_version.to_be_bytes());

            let expected = self.sm3_kdf(&input, SM4_KEY_SIZE)?;

            if expected != derived.key_bytes {
                return Ok(false);
            }
        }

        Ok(true)
    }
}

impl Default for KeyDerivation {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_derive_key() {
        let derivation = KeyDerivation::new();
        let master_key = [0u8; 32];

        let derived = derivation.derive_key(&"key-001".to_string(), 1, &master_key).unwrap();

        assert_eq!(derived.key_bytes.len(), SM4_KEY_SIZE);
        assert_eq!(derived.version, 1);
    }

    #[test]
    fn test_derive_different_versions() {
        let derivation = KeyDerivation::new();
        let master_key = [0u8; 32];

        let v1 = derivation.derive_key(&"key-001".to_string(), 1, &master_key).unwrap();
        let v2 = derivation.derive_key(&"key-001".to_string(), 2, &master_key).unwrap();

        // 不同版本应派生不同密钥
        assert_ne!(v1.key_bytes, v2.key_bytes);
    }

    #[test]
    fn test_sm3_kdf() {
        let derivation = KeyDerivation::new();
        let z = b"test derivation input";

        let key = derivation.sm3_kdf(z, 16).unwrap();
        assert_eq!(key.len(), 16);

        let key32 = derivation.sm3_kdf(z, 32).unwrap();
        assert_eq!(key32.len(), 32);
    }

    #[test]
    fn test_key_tree() {
        let derivation = KeyDerivation::new();
        let root_key = [0u8; 32];

        let tree = derivation.derive_key_tree(&root_key, 2, 3).unwrap();
        assert_eq!(tree.len(), 2);
        assert_eq!(tree[0].len(), 3);
        assert_eq!(tree[1].len(), 9);
    }
}