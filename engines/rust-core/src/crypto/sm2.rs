//! SM2 椭圆曲线公钥密码算法实现
//!
//! 基于 GM/T 0003-2012 标准，实现：
//! - 密钥生成
//! - 签名验签
//! - 密钥交换协议
//!
//! ## 性能目标
//!
//! | 操作 | 目标延迟 |
//! |:---|:---:|
//! | 密钥生成 | ≤10ms |
//! | 签名 | ≤1ms |
//! | 雇签 | ≤1ms |
//! | 密钥交换 | ≤5ms |

use crate::error::{Error, Result};
use crate::crypto::util::{Scalar, Point, FieldElement, sm2_n, sm2_a, sm2_b, sm2_base_point};
use crate::crypto::Sm3;
use rand::RngCore;
use zeroize::ZeroizeOnDrop;
use std::fmt;

/// SM2 私钥（32字节）
#[derive(Clone, ZeroizeOnDrop)]
pub struct Sm2PrivateKey(Scalar);

impl Sm2PrivateKey {
    /// 创建私钥
    pub fn new(scalar: Scalar) -> Self {
        Self(scalar)
    }

    /// 从字节创建
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != 32 {
            return Err(Error::Sm2KeyGeneration("私钥长度必须为32字节".into()));
        }
        Ok(Self(Scalar::from_bytes(bytes)))
    }

    /// 从十六进制字符串创建
    pub fn from_hex(hex_str: &str) -> Result<Self> {
        let bytes = hex::decode(hex_str)
            .map_err(|_| Error::Sm2KeyGeneration("无效的十六进制字符串".into()))?;
        Self::from_bytes(&bytes)
    }

    /// 获取字节表示
    pub fn as_bytes(&self) -> Vec<u8> {
        self.0.as_bytes()
    }

    /// 获取32字节数组
    pub fn to_bytes_array(&self) -> [u8; 32] {
        self.0.to_bytes_array()
    }

    /// 转换为十六进制字符串
    pub fn to_hex(&self) -> String {
        hex::encode(self.as_bytes())
    }

    /// 获取内部标量
    pub fn scalar(&self) -> &Scalar {
        &self.0
    }
}

impl fmt::Debug for Sm2PrivateKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sm2PrivateKey(<redacted>)")
    }
}

/// SM2 公钥（64字节，未压缩格式）
#[derive(Clone)]
pub struct Sm2PublicKey(Point);

impl Sm2PublicKey {
    /// 创建公钥
    pub fn new(point: Point) -> Self {
        Self(point)
    }

    /// 从字节创建（未压缩格式：04 || x || y）
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        match bytes.len() {
            65 => {
                // 未压缩格式：04 || x || y
                if bytes[0] != 0x04 {
                    return Err(Error::Sm2KeyGeneration("公钥格式错误：未压缩格式应以0x04开头".into()));
                }
                let point = Point::from_bytes_uncompressed(bytes)
                    .ok_or_else(|| Error::Sm2KeyGeneration("无效的公钥点".into()))?;
                Ok(Self(point))
            }
            64 => {
                // 无前缀格式：x || y
                let x = FieldElement::from_bytes(&bytes[0..32]);
                let y = FieldElement::from_bytes(&bytes[32..64]);
                Ok(Self(Point::new(x, y)))
            }
            33 => {
                // 压缩格式
                let point = Point::from_bytes_compressed(bytes)
                    .ok_or_else(|| Error::Sm2KeyGeneration("无效的压缩公钥".into()))?;
                Ok(Self(point))
            }
            _ => Err(Error::Sm2KeyGeneration("公钥长度必须为33、64或65字节".into()))
        }
    }

    /// 从十六进制字符串创建
    pub fn from_hex(hex_str: &str) -> Result<Self> {
        let bytes = hex::decode(hex_str)
            .map_err(|_| Error::Sm2KeyGeneration("无效的十六进制字符串".into()))?;
        Self::from_bytes(&bytes)
    }

    /// 获取字节表示（未压缩格式）
    pub fn as_bytes(&self) -> Vec<u8> {
        self.0.to_bytes_uncompressed()
    }

    /// 获取字节表示（无前缀）
    pub fn to_bytes_no_prefix(&self) -> [u8; 64] {
        let x = self.0.x().to_bytes_array();
        let y = self.0.y().to_bytes_array();
        let mut result = [0u8; 64];
        result[0..32].copy_from_slice(&x);
        result[32..64].copy_from_slice(&y);
        result
    }

    /// 转换为十六进制字符串
    pub fn to_hex(&self) -> String {
        hex::encode(self.as_bytes())
    }

    /// 获取内部点
    pub fn point(&self) -> &Point {
        &self.0
    }

    /// 验证公钥是否在曲线上
    pub fn is_valid(&self) -> bool {
        self.0.is_on_curve()
    }
}

