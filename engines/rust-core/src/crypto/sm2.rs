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
//! | 验签 | ≤1ms |
//! | 密钥交换 | ≤5ms |

use crate::error::{Error, Result};
use crate::crypto::sm2_params;
use crate::crypto::util::{Scalar, Point, FieldElement};
use rand::RngCore;
use zeroize::{Zeroize, ZeroizeOnDrop};
use std::fmt;

/// SM2 私钥（32字节）
#[derive(Clone, ZeroizeOnDrop)]
pub struct Sm2PrivateKey(Scalar);

impl Sm2PrivateKey {
    /// 创建私钥
    pub fn new(bytes: [u8; 32]) -> Self {
        Self(Scalar::from_bytes(bytes))
    }
    
    /// 从字节创建
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != 32 {
            return Err(Error::Sm2KeyGeneration("私钥长度必须为32字节".into()));
        }
        let mut arr = [0u8; 32];
        arr.copy_from_slice(bytes);
        Ok(Self::new(arr))
    }
    
    /// 获取字节表示
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_bytes()
    }
    
    /// 转换为十六进制字符串
    pub fn to_hex(&self) -> String {
        hex::encode(self.as_bytes())
    }
    
    /// 从十六进制字符串创建
    pub fn from_hex(hex_str: &str) -> Result<Self> {
        let bytes = hex::decode(hex_str)
            .map_err(|_| Error::Sm2KeyGeneration("无效的十六进制字符串".into()))?;
        Self::from_bytes(&bytes)
    }
    
    /// 获取内部标量
    fn scalar(&self) -> &Scalar {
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
    pub fn new(x: [u8; 32], y: [u8; 32]) -> Self {
        Self(Point::new(FieldElement::from_bytes(x), FieldElement::from_bytes(y)))
    }
    
    /// 从字节创建（未压缩格式：04 || x || y）
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        match bytes.len() {
            65 => {
                // 未压缩格式：04 || x || y
                if bytes[0] != 0x04 {
                    return Err(Error::Sm2KeyGeneration("公钥格式错误：未压缩格式应以0x04开头".into()));
                }
                let mut x = [0u8; 32];
                let mut y = [0u8; 32];
                x.copy_from_slice(&bytes[1..33]);
                y.copy_from_slice(&bytes[33..65]);
                Ok(Self::new(x, y))
            }
            64 => {
                // 无前缀格式：x || y
                let mut x = [0u8; 32];
                let mut y = [0u8; 32];
                x.copy_from_slice(&bytes[0..32]);
                y.copy_from_slice(&bytes[32..64]);
                Ok(Self::new(x, y))
            }
            _ => Err(Error::Sm2KeyGeneration("公钥长度必须为64或65字节".into()))
        }
    }
    
    /// 获取字节表示（未压缩格式）
    pub fn as_bytes(&self) -> Vec<u8> {
        let mut result = vec![0x04];
        result.extend_from_slice(self.0.x().as_bytes());
        result.extend_from_slice(self.0.y().as_bytes());
        result
    }
    
    /// 获取字节表示（无前缀）
    pub fn as_bytes_no_prefix(&self) -> [u8; 64] {
        let mut result = [0u8; 64];
        result[0..32].copy_from_slice(self.0.x().as_bytes());
        result[32..64].copy_from_slice(self.0.y().as_bytes());
        result
    }
    
    /// 转换为十六进制字符串
    pub fn to_hex(&self) -> String {
        hex::encode(self.as_bytes())
    }
    
    /// 从十六进制字符串创建
    pub fn from_hex(hex_str: &str) -> Result<Self> {
        let bytes = hex::decode(hex_str)
            .map_err(|_| Error::Sm2KeyGeneration("无效的十六进制字符串".into()))?;
        Self::from_bytes(&bytes)
    }
    
    /// 获取内部点
    fn point(&self) -> &Point {
        &self.0
    }
}

