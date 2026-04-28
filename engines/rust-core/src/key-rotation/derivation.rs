//! 密钥派生模块
//!
//! 使用 SM2+SM3 实现密钥派生

use crate::{Error, Result};
use crate::crypto::{SM4_KEY_SIZE, SM2_KEY_SIZE};
use crate::crypto::sm2::{Sm2, Sm2PrivateKey};
use crate::crypto::sm3::Sm3;
use zeroize::{Zeroize, ZeroizeOnDrop};

/// 派生密钥
#[derive(Clone, ZeroizeOnDrop)]
pub struct DerivedKey {
    /// 密钥数据
    pub key: [u8; SM4_KEY_SIZE],
    /// 密钥 ID
    pub key_id: String,
    /// 版本号
    pub version: u32,
    /// 派生时间
    pub derived_at: u64,
}

impl DerivedKey {
    /// 创建派生密钥
    pub fn new(key: [u8; SM4_KEY_SIZE], key_id: String, version: u32) -> Self {
        let derived_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        Self {
            key,
            key_id,
            version,
            derived_at,
        }
    }
}

/// 密钥派生器
pub struct KeyDerivation {
    /// SM2 实例
    sm2: Sm2,
}

impl KeyDerivation {
    /// 创建密钥派生器
    pub fn new() -> Result<Self> {
        Ok(Self {
            sm2: Sm2::new(),
        })
    }

    /// 从主密钥派生字段加密密钥
    ///
    /// 使用 SM2+SM3 KDF 算法:
    /// derived_key = SM3-KDF(master_private_key || key_id || version)
    pub fn derive_key(
        &self,
        master_private_key: &Sm2PrivateKey,
        key_id: &str,
        version: u32,
    ) -> Result<DerivedKey> {
        // 构建派生输入
        let master_key_bytes = master_private_key.to_bytes();
        let mut input = Vec::with_capacity(SM2_KEY_SIZE + key_id.len() + 4);
        input.extend_from_slice(&master_key_bytes);
        input.extend_from_slice(key_id.as_bytes());
        input.extend_from_slice(&version.to_be_bytes());

        // 使用 KDF 派生密钥
        let derived = self.kdf(&input, SM4_KEY_SIZE);

        let mut key = [0u8; SM4_KEY_SIZE];
        key.copy_from_slice(&derived);

        Ok(DerivedKey::new(key, key_id.to_string(), version))
    }

    /// 批量派生密钥
    pub fn derive_batch(
        &self,
        master_private_key: &Sm2PrivateKey,
        keys: &[(&str, u32)],
    ) -> Result<Vec<DerivedKey>> {
        keys.iter()
            .map(|(key_id, version)| self.derive_key(master_private_key, key_id, version))
            .collect()
    }

    /// 从密钥派生树派生
    ///
    /// 密钥树结构: master -> intermediate -> leaf
    pub fn derive_from_tree(
        &self,
        master_private_key: &Sm2PrivateKey,
        intermediate_id: &str,
        leaf_id: &str,
        leaf_version: u32,
    ) -> Result<DerivedKey> {
        // 第一步: 派生中间密钥
        let intermediate = self.derive_key(master_private_key, intermediate_id, 1)?;

        // 第二步: 从中间密钥派生叶密钥
        let mut input = Vec::new();
        input.extend_from_slice(&intermediate.key);
        input.extend_from_slice(leaf_id.as_bytes());
        input.extend_from_slice(&leaf_version.to_be_bytes());

        let derived = self.kdf(&input, SM4_KEY_SIZE);
        let mut key = [0u8; SM4_KEY_SIZE];
        key.copy_from_slice(&derived);

        Ok(DerivedKey::new(key, leaf_id.to_string(), leaf_version))
    }

    /// SM3-KDF 密钥派生函数
    ///
    /// 参考: GM/T 0003-2012 SM2 密钥派生函数
    fn kdf(&self, z: &[u8], klen: usize) -> Vec<u8> {
        let mut result = Vec::with_capacity(klen);
        let ct_max = (klen + 32 - 1) / 32;

        for ct in 1..=ct_max {
            let mut input = Vec::with_capacity(z.len() + 4);
            input.extend_from_slice(z);
            input.extend_from_slice(&(ct as u32).to_be_bytes());

            let hash = Sm3::hash(&input);
            let remaining = klen - result.len();
            let take = remaining.min(32);
            result.extend_from_slice(&hash[..take]);
        }

        result
    }

    /// 验证密钥派生
    pub fn verify_derivation(
        &self,
        master_private_key: &Sm2PrivateKey,
        derived_key: &DerivedKey,
    ) -> Result<bool> {
        let expected = self.derive_key(
            master_private_key,
            &derived_key.key_id,
            derived_key.version,
        )?;

        Ok(derived_key.key == expected.key)
    }
}

impl Default for KeyDerivation {
    fn default() -> Self {
        Self::new().expect("Failed to create KeyDerivation")
    }
}