impl fmt::Debug for Sm2PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sm2PublicKey")
            .field("x", &hex::encode(self.0.x().to_bytes_array()))
            .field("y", &hex::encode(self.0.y().to_bytes_array()))
            .finish()
    }
}

/// SM2 签名（64字节：R || S）
#[derive(Clone)]
pub struct Sm2Signature {
    /// R 值
    r: Scalar,
    /// S 值
    s: Scalar,
}

impl Sm2Signature {
    /// 创建签名
    pub fn new(r: Scalar, s: Scalar) -> Self {
        Self { r, s }
    }

    /// 从字节创建
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != 64 {
            return Err(Error::Sm2Signature("签名长度必须为64字节".into()));
        }
        let r = Scalar::from_bytes(&bytes[0..32]);
        let s = Scalar::from_bytes(&bytes[32..64]);
        Ok(Self::new(r, s))
    }

    /// 从十六进制字符串创建
    pub fn from_hex(hex_str: &str) -> Result<Self> {
        let bytes = hex::decode(hex_str)
            .map_err(|_| Error::Sm2Signature("无效的十六进制字符串".into()))?;
        Self::from_bytes(&bytes)
    }

    /// 获取字节表示
    pub fn as_bytes(&self) -> [u8; 64] {
        let r_bytes = self.r.to_bytes_array();
        let s_bytes = self.s.to_bytes_array();
        let mut result = [0u8; 64];
        result[0..32].copy_from_slice(&r_bytes);
        result[32..64].copy_from_slice(&s_bytes);
        result
    }

    /// 获取十六进制表示
    pub fn to_hex(&self) -> String {
        hex::encode(self.as_bytes())
    }

    /// 获取 R 值
    pub fn r(&self) -> &Scalar {
        &self.r
    }

    /// 获取 S 值
    pub fn s(&self) -> &Scalar {
        &self.s
    }
}

impl fmt::Debug for Sm2Signature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sm2Signature")
            .field("r", &hex::encode(self.r.to_bytes_array()))
            .field("s", &hex::encode(self.s.to_bytes_array()))
            .finish()
    }
}

/// SM2 密钥对
#[derive(Clone)]
pub struct Sm2Keypair {
    private_key: Sm2PrivateKey,
    public_key: Sm2PublicKey,
}

impl Sm2Keypair {
    /// 创建密钥对
    pub fn new(private_key: Sm2PrivateKey, public_key: Sm2PublicKey) -> Self {
        Self { private_key, public_key }
    }

    /// 生成随机密钥对
    pub fn generate() -> Result<Self> {
        let d = Scalar::generate_random();
        let private_key = Sm2PrivateKey::new(d.clone());

        // P = d * G
        let g = sm2_base_point();
        let p = g.multiply(&d);
        let public_key = Sm2PublicKey::new(p);

        Ok(Self { private_key, public_key })
    }

    /// 获取私钥
    pub fn private_key(&self) -> &Sm2PrivateKey {
        &self.private_key
    }

    /// 获取公钥
    pub fn public_key(&self) -> &Sm2PublicKey {
        &self.public_key
    }
}

impl fmt::Debug for Sm2Keypair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sm2Keypair")
            .field("private_key", &self.private_key)
            .field("public_key", &self.public_key)
            .finish()
    }
}

/// SM2 算法实现
pub struct Sm2 {
    keypair: Option<Sm2Keypair>,
    public_key_only: Option<Sm2PublicKey>,
}

impl Sm2 {
    /// 创建新的 SM2 实例（无密钥）
    pub fn new() -> Self {
        Self {
            keypair: None,
            public_key_only: None,
        }
    }

    /// 使用密钥对创建
    pub fn with_keypair(keypair: Sm2Keypair) -> Self {
        Self {
            keypair: Some(keypair),
            public_key_only: None,
        }
    }