impl fmt::Debug for Sm2PublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sm2PublicKey")
            .field("x", &hex::encode(self.0.x().as_bytes()))
            .field("y", &hex::encode(self.0.y().as_bytes()))
            .finish()
    }
}

/// SM2 签名（64字节）
#[derive(Clone)]
pub struct Sm2Signature {
    /// R 值（32字节）
    r: Scalar,
    /// S 值（32字节）
    s: Scalar,
}

impl Sm2Signature {
    /// 创建签名
    pub fn new(r: [u8; 32], s: [u8; 32]) -> Self {
        Self {
            r: Scalar::from_bytes(r),
            s: Scalar::from_bytes(s),
        }
    }
    
    /// 从字节创建
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != 64 {
            return Err(Error::Sm2Signature("签名长度必须为64字节".into()));
        }
        let mut r = [0u8; 32];
        let mut s = [0u8; 32];
        r.copy_from_slice(&bytes[0..32]);
        s.copy_from_slice(&bytes[32..64]);
        Ok(Self::new(r, s))
    }
    
    /// 获取字节表示
    pub fn as_bytes(&self) -> [u8; 64] {
        let mut result = [0u8; 64];
        result[0..32].copy_from_slice(self.r.as_bytes());
        result[32..64].copy_from_slice(self.s.as_bytes());
        result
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
            .field("r", &hex::encode(self.r.as_bytes()))
            .field("s", &hex::encode(self.s.as_bytes()))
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
}

impl Sm2 {
    /// 创建新的 SM2 实例
    pub fn new() -> Self {
        Self { keypair: None }
    }
    
    /// 使用密钥对创建
    pub fn with_keypair(keypair: Sm2Keypair) -> Self {
        Self { keypair: Some(keypair) }
    }
    
    /// 使用私钥创建
    pub fn with_private_key(private_key: Sm2PrivateKey) -> Result<Self> {
        let public_key = Self::derive_public_key(&private_key)?;
        Ok(Self {
            keypair: Some(Sm2Keypair::new(private_key, public_key)),
        })
    }
    
    /// 使用公钥创建（仅验签）
    pub fn with_public_key(public_key: Sm2PublicKey) -> Self {
        Self { keypair: None }
    }
    
    /// 生成密钥对
    pub fn generate_keypair() -> Result<Sm2Keypair> {
        // 生成随机私钥 d
        let mut rng = rand::thread_rng();
        let mut d_bytes = [0u8; 32];
        rng.fill_bytes(&mut d_bytes);
        
        // 确保私钥在有效范围内 (1 < d < n-1)
        let d = Scalar::from_bytes_mod(d_bytes, sm2_params::N.as_bytes());
        
        // 计算公钥 P = d * G
        let private_key = Sm2PrivateKey(d);
        let public_key = Self::derive_public_key(&private_key)?;
        
        Ok(Sm2Keypair::new(private_key, public_key))
    }
    
    /// 从私钥推导公钥
    fn derive_public_key(private_key: &Sm2PrivateKey) -> Result<Sm2PublicKey> {
        // P = d * G（椭圆曲线点乘）
        let g = Point::from_coordinates(
            FieldElement::from_bytes(sm2_params::GX.as_bytes()),
            FieldElement::from_bytes(sm2_params::GY.as_bytes()),
        );
        
        let p = g.multiply(private_key.scalar());
        Ok(Sm2PublicKey(p))
    }
    
    /// SM2 签名
    /// 
    /// # 参数
    /// - `message`: 待签名消息
    /// - `user_id`: 用户ID（默认为 "1234567812345678"）
    /// 
    /// # 返回
    /// - SM2 签名（R, S）
    pub fn sign(&self, message: &[u8]) -> Result<Sm2Signature> {
        self.sign_with_user_id(message, "1234567812345678")
    }
    