/// 密钥树结构
#[derive(Debug, Clone)]
pub struct KeyTree {
    /// 根密钥 ID
    root_key_id: String,
    /// 中间节点
    intermediates: Vec<KeyTreeNode>,
    /// 叶节点
    leaves: Vec<KeyTreeNode>,
}

/// 密钥树节点
#[derive(Debug, Clone)]
pub struct KeyTreeNode {
    /// 密钥 ID
    key_id: String,
    /// 版本
    version: u32,
    /// 父节点 ID
    parent_id: Option<String>,
    /// 子节点 IDs
    children: Vec<String>,
}

impl KeyTree {
    /// 创建密钥树
    pub fn new(root_key_id: impl Into<String>) -> Self {
        Self {
            root_key_id: root_key_id.into(),
            intermediates: Vec::new(),
            leaves: Vec::new(),
        }
    }

    /// 添加中间节点
    pub fn add_intermediate(&mut self, node: KeyTreeNode) {
        self.intermediates.push(node);
    }

    /// 添加叶节点
    pub fn add_leaf(&mut self, node: KeyTreeNode) {
        self.leaves.push(node);
    }

    /// 获取根密钥 ID
    pub fn root_key_id(&self) -> &str {
        &self.root_key_id
    }

    /// 查找节点
    pub fn find_node(&self, key_id: &str) -> Option<&KeyTreeNode> {
        self.intermediates.iter()
            .chain(self.leaves.iter())
            .find(|n| n.key_id == key_id)
    }

    /// 获取叶子节点数量
    pub fn leaf_count(&self) -> usize {
        self.leaves.len()
    }
}

impl KeyTreeNode {
    /// 创建节点
    pub fn new(key_id: impl Into<String>, version: u32) -> Self {
        Self {
            key_id: key_id.into(),
            version,
            parent_id: None,
            children: Vec::new(),
        }
    }

    /// 设置父节点
    pub fn with_parent(mut self, parent_id: impl Into<String>) -> Self {
        self.parent_id = Some(parent_id.into());
        self
    }

    /// 添加子节点
    pub fn add_child(&mut self, child_id: impl Into<String>) {
        self.children.push(child_id.into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::sm2::Sm2KeyPair;

    #[test]
    fn test_key_derivation() {
        let derivation = KeyDerivation::new().unwrap();
        let keypair = Sm2::generate_keypair().unwrap();

        let derived = derivation.derive_key(keypair.private_key(), "field_001", 1).unwrap();

        assert_eq!(derived.key.len(), SM4_KEY_SIZE);
        assert_eq!(derived.key_id, "field_001");
        assert_eq!(derived.version, 1);
    }

    #[test]
    fn test_derivation_consistency() {
        let derivation = KeyDerivation::new().unwrap();
        let keypair = Sm2::generate_keypair().unwrap();

        let derived1 = derivation.derive_key(keypair.private_key(), "field_001", 1).unwrap();
        let derived2 = derivation.derive_key(keypair.private_key(), "field_001", 1).unwrap();

        // 相同输入应产生相同密钥
        assert_eq!(derived1.key, derived2.key);
    }

    #[test]
    fn test_derivation_version_difference() {
        let derivation = KeyDerivation::new().unwrap();
        let keypair = Sm2::generate_keypair().unwrap();

        let derived1 = derivation.derive_key(keypair.private_key(), "field_001", 1).unwrap();
        let derived2 = derivation.derive_key(keypair.private_key(), "field_001", 2).unwrap();

        // 不同版本应产生不同密钥
        assert_ne!(derived1.key, derived2.key);
    }

    #[test]
    fn test_derivation_batch() {
        let derivation = KeyDerivation::new().unwrap();
        let keypair = Sm2::generate_keypair().unwrap();

        let keys = [("field_001", 1), ("field_002", 1), ("field_003", 1)];
        let derived = derivation.derive_batch(keypair.private_key(), &keys).unwrap();

        assert_eq!(derived.len(), 3);

        // 不同字段应产生不同密钥
        assert_ne!(derived[0].key, derived[1].key);
    }

    #[test]
    fn test_derivation_tree() {
        let derivation = KeyDerivation::new().unwrap();
        let keypair = Sm2::generate_keypair().unwrap();

        let leaf = derivation.derive_from_tree(
            keypair.private_key(),
            "intermediate_001",
            "leaf_001",
            1,
        ).unwrap();

        assert_eq!(leaf.key_id, "leaf_001");
        assert_eq!(leaf.version, 1);
    }

    #[test]
    fn test_key_tree() {
        let mut tree = KeyTree::new("master_key");

        let intermediate = KeyTreeNode::new("intermediate_001", 1)
            .with_parent("master_key");
        tree.add_intermediate(intermediate);

        let leaf = KeyTreeNode::new("leaf_001", 1)
            .with_parent("intermediate_001");
        tree.add_leaf(leaf);

        assert_eq!(tree.leaf_count(), 1);
        assert!(tree.find_node("leaf_001").is_some());
    }
}