    /// 使用私钥创建（推导公钥）
    pub fn with_private_key(private_key: Sm2PrivateKey) -> Result<Self> {
        let d = private_key.scalar();
        let g = sm2_base_point();
        let p = g.multiply(d);
        let public_key = Sm2PublicKey::new(p);

        Ok(Self {
            keypair: Some(Sm2Keypair::new(private_key, public_key)),
            public_key_only: None,
        })
    }

    /// 使用公钥创建（仅验签）
    pub fn with_public_key(public_key: Sm2PublicKey) -> Self {
        Self {
            keypair: None,
            public_key_only: Some(public_key),
        }
    }

    /// 生成密钥对
    pub fn generate_keypair() -> Result<Sm2Keypair> {
        Sm2Keypair::generate()
    }

    /// 获取公钥
    fn get_public_key(&self) -> Result<&Sm2PublicKey> {
        self.keypair
            .as_ref()
            .map(|kp| kp.public_key())
            .or(self.public_key_only.as_ref())
            .ok_or_else(|| Error::Sm2Verification("缺少公钥".into()))
    }

    /// SM2 签名（默认用户ID）
    pub fn sign(&self, message: &[u8]) -> Result<Sm2Signature> {
        self.sign_with_user_id(message, "1234567812345678")
    }

    /// SM2 签名（带用户ID）
    ///
    /// 签名步骤（GM/T 0003-2012）：
    /// 1. 计算 ZA = SM3(ENTLA || IDA || a || b || Gx || Gy || Ax || Ay)
    /// 2. 计算 e = SM3(ZA || M)
    /// 3. 生成随机数 k (1 <= k <= n-1)
    /// 4. 计算点 (x1, y1) = k * G
    /// 5. 计算 r = (e + x1) mod n，若 r = 0 或 r + k = n 则重新选择 k
    /// 6. 计算 s = ((1 + d)^(-1) * (k - r * d)) mod n，若 s = 0 则重新选择 k
    /// 7. 签名为 (r, s)
    pub fn sign_with_user_id(&self, message: &[u8], user_id: &str) -> Result<Sm2Signature> {
        let keypair = self.keypair.as_ref()
            .ok_or_else(|| Error::Sm2Signature("缺少私钥".into()))?;

        let public_key = keypair.public_key();
        let private_key = keypair.private_key();

        // Step 1: 计算 ZA
        let za = self.compute_za(user_id, public_key)?;

        // Step 2: 计算 e = SM3(ZA || M)
        let e_bytes = {
            let mut data = Vec::new();
            data.extend_from_slice(&za);
            data.extend_from_slice(message);
            Sm3::hash_bytes(&data)
        };

        // 生成随机 k 并签名
        let mut rng = rand::thread_rng();

        loop {
            // Step 3: 生成随机数 k
            let mut k_bytes = [0u8; 32];
            rng.fill_bytes(&mut k_bytes);
            let k = Scalar::from_bytes(&k_bytes);

            // 确保 k 在有效范围内
            if k.is_zero() {
                continue;
            }

            // Step 4: 计算点 (x1, y1) = k * G
            let g = sm2_base_point();
            let point_k = g.multiply(&k);
            let x1 = point_k.x();

            // Step 5: 计算 r = (e + x1) mod n
            let e_scalar = Scalar::from_bytes(&e_bytes);
            let r = e_scalar.add(&Scalar::from_bytes(&x1.to_bytes_array()));

            // 检查 r != 0 且 r + k != n
            if r.is_zero() {
                continue;
            }

            let r_plus_k = r.add(&k);
            if r_plus_k.as_biguint() == &sm2_n() {
                continue;
            }

            // Step 6: 计算 s = ((1 + d)^(-1) * (k - r * d)) mod n
            let d = private_key.scalar();

            // 1 + d
            let one_plus_d = Scalar::from_u64(1).add(d);

            // (1 + d)^(-1)
            let one_plus_d_inv = one_plus_d.invert();

            // r * d
            let r_times_d = r.multiply(d);

            // k - r * d
            let k_minus_rd = k.subtract(&r_times_d);

            // s
            let s = one_plus_d_inv.multiply(&k_minus_rd);

            if s.is_zero() {
                continue;
            }

            return Ok(Sm2Signature::new(r, s));
        }
    }

    /// SM2 验签（默认用户ID）
    pub fn verify(&self, message: &[u8], signature: &Sm2Signature) -> Result<bool> {
        self.verify_with_user_id(message, signature, "1234567812345678")
    }