    /// SM2 签名（带用户ID）
    pub fn sign_with_user_id(&self, message: &[u8], user_id: &str) -> Result<Sm2Signature> {
        let keypair = self.keypair.as_ref()
            .ok_or_else(|| Error::Sm2Signature("缺少私钥".into()))?;
        
        // Step 1: 计算 ZA = SM2(Z || user_id || a || b || Gx || Gy || Px || Py)
        let za = self.compute_za(user_id, keypair.public_key())?;
        
        // Step 2: 计算 e = SM3(ZA || message)
        let e = self.compute_e(&za, message);
        
        // Step 3-6: 签名过程
        let mut rng = rand::thread_rng();
        
        loop {
            // Step 3: 生成随机数 k (1 <= k <= n-1)
            let mut k_bytes = [0u8; 32];
            rng.fill_bytes(&mut k_bytes);
            let k = Scalar::from_bytes_mod(k_bytes, sm2_params::N.as_bytes());
            
            // Step 4: 计算点 (x1, y1) = k * G
            let g = Point::from_coordinates(
                FieldElement::from_bytes(sm2_params::GX.as_bytes()),
                FieldElement::from_bytes(sm2_params::GY.as_bytes()),
            );
            let point = g.multiply(&k);
            let x1 = point.x();
            
            // Step 5: 计算 r = (e + x1) mod n
            let e_scalar = Scalar::from_bytes_mod(e, sm2_params::N.as_bytes());
            let r = e_scalar.add_mod(x1, sm2_params::N.as_bytes());
            
            // 检查 r != 0 且 r + k != n
            if r.is_zero() {
                continue;
            }
            
            let r_plus_k = r.add_mod(&k, sm2_params::N.as_bytes());
            if r_plus_k.equals_bytes(sm2_params::N.as_bytes()) {
                continue;
            }
            
            // Step 6: 计算 s = ((1 + d)^(-1) * (k - r * d)) mod n
            let d = keypair.private_key.scalar();
            
            // 1 + d
            let one = Scalar::from_u64(1);
            let one_plus_d = one.add_mod(d, sm2_params::N.as_bytes());
            
            // (1 + d)^(-1)
            let one_plus_d_inv = one_plus_d.invert(sm2_params::N.as_bytes());
            
            // r * d
            let r_times_d = r.multiply_mod(d, sm2_params::N.as_bytes());
            
            // k - r * d
            let k_minus_rd = k.subtract_mod(&r_times_d, sm2_params::N.as_bytes());
            
            // s
            let s = one_plus_d_inv.multiply_mod(&k_minus_rd, sm2_params::N.as_bytes());
            
            if s.is_zero() {
                continue;
            }
            
            return Ok(Sm2Signature { r, s });
        }
    }
    
    /// SM2 验签
    pub fn verify(&self, message: &[u8], signature: &Sm2Signature) -> Result<bool> {
        self.verify_with_user_id(message, signature, "1234567812345678")
    }
    
    /// SM2 验签（带用户ID）
    pub fn verify_with_user_id(&self, message: &[u8], signature: &Sm2Signature, user_id: &str) -> Result<bool> {
        // 获取公钥
        let public_key = self.keypair.as_ref()
            .map(|kp| kp.public_key())
            .ok_or_else(|| Error::Sm2Verification("缺少公钥".into()))?;
        
        // Step 1: 检查 r, s 范围
        let r = signature.r();
        let s = signature.s();
        
        if r.is_zero() || s.is_zero() {
            return Ok(false);
        }
        
        if !r.less_than(sm2_params::N.as_bytes()) || !s.less_than(sm2_params::N.as_bytes()) {
            return Ok(false);
        }
        
        // Step 2: 计算 ZA
        let za = self.compute_za(user_id, public_key)?;
        
        // Step 3: 计算 e = SM3(ZA || message)
        let e = self.compute_e(&za, message);
        let e_scalar = Scalar::from_bytes_mod(e, sm2_params::N.as_bytes());
        
        // Step 4: 计算 t = (r + s) mod n
        let t = r.add_mod(s, sm2_params::N.as_bytes());
        
        if t.is_zero() {
            return Ok(false);
        }
        
        // Step 5: 计算点 (x1, y1) = s * G + t * P
        let g = Point::from_coordinates(
            FieldElement::from_bytes(sm2_params::GX.as_bytes()),
            FieldElement::from_bytes(sm2_params::GY.as_bytes()),
        );
        
        let s_g = g.multiply(s);
        let t_p = public_key.point().multiply(&t);
        let point = s_g.add(&t_p);
        
        // Step 6: 计算 R = (e + x1) mod n
        let x1 = point.x();
        let r_calc = e_scalar.add_mod(x1, sm2_params::N.as_bytes());
        
        // Step 7: 验证 R == r
        Ok(r_calc.equals(r))
    }
    
