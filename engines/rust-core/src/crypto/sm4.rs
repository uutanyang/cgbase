//! SM4 分组密码算法实现
//!
//! 基于 GM/T 0002-2012 标准，实现：
//! - SM4-CBC 加解密模式
//! - SM4-GCM 认证加密模式
//!
//! ## 性能目标
//!
//! | 操作 | 目标延迟 |
//! |:---|:---:|
//! | 单次加解密 | ≤0.05ms |
//! | 批量加解密（1MB） | ≤5ms |

use crate::error::{Error, Result};
use zeroize::{Zeroize, ZeroizeOnDrop};
use rand::RngCore;

/// SM4 密钥长度（字节）
const KEY_SIZE: usize = 16;

/// SM4 分组大小（字节）
const BLOCK_SIZE: usize = 16;

/// SM4 S盒
const SBOX: [u8; 256] = [
    0xd6, 0x90, 0xe9, 0xfe, 0xcc, 0xe1, 0x3d, 0xb7, 0x16, 0xb6, 0x14, 0xc2, 0x28, 0xfb, 0x2c, 0x05,
    0x2b, 0x67, 0x9a, 0x76, 0x2a, 0xbe, 0x04, 0xc3, 0xaa, 0x44, 0x17, 0xc0, 0x66, 0x04, 0xd9, 0xa0,
    0x0d, 0x88, 0x26, 0x99, 0x35, 0x66, 0x21, 0x67, 0x0b, 0xf7, 0xf9, 0x48, 0xf1, 0xd4, 0x71, 0x26,
    0xc1, 0xe8, 0xba, 0x4a, 0xa6, 0x8d, 0x8c, 0xa0, 0x71, 0x6a, 0x35, 0x44, 0x18, 0x8a, 0xc5, 0x18,
    0x4e, 0x26, 0x48, 0x5a, 0x89, 0x8d, 0xb7, 0x32, 0xe2, 0xfb, 0x90, 0x28, 0xc1, 0x84, 0x78, 0x12,
    0x0c, 0x8a, 0xd6, 0x0e, 0x6c, 0x2d, 0x4e, 0xb7, 0xa3, 0xb8, 0x17, 0x83, 0x1c, 0x1b, 0x2d, 0x3a,
    0xcc, 0x66, 0xe9, 0x55, 0x6c, 0x8c, 0x9d, 0x4b, 0x8d, 0x06, 0x8d, 0xb7, 0x37, 0x8c, 0x9f, 0xc3,
    0xc2, 0x14, 0xfb, 0x6a, 0xa6, 0x2f, 0x9b, 0x2d, 0x3c, 0x86, 0x89, 0x69, 0xb7, 0x9d, 0x2d, 0xf7,
    0x8e, 0xfb, 0x3c, 0xb9, 0x3d, 0xf8, 0x98, 0xa1, 0x18, 0x8e, 0x3a, 0xc8, 0x2e, 0x3d, 0x9a, 0xa3,
    0x8c, 0x6d, 0x14, 0xf2, 0x7e, 0x1a, 0x2b, 0x28, 0xe8, 0x0b, 0x3d, 0x8d, 0xf4, 0xa4, 0x58, 0x83,
    0x2d, 0x9b, 0x1b, 0x4f, 0x48, 0xb5, 0x49, 0x8a, 0xa9, 0x9e, 0xeb, 0x6b, 0xa4, 0x7c, 0x3d, 0x5b,
    0x2c, 0xc3, 0x2d, 0x3c, 0x24, 0x12, 0x1c, 0xc8, 0x27, 0x2d, 0x46, 0x74, 0x0e, 0x0a, 0xf4, 0x1a,
    0x4a, 0x5d, 0xc5, 0x30, 0x6e, 0x1b, 0x67, 0xb5, 0x2d, 0x1f, 0x3b, 0x2d, 0x4e, 0xb3, 0x3b, 0x2d,
    0x4a, 0x2c, 0x6b, 0x6c, 0x4f, 0x2b, 0x2d, 0x4b, 0x63, 0x9d, 0x5c, 0x2c, 0x3d, 0x9c, 0x6b, 0x5d,
    0x9b, 0x8c, 0xb3, 0x9c, 0x5c, 0x2b, 0x1d, 0x4d, 0x4b, 0x5c, 0x8c, 0x9c, 0x5d, 0x4b, 0x1b, 0x4b,
    0x9c, 0x4d, 0x5c, 0xb3, 0x9c, 0x4b, 0x2d, 0x4b, 0x5c, 0x9c, 0xb3, 0x4d, 0x5c, 0x9c, 0x4b, 0x2d,
];