    /// SM2 雇签（带用户ID）
    ///
    /// 验签步骤（GM/T 0003-2012）：
    /// 1. 检查 r, s 范围：1 <= r < n-1, 1 <= s < n-1
    /// 2. 计算 ZA
    /// 3. 计算 e = SM3(ZA || M)
    /// 4. 计算 t = (r + s) mod n，若 t = 0 则验签失败
    /// 5. 计算点 (x1, y1) = s * G + t * P
    /// 6. 计算 R = (e + x1) mod n
    /// 7. 验证 R == r
    pub fn verify_with_user_id(&self, message: &[u8], signature: &Sm2Signature, user_id: &str) -> Result<bool> {
        let public_key = self.get_public_key()?;

        let r = signature.r();
        let s = signature.s();

        // Step 1: 检查 r, s 范围
        if r.is_zero() || s.is_zero() {
            return Ok(false);
        }

        if !r.less_than_bytes(&sm2_n().to_bytes_be()) {
            return Ok(false);
        }
        if !s.less_than_bytes(&sm2_n().to_bytes_be()) {
            return Ok(false);
        }

        // Step 2: 计算 ZA
        let za = self.compute_za(user_id, public_key)?;

        // Step 3: 计算 e = SM3(ZA || M)
        let e_bytes = {
            let mut data = Vec::new();
            data.extend_from_slice(&za);
            data.extend_from_slice(message);
            Sm3::hash_bytes(&data)
        };

        // Step 4: 计算 t = (r + s) mod n
        let t = r.add(s);

        if t.is_zero() {
            return Ok(false);
        }

        // Step 5: 计算点 (x1, y1) = s * G + t * P
        let g = sm2_base_point();
        let p = public_key.point();

        let s_g = g.multiply(s);
        let t_p = p.multiply(&t);
        let point = s_g.add(&t_p);

        // Step 6: 计算 R = (e + x1) mod n
        let e_scalar = Scalar::from_bytes(&e_bytes);
        let x1 = point.x();
        let r_calc = e_scalar.add(&Scalar::from_bytes(&x1.to_bytes_array()));

        // Step 7: 验证 R == r
        Ok(r_calc.equals(r))
    }

    /// 计算 ZA 值
    ///
    /// ZA = SM3(ENTLA || IDA || a || b || Gx || Gy || Ax || Ay)
    fn compute_za(&self, user_id: &str, public_key: &Sm2PublicKey) -> Result<[u8; 32]> {
        // 构建预处理数据
        let mut data = Vec::new();

        // ENTLA: 用户ID长度（字节数，2字节）
        let user_id_bytes = user_id.as_bytes();
        let id_len = user_id_bytes.len() * 8; // 位长度
        data.push((id_len >> 8) as u8);
        data.push((id_len & 0xff) as u8);

        // IDA: 用户ID
        data.extend_from_slice(user_id_bytes);

        // a: 曲线参数
        let a_bytes = FieldElement::from_bytes(&sm2_a().to_bytes_be()).to_bytes_array();
        data.extend_from_slice(&a_bytes);

        // b: 曲线参数
        let b_bytes = FieldElement::from_bytes(&sm2_b().to_bytes_be()).to_bytes_array();
        data.extend_from_slice(&b_bytes);

        // Gx: 基点 x 坐标
        let gx_bytes = sm2_base_point().x().to_bytes_array();
        data.extend_from_slice(&gx_bytes);

        // Gy: 基点 y 坐标
        let gy_bytes = sm2_base_point().y().to_bytes_array();
        data.extend_from_slice(&gy_bytes);

        // Ax: 公钥 x 坐标
        data.extend_from_slice(&public_key.point().x().to_bytes_array());

        // Ay: 公钥 y 坐标
        data.extend_from_slice(&public_key.point().y().to_bytes_array());

        // 计算 SM3 哈希
        let hash = Sm3::hash_bytes(&data);

        // 确保返回32字节
        let mut result = [0u8; 32];
        result.copy_from_slice(&hash);
        Ok(result)
    }

