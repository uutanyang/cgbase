//! 国密算法模块
//!
//! 纯 Rust 实现 SM2/SM3/SM4 国密算法，不依赖 OpenSSL。
//!
//! ## 模块结构
//!
//! - `sm2` - SM2 签名验签、密钥交换、公钥加密
//! - `sm3` - SM3 哈希、HMAC-SM3
//! - `sm4` - SM4-ECB/CBC/CTR/GCM 加解密
//! - `util` - 椭圆曲线数学运算工具
//! - `certificate` - 国密证书解析验证
//!
//! ## 性能指标
//!
//! | 算法 | 目标延迟 | 说明 |
//! |:---|:---:|:---|
//! | SM4 加解密 | ≤0.05ms | 单次操作 |
//! | SM3 哈希 | ≤0.1ms | 单次操作 |
//! | SM2 签名 | ≤1ms | 单次签名 |
//! | SM2 验签 | ≤1ms | 单次验签 |
//!
//! ## 使用示例
//!
//! ```rust,ignore
//! use cgbase_core::crypto::{Sm2, Sm3, Sm4, Sm4Mode};
//!
//! // SM2 密钥生成与签名
//! let keypair = Sm2::generate_keypair()?;
//! let sm2 = Sm2::with_keypair(keypair);
//! let signature = sm2.sign("message")?;
//! let valid = sm2.verify("message", &signature)?;
//!
//! // SM3 哈希计算
//! let hash = Sm3::hash("data");
//!
//! // SM4 加解密
//! let sm4 = Sm4::generate(Sm4Mode::Cbc);
//! let encrypted = sm4.encrypt("plaintext")?;
//! let decrypted = sm4.decrypt(&encrypted)?;
//! ```

mod sm2;
mod sm3;
mod sm4;
mod certificate;
mod util;

pub use sm2::{Sm2, Sm2Keypair, Sm2PublicKey, Sm2PrivateKey, Sm2Signature};
pub use sm3::{Sm3, Sm3Hmac};
pub use sm4::{Sm4, Sm4Mode, Sm4Key};
pub use certificate::{Sm2Certificate, CertificateChain};
pub use util::{Scalar, Point, FieldElement, sm2_base_point, sm2_p, sm2_n, sm2_a, sm2_b, SM2_H};

/// 国密算法版本标识
pub const GM_VERSION: &str = "GM/T 0003-2012";

/// SM2 算法 OID
pub const SM2_OID: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x01];

/// SM3 算法 OID
pub const SM3_OID: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02];

/// SM4 算法 OID
pub const SM4_OID: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x03];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sm2_generate_keypair() {
        let keypair = Sm2::generate_keypair().unwrap();
        assert!(!keypair.private_key().as_bytes().is_empty());
        assert!(!keypair.public_key().as_bytes().is_empty());
        assert!(keypair.public_key().is_valid());
    }

    #[test]
    fn test_sm3_hash() {
        let hash = Sm3::hash("abc");
        assert_eq!(hash.len(), 32);
        let expected_hex = "66c7f0f462eeedd9d1f2d46bdc10e4e24167c4875cf2f7a2297da02b8f4ba8e0";
        assert_eq!(hex::encode(hash), expected_hex);
    }

    #[test]
    fn test_sm4_generate_key() {
        let sm4 = Sm4::generate(Sm4Mode::Cbc);
        assert_eq!(sm4.key().as_bytes().len(), 16);
    }

    #[test]
    fn test_sm2_sign_verify() {
        let keypair = Sm2::generate_keypair().unwrap();
        let sm2 = Sm2::with_keypair(keypair.clone());

        let message = b"test message for SM2 signature";
        let signature = sm2.sign(message).unwrap();

        let sm2_verify = Sm2::with_public_key(keypair.public_key().clone());
        let valid = sm2_verify.verify(message, &signature).unwrap();
        assert!(valid);
    }

    #[test]
    fn test_sm4_cbc_encrypt_decrypt() {
        let sm4 = Sm4::generate(Sm4Mode::Cbc);
        let plaintext = b"test data for SM4 CBC encryption";
        let ciphertext = sm4.encrypt(plaintext).unwrap();
        let decrypted = sm4.decrypt(&ciphertext).unwrap();
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn test_sm4_gcm_encrypt_decrypt() {
        let sm4 = Sm4::generate(Sm4Mode::Gcm);
        let plaintext = b"test data for SM4 GCM encryption";
        let ciphertext = sm4.encrypt(plaintext).unwrap();
        let decrypted = sm4.decrypt(&ciphertext).unwrap();
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn test_hmac_sm3() {
        let key = b"test_key";
        let data = b"test_data";
        let hmac = Sm3Hmac::hmac(key, data);
        assert_eq!(hmac.len(), 32);
    }

    #[test]
    fn test_sm2_key_exchange() {
        let keypair_a = Sm2::generate_keypair().unwrap();
        let keypair_b = Sm2::generate_keypair().unwrap();

        let sm2_a = Sm2::with_keypair(keypair_a.clone());
        let sm2_b = Sm2::with_keypair(keypair_b.clone());

        let shared_a = sm2_a.key_exchange(keypair_b.public_key()).unwrap();
        let shared_b = sm2_b.key_exchange(keypair_a.public_key()).unwrap();

        assert_eq!(shared_a, shared_b);
    }
}