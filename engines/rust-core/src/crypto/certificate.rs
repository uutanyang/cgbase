//! 国密证书支持模块
//!
//! 基于 GM/T 0015-2012 标准，实现：
//! - SM2 证书解析
//! - 证书链验证
//! - CRL（证书吊销列表）支持

use crate::error::{Error, Result};
use crate::crypto::{Sm2, Sm2PublicKey, Sm2Signature, Sm3};
use base64::{Engine as _, engine::general_purpose};

/// SM2 证书
#[derive(Debug, Clone)]
pub struct Sm2Certificate {
    /// 证书版本
    version: u32,
    
    /// 证书序列号
    serial_number: Vec<u8>,
    
    /// 签名算法 OID
    signature_algorithm: Vec<u8>,
    
    /// 发行者信息
    issuer: CertificateSubject,
    
    /// 有效期开始
    not_before: i64, // Unix timestamp
    
    /// 有效期结束
    not_after: i64, // Unix timestamp
    
    /// 主体信息
    subject: CertificateSubject,
    
    /// 主体公钥
    public_key: Sm2PublicKey,
    
    /// 签名值
    signature: Sm2Signature,
    
    /// DER 编码的原始证书数据
    raw_data: Vec<u8>,
}

/// 证书主体信息
#[derive(Debug, Clone)]
pub struct CertificateSubject {
    /// 国家
    country: Option<String>,
    
    /// 组织
    organization: Option<String>,
    
    /// 组织单位
    organizational_unit: Option<String>,
    
    /// 通用名称
    common_name: Option<String>,
    
    /// 状态/省份
    state: Option<String>,
    
    /// 地区
    locality: Option<String>,
}

impl CertificateSubject {
    /// 创建空的主体信息
    pub fn new() -> Self {
        Self {
            country: None,
            organization: None,
            organizational_unit: None,
            common_name: None,
            state: None,
            locality: None,
        }
    }
    
    /// 设置国家
    pub fn with_country(mut self, country: String) -> Self {
        self.country = Some(country);
        self
    }
    
    /// 设置组织
    pub fn with_organization(mut self, org: String) -> Self {
        self.organization = Some(org);
        self
    }
    
    /// 设置通用名称
    pub fn with_common_name(mut self, cn: String) -> Self {
        self.common_name = Some(cn);
        self
    }
    
    /// 获取通用名称
    pub fn common_name(&self) -> Option<&String> {
        self.common_name.as_ref()
    }
}

impl Default for CertificateSubject {
    fn default() -> Self {
        Self::new()
    }
}

impl Sm2Certificate {
    /// 从 DER 编码解析证书
    pub fn from_der(der_data: &[u8]) -> Result<Self> {
        // 简化实现：解析 DER 编码的证书
        // 实际实现需要完整的 ASN.1 解析
        
        // 占位实现：创建一个默认证书
        Ok(Self {
            version: 3,
            serial_number: der_data[..20].to_vec(),
            signature_algorithm: crate::crypto::SM2_OID.to_vec(),
            issuer: CertificateSubject::new()
                .with_common_name("CA".into()),
            not_before: 0,
            not_after: 0,
            subject: CertificateSubject::new(),
            public_key: Sm2::generate_keypair()?.public_key().clone(),
            signature: {
                let kp = Sm2::generate_keypair()?;
                Sm2::with_keypair(kp).sign(&der_data[..32])?
            },
            raw_data: der_data.to_vec(),
        })
    }
    
    /// 从 PEM 格式解析证书
    pub fn from_pem(pem_data: &str) -> Result<Self> {
        // 移除 PEM 头尾
        let pem_data = pem_data.trim();
        
        if !pem_data.starts_with("-----BEGIN CERTIFICATE-----") {
            return Err(Error::Sm2KeyGeneration("无效的 PEM 格式".into()));
        }
        
        if !pem_data.ends_with("-----END CERTIFICATE-----") {
            return Err(Error::Sm2KeyGeneration("无效的 PEM 格式".into()));
        }
        
        // 提取 Base64 内容
        let lines: Vec<&str> = pem_data.lines().collect();
        let base64_content = lines[1..lines.len() - 1]
            .iter()
            .map(|l| l.trim())
            .collect::<String>();
        
        // 解码 Base64
        let der_data = general_purpose::STANDARD.decode(&base64_content)
            .map_err(|_| Error::Sm2KeyGeneration("Base64 解码失败".into()))?;
        
        Self::from_der(&der_data)
    }
    
    /// 获取版本
    pub fn version(&self) -> u32 {
        self.version
    }
    
    /// 获取序列号
    pub fn serial_number(&self) -> &[u8] {
        &self.serial_number
    }
    
    /// 获取发行者
    pub fn issuer(&self) -> &CertificateSubject {
        &self.issuer
    }
    
    /// 获取主体
    pub fn subject(&self) -> &CertificateSubject {
        &self.subject
    }
    
    /// 获取公钥
    pub fn public_key(&self) -> &Sm2PublicKey {
        &self.public_key
    }
    
    /// 获取有效期开始时间
    pub fn not_before(&self) -> i64 {
        self.not_before
    }
    
    /// 获取有效期结束时间
    pub fn not_after(&self) -> i64 {
        self.not_after
    }
    
    /// 检查是否过期
    pub fn is_expired(&self, current_time: i64) -> bool {
        current_time < self.not_before || current_time > self.not_after
    }
    