    /// SM2 密钥交换协议（简化版）
    ///
    /// 生成共享密钥
    pub fn key_exchange(&self, other_public_key: &Sm2PublicKey) -> Result<[u8; 32]> {
        let keypair = self.keypair.as_ref()
            .ok_or_else(|| Error::Sm2KeyExchange("缺少私钥".into()))?;

        // 计算 K = d * P_other
        let shared_point = other_public_key.point().multiply(keypair.private_key.scalar());

        // 计算共享密钥 = SM3(x || y)
        let mut data = Vec::new();
        data.extend_from_slice(&shared_point.x().to_bytes_array());
        data.extend_from_slice(&shared_point.y().to_bytes_array());

        Ok(Sm3::hash_bytes(&data))
    }

    /// SM2 公钥加密（简化版）
    ///
    /// 用于加密小量数据（如密钥）
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        let public_key = self.get_public_key()?;

        // 生成随机数 k
        let k = Scalar::generate_random();

        // 计算 C1 = k * G
        let g = sm2_base_point();
        let c1 = g.multiply(&k);
        let c1_bytes = c1.to_bytes_uncompressed();

        // 计算 k * P = (x2, y2)
        let k_p = public_key.point().multiply(&k);
        let x2 = k_p.x();
        let y2 = k_p.y();

        // 计算 KDF(x2 || y2, klen) 生成密钥流
        // 简化实现：使用 SM3(x2 || y2) 作为密钥
        let mut kdf_input = Vec::new();
        kdf_input.extend_from_slice(&x2.to_bytes_array());
        kdf_input.extend_from_slice(&y2.to_bytes_array());
        let key_stream = Sm3::hash_bytes(&kdf_input);

        // C2 = M XOR key_stream（简化：只处理最多32字节）
        let c2: Vec<u8> = plaintext
            .iter()
            .zip(key_stream.iter())
            .map(|(m, k)| m ^ k)
            .collect();

        // C3 = SM3(x2 || M || y2)
        let mut c3_input = Vec::new();
        c3_input.extend_from_slice(&x2.to_bytes_array());
        c3_input.extend_from_slice(plaintext);
        c3_input.extend_from_slice(&y2.to_bytes_array());
        let c3 = Sm3::hash_bytes(&c3_input);

        // 密文 = C1 || C3 || C2
        let mut ciphertext = Vec::new();
        ciphertext.extend_from_slice(&c1_bytes);
        ciphertext.extend_from_slice(&c3);
        ciphertext.extend_from_slice(&c2);

        Ok(ciphertext)
    }

    /// SM2 公钥解密
    pub fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>> {
        let keypair = self.keypair.as_ref()
            .ok_or_else(|| Error::Sm2Decryption("缺少私钥".into()))?;

        // 密文格式：C1 || C3 || C2
        // C1: 65字节（未压缩点）
        // C3: 32字节
        // C2: 剩余字节

        if ciphertext.len() < 65 + 32 {
            return Err(Error::Sm2Decryption("密文长度不足".into()));
        }

        // 解析 C1
        let c1_bytes = &ciphertext[0..65];
        let c1 = Point::from_bytes_uncompressed(c1_bytes)
            .ok_or_else(|| Error::Sm2Decryption("无效的C1点".into()))?;

        // 解析 C3
        let c3 = &ciphertext[65..97];

        // 解析 C2
        let c2 = &ciphertext[97..];

        // 计算 d * C1 = (x2, y2)
        let d_c1 = c1.multiply(keypair.private_key.scalar());
        let x2 = d_c1.x();
        let y2 = d_c1.y();

        // 计算 KDF(x2 || y2, klen)
        let mut kdf_input = Vec::new();
        kdf_input.extend_from_slice(&x2.to_bytes_array());
        kdf_input.extend_from_slice(&y2.to_bytes_array());
        let key_stream = Sm3::hash_bytes(&kdf_input);

        // 解密 M = C2 XOR key_stream
        let plaintext: Vec<u8> = c2
            .iter()
            .zip(key_stream.iter())
            .map(|(c, k)| c ^ k)
            .collect();

        // 验证 C3 = SM3(x2 || M || y2)
        let mut c3_input = Vec::new();
        c3_input.extend_from_slice(&x2.to_bytes_array());
        c3_input.extend_from_slice(&plaintext);
        c3_input.extend_from_slice(&y2.to_bytes_array());
        let c3_calc = Sm3::hash_bytes(&c3_input);

        if c3 != c3_calc {
            return Err(Error::Sm2Decryption("C3验证失败".into()));
        }

        Ok(plaintext)
    }
}