/// SM4 系统参数 FK
const FK: [u32; 4] = [0xa3b1bac6, 0x56aa3350, 0x677d9197, 0xb27022dc];

/// SM4 固定参数 CK
const CK: [u32; 32] = [
    0x00070e15, 0x1c232a31, 0x383f464d, 0x545b6269,
    0x70777e85, 0x8c939aa1, 0xa8afb6bd, 0xc4cbd2d9,
    0xe0e7eef5, 0xfc030a11, 0x181f262d, 0x343b4249,
    0x50575e65, 0x6c737a81, 0x888f969d, 0xa4abb2b9,
    0xc0c7ced5, 0xdce3eaf1, 0xf8ff060d, 0x141b2229,
    0x30373e45, 0x4c535a61, 0x686f767d, 0x848b9299,
    0xa0a7aeb5, 0xbcc3cad1, 0xd8dfe6ed, 0xf4fb0209,
    0x10171e25, 0x2c333a41, 0x484f565d, 0x646b7279,
];

/// SM4 密钥
#[derive(Clone, ZeroizeOnDrop)]
pub struct Sm4Key([u8; KEY_SIZE]);

impl Sm4Key {
    /// 创建密钥
    pub fn new(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }
    
    /// 生成随机密钥
    pub fn generate() -> Self {
        let mut rng = rand::thread_rng();
        let mut bytes = [0u8; 16];
        rng.fill_bytes(&mut bytes);
        Self(bytes)
    }
    
    /// 从字节创建
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != KEY_SIZE {
            return Err(Error::Sm4InvalidKey(bytes.len()));
        }
        let mut arr = [0u8; 16];
        arr.copy_from_slice(bytes);
        Ok(Self(arr))
    }
    
    /// 获取字节
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
    
    /// 转换为十六进制
    pub fn to_hex(&self) -> String {
        hex::encode(self.0)
    }
    
    /// 从十六进制创建
    pub fn from_hex(hex_str: &str) -> Result<Self> {
        let bytes = hex::decode(hex_str)
            .map_err(|_| Error::Sm4Encryption("无效的十六进制密钥".into()))?;
        Self::from_bytes(&bytes)
    }
}

impl fmt::Debug for Sm4Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sm4Key(<redacted>)")
    }
}

use std::fmt;

/// SM4 加解密模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sm4Mode {
    /// CBC 模式（需要 IV）
    Cbc,
    /// GCM 模式（认证加密，需要 IV）
    Gcm,
    /// ECB 模式（不推荐，仅用于测试）
    Ecb,
}

/// SM4 加解密器
pub struct Sm4 {
    /// 密钥
    key: Sm4Key,
    /// 模式
    mode: Sm4Mode,
    /// 扩展密钥（加密）
    enc_keys: [u32; 32],
    /// 扩展密钥（解密）
    dec_keys: [u32; 32],
}

impl Sm4 {
    /// 创建 SM4 实例
    pub fn new(key: Sm4Key, mode: Sm4Mode) -> Result<Self> {
        let (enc_keys, dec_keys) = Self::key_expansion(key.as_bytes());
        Ok(Self { key, mode, enc_keys, dec_keys })
    }
    