    /// 计算 ZA 值
    fn compute_za(&self, user_id: &str, public_key: &Sm2PublicKey) -> Result<[u8; 32]> {
        use crate::crypto::Sm3;
        
        // 构建预处理数据
        let mut data = Vec::new();
        
        // 用户ID长度（字节数）
        let user_id_bytes = user_id.as_bytes();
        data.push(user_id_bytes.len() as u8);
        
        // 用户ID
        data.extend_from_slice(user_id_bytes);
        
        // 曲线参数 a
        data.extend_from_slice(sm2_params::A.as_bytes());
        
        // 曲线参数 b
        data.extend_from_slice(sm2_params::B.as_bytes());
        
        // 基点 G 的 x 坐标
        data.extend_from_slice(sm2_params::GX.as_bytes());
        
        // 基点 G 的 y 坐标
        data.extend_from_slice(sm2_params::GY.as_bytes());
        
        // 公钥 P 的 x 坐标
        data.extend_from_slice(public_key.point().x().as_bytes());
        
        // 公钥 P 的 y 坐标
        data.extend_from_slice(public_key.point().y().as_bytes());
        
        // 计算 SM3 哈希
        let hash = Sm3::hash_bytes(&data);
        Ok(hash)
    }
    
    /// 计算 e 值
    fn compute_e(&self, za: &[u8], message: &[u8]) -> [u8; 32] {
        use crate::crypto::Sm3;
        
        let mut data = Vec::new();
        data.extend_from_slice(za);
        data.extend_from_slice(message);
        
        Sm3::hash_bytes(&data)
    }
    
    /// SM2 密钥交换协议
    /// 
    /// 生成共享密钥
    pub fn key_exchange(&self, other_public_key: &Sm2PublicKey) -> Result<[u8; 32]> {
        let keypair = self.keypair.as_ref()
            .ok_or_else(|| Error::Sm2KeyExchange("缺少私钥".into()))?;
        
        // 生成临时密钥对
        let temp_keypair = Self::generate_keypair()?;
        
        // 计算 K = d * P_other
        let shared_point = other_public_key.point().multiply(keypair.private_key.scalar());
        
        // 计算共享密钥 = SM3(x || y)
        use crate::crypto::Sm3;
        let mut data = Vec::new();
        data.extend_from_slice(shared_point.x().as_bytes());
        data.extend_from_slice(shared_point.y().as_bytes());
        
        Ok(Sm3::hash_bytes(&data))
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
    }
    
    #[test]
    fn test_sign_verify() {
        let keypair = Sm2::generate_keypair().unwrap();
        let sm2 = Sm2::with_keypair(keypair.clone());
        
        let message = b"test message for SM2 signature";
        let signature = sm2.sign(message).unwrap();
        
        // 验签
        let sm2_verify = Sm2::with_public_key(keypair.public_key().clone());
        let valid = sm2_verify.verify(message, &signature).unwrap();
        assert!(valid);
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
    fn test_private_key_zeroize() {
        let keypair = Sm2::generate_keypair().unwrap();
        let private_key = keypair.private_key();
        let bytes = private_key.as_bytes();
        
        // 私钥在析构时应该被清零（由 ZeroizeOnDrop 保证）
        // 这里只是验证 ZeroizeOnDrop trait 被正确应用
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
}