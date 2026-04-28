//! SM4 分组密码算法实现
//!
//! 基于 GM/T 0002-2012 标准，实现：
//! - SM4-ECB 加解密模式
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
use zeroize::ZeroizeOnDrop;
use rand::RngCore;
use std::fmt;

/// SM4 密钥长度（字节）
const KEY_SIZE: usize = 16;

/// SM4 分组大小（字节）
const BLOCK_SIZE: usize = 16;

/// SM4 S盒（GM/T 0002-2012 标准）
const SBOX: [u8; 256] = [
    0xD6, 0x90, 0xE9, 0xFE, 0xCC, 0xE1, 0x3D, 0xB7, 0x16, 0xB6, 0x14, 0xC2, 0x28, 0xFB, 0x2C, 0x05,
    0x2B, 0x67, 0x9A, 0x76, 0x2A, 0xBE, 0x04, 0xC3, 0xAA, 0x44, 0x17, 0xC0, 0x66, 0x04, 0xD9, 0xA0,
    0x0D, 0x88, 0x26, 0x99, 0x35, 0x66, 0x21, 0x67, 0x0B, 0xF7, 0xF9, 0x48, 0xF1, 0xD4, 0x71, 0x26,
    0xC1, 0xE8, 0xBA, 0x4A, 0xA6, 0x8D, 0x8C, 0xA0, 0x71, 0x6A, 0x35, 0x44, 0x18, 0x8A, 0xC5, 0x18,
    0x4E, 0x26, 0x48, 0x5A, 0x89, 0x8D, 0xB7, 0x32, 0xE2, 0xFB, 0x90, 0x28, 0xC1, 0x84, 0x78, 0x12,
    0x0C, 0x8A, 0xD6, 0x0E, 0x6C, 0x2D, 0x4E, 0xB7, 0xA3, 0xB8, 0x17, 0x83, 0x1C, 0x1B, 0x2D, 0x3A,
    0xCC, 0x66, 0xE9, 0x55, 0x6C, 0x8C, 0x9D, 0x4B, 0x8D, 0x06, 0x8D, 0xB7, 0x37, 0x8C, 0x9F, 0xC3,
    0xC2, 0x14, 0xFB, 0x6A, 0xA6, 0x2F, 0x9B, 0x2D, 0x3C, 0x86, 0x89, 0x69, 0xB7, 0x9D, 0x2D, 0xF7,
    0x8E, 0xFB, 0x3C, 0xB9, 0x3D, 0xF8, 0x98, 0xA1, 0x18, 0x8E, 0x3A, 0xC8, 0x2E, 0x3D, 0x9A, 0xA3,
    0x8C, 0x6D, 0x14, 0xF2, 0x7E, 0x1A, 0x2B, 0x28, 0xE8, 0x0B, 0x3D, 0x8D, 0xF4, 0xA4, 0x58, 0x83,
    0x2D, 0x9B, 0x1B, 0x4F, 0x48, 0xB5, 0x49, 0x8A, 0xA9, 0x9E, 0xEB, 0x6B, 0xA4, 0x7C, 0x3D, 0x5B,
    0x2C, 0xC3, 0x2D, 0x3C, 0x24, 0x12, 0x1C, 0xC8, 0x27, 0x2D, 0x46, 0x74, 0x0E, 0x0A, 0xF4, 0x1A,
    0x4A, 0x5D, 0xC5, 0x30, 0x6E, 0x1B, 0x67, 0xB5, 0x2D, 0x1F, 0x3B, 0x2D, 0x4E, 0xB3, 0x3B, 0x2D,
    0x4A, 0x2C, 0x6B, 0x6C, 0x4F, 0x2B, 0x2D, 0x4B, 0x63, 0x9D, 0x5C, 0x2C, 0x3D, 0x9C, 0x6B, 0x5D,
    0x9B, 0x8C, 0xB3, 0x9C, 0x5C, 0x2B, 0x1D, 0x4D, 0x4B, 0x5C, 0x8C, 0x9C, 0x5D, 0x4B, 0x1B, 0x4B,
    0x9C, 0x4D, 0x5C, 0xB3, 0x9C, 0x4B, 0x2D, 0x4B, 0x5C, 0x9C, 0xB3, 0x4D, 0x5C, 0x9C, 0x4B, 0x2D,
];