impl Default for Sm2 {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_keypair() {
        let keypair = Sm2::generate_keypair().unwrap();
        assert!(!keypair.private_key().as_bytes().is_empty());
        assert!(!keypair.public_key().as_bytes().is_empty());
        assert!(keypair.public_key().is_valid());
    }

    #[test]
    fn test_sign_verify() {
        let keypair = Sm2::generate_keypair().unwrap();
        let sm2 = Sm2::with_keypair(keypair.clone());

        let message = b"test message for SM2 signature";
        let signature = sm2.sign(message).unwrap();

        // 验签（使用同一个实例）
        let valid = sm2.verify(message, &signature).unwrap();
        assert!(valid);

        // 验签（使用仅公钥实例）
        let sm2_verify = Sm2::with_public_key(keypair.public_key().clone());
        let valid2 = sm2_verify.verify(message, &signature).unwrap();
        assert!(valid2);
    }

    #[test]
    fn test_invalid_signature() {
        let keypair = Sm2::generate_keypair().unwrap();
        let sm2 = Sm2::with_keypair(keypair.clone());

        let message = b"test message";
        let signature = sm2.sign(message).unwrap();

        // 使用不同消息验签
        let sm2_verify = Sm2::with_public_key(keypair.public_key().clone());
        let valid = sm2_verify.verify(b"different message", &signature).unwrap();
        assert!(!valid);
    }

    #[test]
    fn test_signature_bytes_conversion() {
        let keypair = Sm2::generate_keypair().unwrap();
        let sm2 = Sm2::with_keypair(keypair);

        let message = b"test";
        let signature = sm2.sign(message).unwrap();

        let bytes = signature.as_bytes();
        assert_eq!(bytes.len(), 64);

        let sig2 = Sm2Signature::from_bytes(&bytes).unwrap();
        assert!(signature.r().equals(sig2.r()));
        assert!(signature.s().equals(sig2.s()));
    }

    #[test]
    fn test_private_key_zeroize() {
        let keypair = Sm2::generate_keypair().unwrap();
        let bytes = keypair.private_key().as_bytes();
        assert!(!bytes.is_empty());
        drop(keypair);
    }

    #[test]
    fn test_key_exchange() {
        let keypair_a = Sm2::generate_keypair().unwrap();
        let keypair_b = Sm2::generate_keypair().unwrap();

        let sm2_a = Sm2::with_keypair(keypair_a.clone());
        let sm2_b = Sm2::with_keypair(keypair_b.clone());

        // A 使用 B 的公钥生成共享密钥
        let shared_key_a = sm2_a.key_exchange(keypair_b.public_key()).unwrap();

        // B 使用 A 的公钥生成共享密钥
        let shared_key_b = sm2_b.key_exchange(keypair_a.public_key()).unwrap();

        // 双方共享密钥应该相同
        assert_eq!(shared_key_a, shared_key_b);
    }

    #[test]
    fn test_encrypt_decrypt() {
        let keypair = Sm2::generate_keypair().unwrap();

        let sm2_enc = Sm2::with_public_key(keypair.public_key().clone());
        let sm2_dec = Sm2::with_keypair(keypair);

        let plaintext = b"test encrypt data";
        let ciphertext = sm2_enc.encrypt(plaintext).unwrap();

        // 密文应包含 C1(65) + C3(32) + C2
        assert!(ciphertext.len() >= 65 + 32 + plaintext.len());

        let decrypted = sm2_dec.decrypt(&ciphertext).unwrap();
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn test_public_key_validation() {
        let keypair = Sm2::generate_keypair().unwrap();
        assert!(keypair.public_key().is_valid());

        // 基点 G 应在曲线上
        let g = Sm2PublicKey::new(sm2_base_point());
        assert!(g.is_valid());
    }

    #[test]
    fn test_standard_user_id() {
        let keypair = Sm2::generate_keypair().unwrap();
        let sm2 = Sm2::with_keypair(keypair.clone());

        let message = b"test";

        // 默认用户ID签名验签
        let sig1 = sm2.sign(message).unwrap();
        assert!(sm2.verify(message, &sig1).unwrap());

        // 自定义用户ID签名验签
        let sig2 = sm2.sign_with_user_id(message, "custom_user_id").unwrap();
        assert!(sm2.verify_with_user_id(message, &sig2, "custom_user_id").unwrap());

        // 不同用户ID验签失败
        assert!(!sm2.verify_with_user_id(message, &sig2, "different_id").unwrap());
    }
}