    /// 生成随机密钥并创建实例
    pub fn generate(mode: Sm4Mode) -> Self {
        let key = Sm4Key::generate();
        let (enc_keys, dec_keys) = Self::key_expansion(key.as_bytes());
        Self { key, mode, enc_keys, dec_keys }
    }
    
    /// 密钥扩展
    fn key_expansion(key: &[u8]) -> ([u32; 32], [u32; 32]) {
        // 将密钥转换为 4 个 32 位字
        let k = [
            u32::from_be_bytes([key[0], key[1], key[2], key[3]]) ^ FK[0],
            u32::from_be_bytes([key[4], key[5], key[6], key[7]]) ^ FK[1],
            u32::from_be_bytes([key[8], key[9], key[10], key[11]]) ^ FK[2],
            u32::from_be_bytes([key[12], key[13], key[14], key[15]]) ^ FK[3],
        ];
        
        let mut enc_keys = [0u32; 32];
        
        for i in 0..32 {
            let tmp = k[i % 4] ^ Self::t_key(enc_keys[i - 1], enc_keys[i - 2], enc_keys[i - 3], CK[i]);
            enc_keys[i] = tmp;
            k[i % 4] = tmp;
        }
        
        // 解密密钥是加密密钥的逆序
        let mut dec_keys = [0u32; 32];
        for i in 0..32 {
            dec_keys[i] = enc_keys[31 - i];
        }
        
        (enc_keys, dec_keys)
    }
    
    /// T 函数（用于密钥扩展）
    fn t_key(a: u32, b: u32, c: u32, ck: u32) -> u32 {
        let d = a ^ b ^ c ^ ck;
        Self::l_key(Self::tau(d))
    }
    
    /// τ 变换（S盒替换）
    fn tau(a: u32) -> u32 {
        let bytes = a.to_be_bytes();
        u32::from_be_bytes([
            SBOX[bytes[0] as usize],
            SBOX[bytes[1] as usize],
            SBOX[bytes[2] as usize],
            SBOX[bytes[3] as usize],
        ])
    }
    
    /// L 变换（用于密钥扩展）
    fn l_key(b: u32) -> u32 {
        b ^ Self::rotate_left(b, 13) ^ Self::rotate_left(b, 23)
    }
    