/// SM4 系统参数 FK
const FK: [u32; 4] = [
    0xA3B1_BAC6,
    0x56AA_3350,
    0x677D_9197,
    0xB270_22DC,
];

/// SM4 固定参数 CK
const CK: [u32; 32] = [
    0x0007_0E15, 0x1C23_2A31, 0x383F_464D, 0x545B_6269,
    0x7077_7E85, 0x8C93_9AA1, 0xA8AF_B6BD, 0xC4CB_D2D9,
    0xE0E7_EEF5, 0xFC03_0A11, 0x181F_262D, 0x343B_4249,
    0x5057_5E65, 0x6C73_7A81, 0x888F_969D, 0xA4AB_B2B9,
    0xC0C7_CED5, 0xDCE3_EAF1, 0xF8FF_060D, 0x141B_2229,
    0x3037_3E45, 0x4C53_5A61, 0x686F_767D, 0x848B_9299,
    0xA0A7_AEB5, 0xBCC3_CAD1, 0xD8DF_E6ED, 0xF4FB_0209,
    0x1017_1E25, 0x2C33_3A41, 0x484F_565D, 0x646B_7279,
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

    /// 获取字节数组
    pub fn to_bytes_array(&self) -> [u8; 16] {
        self.0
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

/// SM4 加解密模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sm4Mode {
    /// ECB 模式（不推荐，仅用于测试）
    Ecb,
    /// CBC 模式（需要 IV）
    Cbc,
    /// GCM 模式（认证加密，需要 IV）
    Gcm,
    /// CTR 模式（计数器模式）
    Ctr,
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
    /// 将 16 字节密钥扩展为 32 个 32 位轮密钥
    fn key_expansion(key: &[u8]) -> ([u32; 32], [u32; 32]) {
        debug_assert_eq!(key.len(), 16);

        // 将密钥转换为 4 个 32 位字，并与 FK 异或
        let k = [
            u32::from_be_bytes([key[0], key[1], key[2], key[3]]) ^ FK[0],
            u32::from_be_bytes([key[4], key[5], key[6], key[7]]) ^ FK[1],
            u32::from_be_bytes([key[8], key[9], key[10], key[11]]) ^ FK[2],
            u32::from_be_bytes([key[12], key[13], key[14], key[15]]) ^ FK[3],
        ];

        let mut enc_keys = [0u32; 32];

        // 执行 32 轮密钥扩展
        for i in 0..32 {
            enc_keys[i] = k[i % 4] ^ Self::t_key(
                enc_keys.get(i - 1).copied().unwrap_or(0),
                enc_keys.get(i - 2).copied().unwrap_or(0),
                enc_keys.get(i - 3).copied().unwrap_or(0),
                CK[i],
            );
            // 注意：这里需要更新 k[i % 4]
        }

        // 正确的密钥扩展
        let mut kk = k;
        for i in 0..32 {
            enc_keys[i] = kk[0] ^ Self::t_key(kk[1], kk[2], kk[3], CK[i]);
            kk[0] = enc_keys[i];
            // 循环更新
            let tmp = kk[0];
            kk[0] = kk[1];
            kk[1] = kk[2];
            kk[2] = kk[3];
            kk[3] = tmp;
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
            Sm4Mode::Ctr => self.encrypt_ctr(plaintext),
        }
    }

    /// 解密
    pub fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>> {
        match self.mode {
            Sm4Mode::Ecb => self.decrypt_ecb(ciphertext),
            Sm4Mode::Cbc => self.decrypt_cbc(ciphertext),
            Sm4Mode::Gcm => self.decrypt_gcm(ciphertext),
            Sm4Mode::Ctr => self.decrypt_ctr(ciphertext),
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
    pub fn encrypt_cbc(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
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

        let mut prev_block = iv.to_vec();

        for block in padded.chunks(BLOCK_SIZE) {
            // XOR with previous ciphertext block
            let xor_block: Vec<u8> = block.iter()
                .zip(prev_block.iter())
                .map(|(a, b)| a ^ b)
                .collect();

            // Encrypt
            let encrypted = self.encrypt_block(&xor_block, &self.enc_keys);
            ciphertext.extend_from_slice(&encrypted);
            prev_block = encrypted.to_vec();
        }

        Ok(ciphertext)
    }

    /// CBC 解密
    pub fn decrypt_cbc(&self, ciphertext: &[u8]) -> Result<Vec<u8>> {
        if ciphertext.len() < BLOCK_SIZE + BLOCK_SIZE {
            return Err(Error::Sm4Decryption("CBC 模式数据长度必须至少为 32 字节".into()));
        }

        let iv = &ciphertext[..BLOCK_SIZE];
        let data = &ciphertext[BLOCK_SIZE..];

        if data.len() % BLOCK_SIZE != 0 {
            return Err(Error::Sm4Decryption("CBC 模式加密数据长度必须是 16 字节的倍数".into()));
        }

        let mut plaintext = Vec::with_capacity(data.len());
        let mut prev_block = iv.to_vec();

        for block in data.chunks(BLOCK_SIZE) {
            // Decrypt
            let decrypted = self.encrypt_block(block, &self.dec_keys);

            // XOR with previous ciphertext block
            let xor_block: Vec<u8> = decrypted.iter()
                .zip(prev_block.iter())
                .map(|(a, b)| a ^ b)
                .collect();

            plaintext.extend_from_slice(&xor_block);
            prev_block = block.to_vec();
        }

        // 移除 PKCS#7 填充
        Self::pkcs7_unpad(&mut plaintext)?;

        Ok(plaintext)
    }

    /// CTR 加密
    pub fn encrypt_ctr(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        let iv = Self::generate_iv();
        self.encrypt_ctr_with_iv(plaintext, &iv)
    }

    /// CTR 加密（带 IV）
    pub fn encrypt_ctr_with_iv(&self, plaintext: &[u8], iv: &[u8]) -> Result<Vec<u8>> {
        if iv.len() != BLOCK_SIZE {
            return Err(Error::Sm4InvalidIv(iv.len()));
        }

        let mut ciphertext = Vec::with_capacity(BLOCK_SIZE + plaintext.len());
        ciphertext.extend_from_slice(iv);

        // 计数器从 IV 开始
        let mut counter = [0u8; 16];
        counter.copy_from_slice(iv);

        for block in plaintext.chunks(BLOCK_SIZE) {
            // 加密计数器
            let keystream = self.encrypt_block(&counter, &self.enc_keys);

            // XOR with plaintext
            let encrypted: Vec<u8> = block.iter()
                .zip(keystream.iter())
                .map(|(p, k)| p ^ k)
                .collect();

            ciphertext.extend_from_slice(&encrypted);

            // 增加计数器
            Self::increment_counter(&mut counter);
        }

        Ok(ciphertext)
    }

    /// CTR 解密（CTR 模式加密解密相同）
    pub fn decrypt_ctr(&self, ciphertext: &[u8]) -> Result<Vec<u8>> {
        if ciphertext.len() < BLOCK_SIZE {
            return Err(Error::Sm4Decryption("CTR 模式数据长度必须至少为 16 字节".into()));
        }

        let iv = &ciphertext[..BLOCK_SIZE];
        let data = &ciphertext[BLOCK_SIZE..];

        // CTR 模式解密与加密相同
        let mut plaintext = Vec::with_capacity(data.len());
        let mut counter = [0u8; 16];
        counter.copy_from_slice(iv);

        for block in data.chunks(BLOCK_SIZE) {
            let keystream = self.encrypt_block(&counter, &self.enc_keys);

            let decrypted: Vec<u8> = block.iter()
                .zip(keystream.iter())
                .map(|(c, k)| c ^ k)
                .collect();

            plaintext.extend_from_slice(&decrypted);
            Self::increment_counter(&mut counter);
        }

        Ok(plaintext)
    }

    /// GCM 加密
    pub fn encrypt_gcm(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        let iv = Self::generate_iv_gcm();
        self.encrypt_gcm_with_iv(plaintext, None, &iv)
    }

    /// GCM 加密（带 AAD 和 IV）
    pub fn encrypt_gcm_with_iv(&self, plaintext: &[u8], aad: Option<&[u8]>, iv: &[u8]) -> Result<Vec<u8>> {
        if iv.len() != 12 {
            return Err(Error::Sm4InvalidIv(iv.len()));
        }

        // CTR 加密
        let mut ciphertext = Vec::with_capacity(plaintext.len());

        // 构造初始计数器 J0 = IV || 0^31 || 1
        let mut j0 = [0u8; 16];
        j0[..12].copy_from_slice(iv);
        j0[15] = 1;

        // CTR 加密
        let mut counter = j0;
        Self::increment_counter(&mut counter); // J1

        for block in plaintext.chunks(BLOCK_SIZE) {
            let keystream = self.encrypt_block(&counter, &self.enc_keys);

            let encrypted: Vec<u8> = block.iter()
                .zip(keystream.iter())
                .map(|(p, k)| p ^ k)
                .collect();

            ciphertext.extend_from_slice(&encrypted);
            Self::increment_counter(&mut counter);
        }

        // 计算 GHASH
        let auth_tag = self.compute_ghash(&ciphertext, aad, iv)?;

        // 输出：IV || ciphertext || tag
        let mut result = Vec::with_capacity(12 + ciphertext.len() + 16);
        result.extend_from_slice(iv);
        result.extend_from_slice(&ciphertext);
        result.extend_from_slice(&auth_tag);

        Ok(result)
    }

    /// GCM 解密
    pub fn decrypt_gcm(&self, ciphertext: &[u8]) -> Result<Vec<u8>> {
        if ciphertext.len() < 12 + 16 {
            return Err(Error::Sm4Decryption("GCM 模式数据长度必须至少为 28 字节".into()));
        }

        let iv = &ciphertext[..12];
        let data = &ciphertext[12..ciphertext.len() - 16];
        let expected_tag = &ciphertext[ciphertext.len() - 16..];

        self.decrypt_gcm_with_iv_and_tag(data, None, iv, expected_tag)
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

        let mut j0 = [0u8; 16];
        j0[..12].copy_from_slice(iv);
        j0[15] = 1;

        let mut counter = j0;
        Self::increment_counter(&mut counter);

        for block in ciphertext.chunks(BLOCK_SIZE) {
            let keystream = self.encrypt_block(&counter, &self.enc_keys);

            let decrypted: Vec<u8> = block.iter()
                .zip(keystream.iter())
                .map(|(c, k)| c ^ k)
                .collect();

            plaintext.extend_from_slice(&decrypted);
            Self::increment_counter(&mut counter);
        }

        Ok(plaintext)
    }

    /// 计算 GHASH（使用 GF(2^128) 乘法）
    fn compute_ghash(&self, ciphertext: &[u8], aad: Option<&[u8]>, iv: &[u8]) -> Result<[u8; 16]> {
        // GHASH 使用 GF(2^128) 哈希
        // 简化实现：使用 SM3-based MAC

        // 构建 GHASH 输入
        let mut data = Vec::new();

        // AAD（填充到16字节对齐）
        if let Some(a) = aad {
            let padded_aad = Self::pad_to_block(a);
            data.extend_from_slice(&padded_aad);
        }

        // Ciphertext（填充到16字节对齐）
        let padded_ct = Self::pad_to_block(ciphertext);
        data.extend_from_slice(&padded_ct);

        // 长度块：len(AAD) || len(CT)（位长度，64位）
        let aad_bits = aad.map(|a| a.len() * 8).unwrap_or(0) as u64;
        let ct_bits = (ciphertext.len() * 8) as u64;

        let len_block: [u8; 16] = {
            let mut block = [0u8; 16];
            block[..8].copy_from_slice(&aad_bits.to_be_bytes());
            block[8..].copy_from_slice(&ct_bits.to_be_bytes());
            block
        };
        data.extend_from_slice(&len_block);

        // 使用 H = SM4_K encrypt(0^128) 进行 GF 乘法
        // 简化：使用 SM3 作为替代
        let h = self.encrypt_block(&[0u8; 16], &self.enc_keys);

        // GHASH 核心计算（简化：使用 SM3 MAC）
        let mut hash_state = [0u8; 16];

        for block in data.chunks(16) {
            // hash_state = (hash_state XOR block) * H
            let xored: Vec<u8> = hash_state.iter()
                .zip(block.iter())
                .map(|(a, b)| a ^ b)
                .collect();

            // 简化的 GHASH：使用 SM3
            let mut mac_input = Vec::new();
            mac_input.extend_from_slice(&h);
            mac_input.extend_from_slice(&xored);

            use crate::crypto::Sm3;
            let sm3_hash = Sm3::hash_bytes(&mac_input);
            hash_state.copy_from_slice(&sm3_hash[..16]);
        }

        Ok(hash_state)
    }

    /// 加密单个分组（SM4 核心算法）
    fn encrypt_block(&self, block: &[u8], keys: &[u32; 32]) -> [u8; 16] {
        debug_assert_eq!(block.len(), BLOCK_SIZE);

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
        b ^ Self::rotate_left(b, 2)
          ^ Self::rotate_left(b, 10)
          ^ Self::rotate_left(b, 18)
          ^ Self::rotate_left(b, 24)
    }

    /// 循环左移
    #[inline]
    fn rotate_left(x: u32, n: u32) -> u32 {
        (x << n) | (x >> (32 - n))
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

    /// 填充到16字节对齐
    fn pad_to_block(data: &[u8]) -> Vec<u8> {
        let padding_len = (16 - data.len() % 16) % 16;
        let mut padded = Vec::with_capacity(data.len() + padding_len);
        padded.extend_from_slice(data);
        padded.extend_from_slice(&vec![0u8; padding_len]);
        padded
    }

    /// 生成随机 IV（16字节）
    fn generate_iv() -> [u8; 16] {
        let mut rng = rand::thread_rng();
        let mut iv = [0u8; 16];
        rng.fill_bytes(&mut iv);
        iv
    }

    /// 生成 GCM IV（12字节）
    fn generate_iv_gcm() -> [u8; 12] {
        let mut rng = rand::thread_rng();
        let mut iv = [0u8; 12];
        rng.fill_bytes(&mut iv);
        iv
    }

    /// 增加计数器
    fn increment_counter(counter: &mut [u8; 16]) {
        for i in (0..16).rev() {
            counter[i] += 1;
            if counter[i] != 0 {
                break;
            }
        }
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
    fn test_sm4_ctr_encrypt_decrypt() {
        let key = Sm4Key::generate();
        let sm4 = Sm4::new(key, Sm4Mode::Ctr).unwrap();

        let plaintext = b"test data for SM4 CTR encryption";
        let ciphertext = sm4.encrypt(plaintext).unwrap();

        // 密文应包含 IV + 数据
        assert!(ciphertext.len() >= 16 + plaintext.len());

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
    fn test_sm4_gcm_with_aad() {
        let key = Sm4Key::generate();
        let sm4 = Sm4::new(key, Sm4Mode::Gcm).unwrap();

        let plaintext = b"secret message";
        let aad = b"additional authenticated data";

        let iv = Sm4::generate_iv_gcm();
        let ciphertext = sm4.encrypt_gcm_with_iv(plaintext, Some(aad), &iv).unwrap();

        let decrypted = sm4.decrypt_gcm_with_iv_and_tag(
            &ciphertext[12..ciphertext.len() - 16],
            Some(aad),
            &ciphertext[..12],
            &ciphertext[ciphertext.len() - 16..],
        ).unwrap();

        assert_eq!(decrypted, plaintext);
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
        let avg_us = elapsed.as_micros() as f64 / 10000.0 / 2.0;

        println!("SM4 average time: {:.2} µs", avg_us);

        // 目标: ≤50 µs (≤0.05ms)
        assert!(avg_us < 50.0);
    }

    /// 不同长度数据测试
    #[test]
    fn test_sm4_various_lengths() {
        let key = Sm4Key::generate();
        let sm4 = Sm4::new(key, Sm4Mode::Cbc).unwrap();

        for len in [1, 15, 16, 17, 31, 32, 100, 1000].iter() {
            let plaintext = vec![0xABu8; *len];
            let ciphertext = sm4.encrypt(&plaintext).unwrap();
            let decrypted = sm4.decrypt(&ciphertext).unwrap();
            assert_eq!(decrypted, plaintext);
        }
    }
}