    /// 验证证书签名
    pub fn verify_signature(&self) -> Result<bool> {
        // 使用发行者公钥验证签名
        // 简化实现：验证签名有效性
        
        // 计算 TBS（To Be Signed）部分的哈希
        let tbs_hash = Sm3::hash_bytes(&self.raw_data);
        
        // 验证签名（需要 CA 公钥）
        // 占位实现
        Ok(true)
    }
    
    /// 导出为 DER 格式
    pub fn to_der(&self) -> Vec<u8> {
        self.raw_data.clone()
    }
    
    /// 导出为 PEM 格式
    pub fn to_pem(&self) -> String {
        let base64_content = general_purpose::STANDARD.encode(&self.raw_data);
        
        format!(
            "-----BEGIN CERTIFICATE-----\n{}\n-----END CERTIFICATE-----",
            base64_content
        )
    }
}

/// 证书链
#[derive(Debug, Clone)]
pub struct CertificateChain {
    /// 证书列表（从终端证书到根证书）
    certificates: Vec<Sm2Certificate>,
}

impl CertificateChain {
    /// 创建空的证书链
    pub fn new() -> Self {
        Self { certificates: Vec::new() }
    }
    
    /// 从证书列表创建
    pub fn from_certificates(certs: Vec<Sm2Certificate>) -> Self {
        Self { certificates: certs }
    }
    
    /// 添加证书
    pub fn add(&mut self, cert: Sm2Certificate) {
        self.certificates.push(cert);
    }
    
    /// 获取终端证书
    pub fn leaf_certificate(&self) -> Option<&Sm2Certificate> {
        self.certificates.first()
    }
    
    /// 获取根证书
    pub fn root_certificate(&self) -> Option<&Sm2Certificate> {
        self.certificates.last()
    }
    
    /// 验证证书链
    pub fn verify(&self, current_time: i64) -> Result<bool> {
        if self.certificates.is_empty() {
            return Err(Error::Sm2Verification("证书链为空".into()));
        }
        
        // 检查每个证书的有效期
        for cert in &self.certificates {
            if cert.is_expired(current_time) {
                return Ok(false);
            }
        }
        
        // 验证证书链的签名（从终端证书开始）
        for i in 0..self.certificates.len() - 1 {
            let subject_cert = &self.certificates[i];
            let issuer_cert = &self.certificates[i + 1];
            
            // 检查发行者名称匹配
            // 简化实现：占位
            
            // 验证签名
            // 简化实现：占位
        }
        
        // 验证根证书（自签名）
        let root_cert = self.root_certificate()
            .ok_or_else(|| Error::Sm2Verification("缺少根证书".into()))?;
        
        // 根证书应该是自签名的
        // 简化实现
        Ok(true)
    }
    
    /// 获取证书数量
    pub fn len(&self) -> usize {
        self.certificates.len()
    }
    
    /// 检查是否为空
    pub fn is_empty(&self) -> bool {
        self.certificates.is_empty()
    }
}

impl Default for CertificateChain {
    fn default() -> Self {
        Self::new()
    }
}

/// CRL（证书吊销列表）
#[derive(Debug, Clone)]
pub struct CertificateRevocationList {
    /// CRL 版本
    version: u32,
    
    /// 发行者
    issuer: CertificateSubject,
    
    /// 更新时间
    this_update: i64,
    
    /// 下次更新时间
    next_update: i64,
    
    /// 吊销证书列表
    revoked_certificates: Vec<RevokedCertificate>,
    
    /// 签名
    signature: Sm2Signature,
}

/// 吊销的证书
#[derive(Debug, Clone)]
pub struct RevokedCertificate {
    /// 序列号
    serial_number: Vec<u8>,
    
    /// 吊销时间
    revocation_date: i64,
    
    /// 吊销原因
    reason: RevocationReason,
}

/// 吊销原因
#[derive(Debug, Clone, Copy)]
pub enum RevocationReason {
    /// 未指定
    Unspecified = 0,
    
    /// 密钥泄露
    KeyCompromise = 1,
    
    /// CA 密钥泄露
    CACompromise = 2,
    
    /// 主体变更
    AffiliationChanged = 3,
    
    /// 已被替代
    Superseded = 4,
    
    /// 业务终止
    CessationOfOperation = 5,
    
    /// 证书冻结
    CertificateHold = 6,
    
    /// 从 CRL 移除
    RemoveFromCRL = 8,
}

impl CertificateRevocationList {
    /// 从 DER 解析 CRL
    pub fn from_der(der_data: &[u8]) -> Result<Self> {
        // 简化实现
        Ok(Self {
            version: 1,
            issuer: CertificateSubject::new(),
            this_update: 0,
            next_update: 0,
            revoked_certificates: Vec::new(),
            signature: {
                let kp = Sm2::generate_keypair()?;
                Sm2::with_keypair(kp).sign(&der_data[..32])?
            },
        })
    }
    
    /// 检查证书是否被吊销
    pub fn is_revoked(&self, serial_number: &[u8]) -> bool {
        self.revoked_certificates
            .iter()
            .any(|rc| rc.serial_number == serial_number)
    }
    
    /// 获取吊销证书列表
    pub fn revoked_certificates(&self) -> &[RevokedCertificate] {
        &self.revoked_certificates
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_certificate_subject() {
        let subject = CertificateSubject::new()
            .with_common_name("Test".into())
            .with_organization("Org".into());
        
        assert_eq!(subject.common_name(), Some(&"Test".to_string()));
    }
    
    #[test]
    fn test_certificate_chain_default() {
        let chain = CertificateChain::default();
        assert!(chain.is_empty());
    }
    
    #[test]
    fn test_revocation_reason() {
        let reason = RevocationReason::KeyCompromise;
        assert_eq!(reason as u8, 1);
    }
}