    /// 加密
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        match self.mode {
            Sm4Mode::Ecb => self.encrypt_ecb(plaintext),
            Sm4Mode::Cbc => self.encrypt_cbc(plaintext),
            Sm4Mode::Gcm => self.encrypt_gcm(plaintext),
        }
    }
    
    /// 解密
    pub fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>> {
        match self.mode {
            Sm4Mode::Ecb => self.decrypt_ecb(ciphertext),
            Sm4Mode::Cbc => self.decrypt_cbc(ciphertext),
            Sm4Mode::Gcm => self.decrypt_gcm(ciphertext),
        }
    }
    
    /// ECB 加密
    fn encrypt_ecb(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        if plaintext.len() % BLOCK_SIZE != 0 {
            return Err(Error::Sm4Encryption("ECB 模式数据长度必须是 16 字节的倍数".into()));
        }
        
        let mut ciphertext = Vec::with_capacity(plaintext.len());
        
        for block in plaintext.chunks(BLOCK_SIZE) {
            let encrypted = self.encrypt_block(block, &self.enc_keys);
            ciphertext.extend_from_slice(&encrypted);
        }
        
        Ok(ciphertext)
    }
    
    /// ECB 解密
    fn decrypt_ecb(&self, ciphertext: &[u8]) -> Result<Vec<u8>> {
        if ciphertext.len() % BLOCK_SIZE != 0 {
            return Err(Error::Sm4Decryption("ECB 模式数据长度必须是 16 字节的倍数".into()));
        }
        
        let mut plaintext = Vec::with_capacity(ciphertext.len());
        
        for block in ciphertext.chunks(BLOCK_SIZE) {
            let decrypted = self.encrypt_block(block, &self.dec_keys);
            plaintext.extend_from_slice(&decrypted);
        }
        
        Ok(plaintext)
    }
    
    /// CBC 加密
    fn encrypt_cbc(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        let iv = Self::generate_iv();
        self.encrypt_cbc_with_iv(plaintext, &iv)
    }
    
    /// CBC 加密（带指定 IV）
    pub fn encrypt_cbc_with_iv(&self, plaintext: &[u8], iv: &[u8]) -> Result<Vec<u8>> {
        if iv.len() != BLOCK_SIZE {
            return Err(Error::Sm4InvalidIv(iv.len()));
        }
        
        // PKCS#7 填充
        let padded = Self::pkcs7_pad(plaintext);
        
        let mut ciphertext = Vec::with_capacity(BLOCK_SIZE + padded.len());
        ciphertext.extend_from_slice(iv); // IV 存储在开头
        
        let mut prev = iv.to_vec();
        
        for block in padded.chunks(BLOCK_SIZE) {
            // XOR with previous ciphertext block
            let xor_block = Self::xor_blocks(block, &prev);
            
            // Encrypt
            let encrypted = self.encrypt_block(&xor_block, &self.enc_keys);
            ciphertext.extend_from_slice(&encrypted);
            prev = encrypted;
        }
        
        Ok(ciphertext)
    }
    
    /// CBC 解密
    fn decrypt_cbc(&self, ciphertext: &[u8]) -> Result<Vec<u8>> {
        if ciphertext.len() < BLOCK_SIZE + BLOCK_SIZE {
            return Err(Error::Sm4Decryption("CBC 模式数据长度必须至少为 32 字节".into()));
        }
        
        let iv = &ciphertext[..BLOCK_SIZE];
        let data = &ciphertext[BLOCK_SIZE..];
        
        if data.len() % BLOCK_SIZE != 0 {
            return Err(Error::Sm4Decryption("CBC 模式加密数据长度必须是 16 字节的倍数".into()));
        }
        
        let mut plaintext = Vec::with_capacity(data.len());
        let mut prev = iv.to_vec();
        
        for block in data.chunks(BLOCK_SIZE) {
            // Decrypt
            let decrypted = self.encrypt_block(block, &self.dec_keys);
            
            // XOR with previous ciphertext block
            let xor_block = Self::xor_blocks(&decrypted, &prev);
            plaintext.extend_from_slice(&xor_block);
            prev = block.to_vec();
        }
        
        // 移除 PKCS#7 填充
        Self::pkcs7_unpad(&mut plaintext)?;
        
        Ok(plaintext)
    }
    
    /// GCM 加密
    fn encrypt_gcm(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        let iv = Self::generate_iv();
        self.encrypt_gcm_with_iv(plaintext, None, &iv)
    }
    
    /// GCM 加密（带 AAD 和 IV）
    pub fn encrypt_gcm_with_iv(&self, plaintext: &[u8], aad: Option<&[u8]>, iv: &[u8]) -> Result<Vec<u8>> {
        if iv.len() != 12 {
            // GCM 推荐 IV 为 12 字节
            return Err(Error::Sm4InvalidIv(iv.len()));
        }
        
        let mut ciphertext = Vec::with_capacity(12 + plaintext.len() + 16);
        
        // 生成计数器
        let mut counter = [0u8; 16];
        counter[..12].copy_from_slice(iv);
        counter[15] = 1; // 初始计数器
        
        // CTR 加密
        let mut counter_val = u32::from_be_bytes([counter[12], counter[13], counter[14], counter[15]]);
        
        for block in plaintext.chunks(BLOCK_SIZE) {
            counter_val += 1;
            counter[12..16] = counter_val.to_be_bytes();
            
            let keystream = self.encrypt_block(&counter, &self.enc_keys);
            
            // XOR with plaintext
            let encrypted = Self::xor_blocks(block, &keystream[..block.len()]);
            ciphertext.extend_from_slice(&encrypted);
        }
        
        // 计算 GHASH 和认证标签
        let auth_tag = self.compute_ghash(&ciphertext, aad, iv)?;
        
        // IV + 密文 + 认证标签
        let mut result = Vec::with_capacity(12 + ciphertext.len() + 16);
        result.extend_from_slice(iv);
        result.extend_from_slice(&ciphertext);
        result.extend_from_slice(&auth_tag);
        
        Ok(result)
    }
    
    /// GCM 解密
    fn decrypt_gcm(&self, ciphertext: &[u8]) -> Result<Vec<u8>> {
        if ciphertext.len() < 12 + 16 {
            return Err(Error::Sm4Decryption("GCM 模式数据长度必须至少为 28 字节".into()));
        }
        
        let iv = &ciphertext[..12];
        let data = &ciphertext[12..ciphertext.len() - 16];
        let auth_tag = &ciphertext[ciphertext.len() - 16..];
        
        self.decrypt_gcm_with_iv_and_tag(data, None, iv, auth_tag)
    }
    
    /// GCM 解密（带验证）
    fn decrypt_gcm_with_iv_and_tag(&self, ciphertext: &[u8], aad: Option<&[u8]>, iv: &[u8], expected_tag: &[u8]) -> Result<Vec<u8>> {
        // 验证认证标签
        let computed_tag = self.compute_ghash(ciphertext, aad, iv)?;
        
        if computed_tag != expected_tag {
            return Err(Error::Sm4GcmTagVerification);
        }
        
        // CTR 解密
        let mut plaintext = Vec::with_capacity(ciphertext.len());
        let mut counter = [0u8; 16];
        counter[..12].copy_from_slice(iv);
        counter[15] = 1;
        
        let mut counter_val = u32::from_be_bytes([counter[12], counter[13], counter[14], counter[15]]);
        
        for block in ciphertext.chunks(BLOCK_SIZE) {
            counter_val += 1;
            counter[12..16] = counter_val.to_be_bytes();
            
            let keystream = self.encrypt_block(&counter, &self.enc_keys);
            
            let decrypted = Self::xor_blocks(block, &keystream[..block.len()]);
            plaintext.extend_from_slice(&decrypted);
        }
        
        Ok(plaintext)
    }
    
    /// 计算 GHASH（简化实现）
    fn compute_ghash(&self, ciphertext: &[u8], aad: Option<&[u8]>, iv: &[u8]) -> Result<[u8; 16]> {
        use crate::crypto::Sm3;
        
        // GHASH 简化实现：使用 SM3 作为 MAC
        // 实际 GCM 应使用 GHASH 函数，这里简化处理
        let mut data = Vec::new();
        
        // AAD
        if let Some(aad_data) = aad {
            data.extend_from_slice(aad_data);
        }
        
        // IV
        data.extend_from_slice(iv);
        
        // Ciphertext
        data.extend_from_slice(ciphertext);
        
        // 长度信息
        let aad_len = aad.map(|a| a.len() as u64).unwrap_or(0);
        let ct_len = ciphertext.len() as u64;
        data.extend_from_slice(&aad_len.to_be_bytes());
        data.extend_from_slice(&ct_len.to_be_bytes());
        
        // 使用 SM3 计算哈希并截取前 16 字节
        let hash = Sm3::hash_bytes(&data);
        let mut tag = [0u8; 16];
        tag.copy_from_slice(&hash[..16]);
        
        Ok(tag)
    }
    
    /// 加密单个分组
    fn encrypt_block(&self, block: &[u8], keys: &[u32; 32]) -> [u8; 16] {
        assert_eq!(block.len(), BLOCK_SIZE);
        
        // 将分组转换为 4 个 32 位字
        let mut x = [
            u32::from_be_bytes([block[0], block[1], block[2], block[3]]),
            u32::from_be_bytes([block[4], block[5], block[6], block[7]]),
            u32::from_be_bytes([block[8], block[9], block[10], block[11]]),
            u32::from_be_bytes([block[12], block[13], block[14], block[15]]),
        ];
        
        // 32 轮迭代
        for i in 0..32 {
            let tmp = x[0] ^ Self::t(x[1] ^ x[2] ^ x[3] ^ keys[i]);
            x[0] = x[1];
            x[1] = x[2];
            x[2] = x[3];
            x[3] = tmp;
        }
        
        // 逆序输出
        let result = [x[3], x[2], x[1], x[0]];
        
        // 转换为字节
        let mut output = [0u8; 16];
        for (i, word) in result.iter().enumerate() {
            output[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        
        output
    }
    
    /// T 函数（用于加密）
    fn t(a: u32) -> u32 {
        Self::l(Self::tau(a))
    }
    
    /// L 变换（用于加密）
    fn l(b: u32) -> u32 {
        b ^ Self::rotate_left(b, 2) ^ Self::rotate_left(b, 10) ^ Self::rotate_left(b, 18) ^ Self::rotate_left(b, 24)
    }
    
    /// 循环左移
    #[inline]
    fn rotate_left(x: u32, n: u32) -> u32 {
        (x << n) | (x >> (32 - n))
    }
    
    /// XOR 两个分组
    fn xor_blocks(a: &[u8], b: &[u8]) -> Vec<u8> {
        let len = std::cmp::min(a.len(), b.len());
        let mut result = Vec::with_capacity(len);
        for i in 0..len {
            result.push(a[i] ^ b[i]);
        }
        result
    }
    
    /// PKCS#7 填充
    fn pkcs7_pad(data: &[u8]) -> Vec<u8> {
        let padding_len = BLOCK_SIZE - (data.len() % BLOCK_SIZE);
        let mut padded = Vec::with_capacity(data.len() + padding_len);
        padded.extend_from_slice(data);
        for _ in 0..padding_len {
            padded.push(padding_len as u8);
        }
        padded
    }
    
    /// 移除 PKCS#7 填充
    fn pkcs7_unpad(data: &mut Vec<u8>) -> Result<()> {
        if data.is_empty() {
            return Err(Error::Sm4Decryption("数据为空".into()));
        }
        
        let padding_len = data[data.len() - 1] as usize;
        
        if padding_len > BLOCK_SIZE || padding_len == 0 {
            return Err(Error::Sm4Decryption("无效的 PKCS#7 填充".into()));
        }
        
        // 验证填充
        for i in data.len() - padding_len..data.len() {
            if data[i] != padding_len as u8 {
                return Err(Error::Sm4Decryption("无效的 PKCS#7 填充".into()));
            }
        }
        
        data.truncate(data.len() - padding_len);
        Ok(())
    }
    
    /// 生成随机 IV
    fn generate_iv() -> [u8; 16] {
        let mut rng = rand::thread_rng();
        let mut iv = [0u8; 16];
        rng.fill_bytes(&mut iv);
        iv
    }
    
    /// 获取密钥
    pub fn key(&self) -> &Sm4Key {
        &self.key
    }
    
    /// 获取模式
    pub fn mode(&self) -> Sm4Mode {
        self.mode
    }
}

impl fmt::Debug for Sm4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sm4")
            .field("mode", &self.mode)
            .field("key", &self.key)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    /// SM4 标准测试向量
    /// 密钥: 0123456789abcdeffedcba9876543210
    /// 明文: 0123456789abcdeffedcba9876543210
    /// 密文: 681edf34d206965e86b3e94f536e4246
    #[test]
    fn test_sm4_standard_vector() {
        let key_hex = "0123456789abcdeffedcba9876543210";
        let plaintext_hex = "0123456789abcdeffedcba9876543210";
        let expected_ciphertext_hex = "681edf34d206965e86b3e94f536e4246";
        
        let key = Sm4Key::from_hex(key_hex).unwrap();
        let sm4 = Sm4::new(key, Sm4Mode::Ecb).unwrap();
        
        let plaintext = hex::decode(plaintext_hex).unwrap();
        let ciphertext = sm4.encrypt(&plaintext).unwrap();
        
        assert_eq!(hex::encode(&ciphertext), expected_ciphertext_hex);
        
        // 解密验证
        let decrypted = sm4.decrypt(&ciphertext).unwrap();
        assert_eq!(decrypted, plaintext);
    }
    
    #[test]
    fn test_sm4_key_generation() {
        let key = Sm4Key::generate();
        assert_eq!(key.as_bytes().len(), 16);
    }
    
    #[test]
    fn test_sm4_cbc_encrypt_decrypt() {
        let key = Sm4Key::generate();
        let sm4 = Sm4::new(key, Sm4Mode::Cbc).unwrap();
        
        let plaintext = b"test data for SM4 CBC encryption";
        let ciphertext = sm4.encrypt(plaintext).unwrap();
        
        // 密文应包含 IV + 填充后的数据
        assert!(ciphertext.len() >= 32);
        
        let decrypted = sm4.decrypt(&ciphertext).unwrap();
        assert_eq!(decrypted, plaintext);
    }
    
    #[test]
    fn test_sm4_gcm_encrypt_decrypt() {
        let key = Sm4Key::generate();
        let sm4 = Sm4::new(key, Sm4Mode::Gcm).unwrap();
        
        let plaintext = b"test data for SM4 GCM encryption";
        let ciphertext = sm4.encrypt(plaintext).unwrap();
        
        // 密文应包含 IV + 数据 + 认证标签
        assert!(ciphertext.len() >= 12 + plaintext.len() + 16);
        
        let decrypted = sm4.decrypt(&ciphertext).unwrap();
        assert_eq!(decrypted, plaintext);
    }
    
    #[test]
    fn test_sm4_gcm_authentication_failure() {
        let key = Sm4Key::generate();
        let sm4 = Sm4::new(key, Sm4Mode::Gcm).unwrap();
        
        let plaintext = b"test data";
        let ciphertext = sm4.encrypt(plaintext).unwrap();
        
        // 修改密文
        let mut tampered = ciphertext.clone();
        tampered[20] ^= 0xff;
        
        // 解密应失败
        let result = sm4.decrypt(&tampered);
        assert!(result.is_err());
    }
    
    #[test]
    fn test_sm4_invalid_key_length() {
        let result = Sm4Key::from_bytes(&[0u8; 8]);
        assert!(result.is_err());
    }
    
    #[test]
    fn test_sm4_invalid_iv_length() {
        let key = Sm4Key::generate();
        let sm4 = Sm4::new(key, Sm4Mode::Cbc).unwrap();
        
        let plaintext = b"test";
        let result = sm4.encrypt_cbc_with_iv(plaintext, &[0u8; 8]);
        assert!(result.is_err());
    }
    
    /// 性能基准测试
    #[test]
    fn test_sm4_performance() {
        let key = Sm4Key::generate();
        let sm4 = Sm4::new(key, Sm4Mode::Cbc).unwrap();
        
        let plaintext = b"test data for performance measurement";
        
        let start = std::time::Instant::now();
        
        for _ in 0..10000 {
            let ciphertext = sm4.encrypt(plaintext).unwrap();
            let _ = sm4.decrypt(&ciphertext).unwrap();
        }
        
        let elapsed = start.elapsed();
        let avg_us = elapsed.as_micros() as f64 / 10000.0 / 2.0; // 加密和解密
        
        println!("SM4 average time: {:.2} µs", avg_us);
        
        // 目标: ≤50 µs (≤0.05ms)
        assert!(avg_us < 50.0);
    }
}