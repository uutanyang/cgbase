//! TDE 核心引擎模块
//!
//! 字段级透明加密引擎，提供透明的加解密功能。

use crate::error::{Error, Result};
use crate::crypto::{Sm4, Sm4Key, Sm4Mode};
use crate::tde::{
    EncryptionPolicy, FieldEncryptionConfig, EncryptionRegistry,
    KeyProvider, KeyId, KeyVersion,
    TdeAuditLog, AuditEventType, AuditResult,
};
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

/// 加密后的字段值
#[derive(Debug, Clone)]
pub struct EncryptedField {
    /// 加密后的数据
    ciphertext: Vec<u8>,
    
    /// 密钥版本标签
    key_version: String,
    
    /// 加密算法
    algorithm: String,
    
    /// 加密时间
    encrypted_at: i64,
}

impl EncryptedField {
    /// 获取密文
    pub fn ciphertext(&self) -> &[u8] {
        &self.ciphertext
    }
    
    /// 获取密钥版本
    pub fn key_version(&self) -> &str {
        &self.key_version
    }
    
    /// 获取算法
    pub fn algorithm(&self) -> &str {
        &self.algorithm
    }
    
    /// 转换为存储格式（带版本前缀）
    pub fn to_storage_format(&self) -> Vec<u8> {
        let mut result = Vec::new();
        
        // 版本长度（1字节）
        result.push(self.key_version.len() as u8);
        
        // 版本字符串
        result.extend_from_slice(self.key_version.as_bytes());
        
        // 密文
        result.extend_from_slice(&self.ciphertext);
        
        result
    }
    
    /// 从存储格式解析
    pub fn from_storage_format(data: &[u8]) -> Result<Self> {
        if data.is_empty() {
            return Err(Error::Sm4Decryption("加密数据格式错误".into()));
        }
        
        let version_len = data[0] as usize;
        if data.len() < 1 + version_len {
            return Err(Error::Sm4Decryption("加密数据格式错误".into()));
        }
        
        let key_version = String::from_utf8_lossy(&data[1..1 + version_len]).to_string();
        let ciphertext = data[1 + version_len..].to_vec();
        
        Ok(Self {
            ciphertext,
            key_version,
            algorithm: crate::tde::ENCRYPTION_ALGORITHM.to_string(),
            encrypted_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64,
        })
    }
}

/// TDE 加密引擎
pub struct TdeEngine {
    /// 加密字段注册表
    registry: EncryptionRegistry,
    
    /// 密钥提供者
    key_provider: Arc<dyn KeyProvider>,
    
    /// 审计日志
    audit_log: Arc<Mutex<TdeAuditLog>>,
    
    /// SM4 加密器缓存
    sm4_encryptors: HashMap<String, Sm4>,
    
    /// 是否启用懒解密
    lazy_decryption: bool,
    
    /// 是否启用审计
    audit_enabled: bool,
}

impl TdeEngine {
    /// 创建 TDE 引擎
    pub fn new(key_provider: Arc<dyn KeyProvider>) -> Self {
        Self {
            registry: EncryptionRegistry::new(),
            key_provider,
            audit_log: Arc::new(Mutex::new(TdeAuditLog::new(10000))),
            sm4_encryptors: HashMap::new(),
            lazy_decryption: true,
            audit_enabled: true,
        }
    }
    
    /// 注册加密字段
    pub fn register_field(&mut self, config: FieldEncryptionConfig) {
        self.registry.register(config);
    }
    
    /// 注销加密字段
    pub fn unregister_field(&mut self, table_name: &str, field_name: &str) {
        self.registry.unregister(table_name, field_name);
    }
    
    /// 检查字段是否需要加密
    pub fn is_encrypted(&self, table_name: &str, field_name: &str) -> bool {
        self.registry.is_encrypted(table_name, field_name)
    }
    
    /// 获取字段配置
    pub fn get_field_config(&self, table_name: &str, field_name: &str) -> Option<&FieldEncryptionConfig> {
        self.registry.get(table_name, field_name)
    }
    
    /// 加密字段值
    pub fn encrypt_field(
        &mut self,
        table_name: &str,
        field_name: &str,
        plaintext: &str,
        user_id: &str,
        trace_id: &str,
    ) -> Result<EncryptedField> {
        // 检查字段是否需要加密
        let config = self.registry.get(table_name, field_name)
            .ok_or_else(|| Error::Sm4Encryption(format!("字段 {}.{} 未配置加密", table_name, field_name)))?;
        
        if !config.is_enabled() {
            // 字段未启用加密，返回原始值
            let encrypted_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs() as i64;
            
            return Ok(EncryptedField {
                ciphertext: plaintext.as_bytes().to_vec(),
                key_version: "plaintext".to_string(),
                algorithm: "none".to_string(),
                encrypted_at,
            });
        }
        
        // 获取密钥
        let key_id = KeyId::new(config.key_id());
        let encrypted_key = self.key_provider.get_current_key(&key_id)?;
        
        // 获取或创建 SM4 加密器
        let sm4 = self.get_or_create_encryptor(&encrypted_key)?;
        
        // 加密
        let ciphertext = sm4.encrypt(plaintext.as_bytes())?;
        
        // 记录审计日志
        if self.audit_enabled {
            self.audit_log.lock().unwrap().log_encrypt(
                table_name,
                field_name,
                config.key_id(),
                config.key_version(),
                user_id,
                AuditResult::Success,
                "加密成功",
                trace_id,
            )?;
        }
        
        let encrypted_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        
        Ok(EncryptedField {
            ciphertext,
            key_version: encrypted_key.version().version().to_string(),
            algorithm: crate::tde::ENCRYPTION_ALGORITHM.to_string(),
            encrypted_at,
        })
    }
    
    /// 解密字段值
    pub fn decrypt_field(
        &mut self,
        table_name: &str,
        field_name: &str,
        encrypted: &EncryptedField,
        user_id: &str,
        trace_id: &str,
    ) -> Result<String> {
        // 检查是否为明文
        if encrypted.key_version() == "plaintext" {
            return Ok(String::from_utf8_lossy(encrypted.ciphertext()).to_string());
        }
        
        // 获取字段配置
        let config = self.registry.get(table_name, field_name)
            .ok_or_else(|| Error::Sm4Decryption(format!("字段 {}.{} 未配置加密", table_name, field_name)))?;
        
        // 获取密钥（支持懒解密）
        let key_id = KeyId::new(config.key_id());
        let version = encrypted.key_version();
        let encrypted_key = if self.lazy_decryption {
            self.key_provider.get_key(&key_id, version)
        } else {
            self.key_provider.get_current_key(&key_id)
        }?;
        
        // 获取或创建 SM4 解密器
        let sm4 = self.get_or_create_encryptor(&encrypted_key)?;
        
        // 解密
        let plaintext_bytes = sm4.decrypt(encrypted.ciphertext())?;
        let plaintext = String::from_utf8(plaintext_bytes)
            .map_err(|_| Error::Sm4Decryption("解密结果非 UTF-8".into()))?;
        
        // 记录审计日志
        if self.audit_enabled {
            self.audit_log.lock().unwrap().log_decrypt(
                table_name,
                field_name,
                config.key_id(),
                version,
                user_id,
                AuditResult::Success,
                "解密成功",
                trace_id,
            )?;
        }
        
        Ok(plaintext)
    }
    
    /// 批量加密字段
    pub fn encrypt_fields_batch(
        &mut self,
        table_name: &str,
        fields: HashMap<String, String>,
        user_id: &str,
        trace_id: &str,
    ) -> Result<HashMap<String, EncryptedField>> {
        let mut result = HashMap::new();
        
        for (field_name, value) in fields {
            if self.is_encrypted(table_name, &field_name) {
                let encrypted = self.encrypt_field(table_name, &field_name, &value, user_id, trace_id)?;
                result.insert(field_name, encrypted);
            } else {
                // 不加密，保持原值
                let encrypted_at = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_secs() as i64;
                
                result.insert(field_name, EncryptedField {
                    ciphertext: value.as_bytes().to_vec(),
                    key_version: "plaintext".to_string(),
                    algorithm: "none".to_string(),
                    encrypted_at,
                });
            }
        }
        
        Ok(result)
    }
    
    /// 批量解密字段
    pub fn decrypt_fields_batch(
        &mut self,
        table_name: &str,
        fields: HashMap<String, EncryptedField>,
        user_id: &str,
        trace_id: &str,
    ) -> Result<HashMap<String, String>> {
        let mut result = HashMap::new();
        
        for (field_name, encrypted) in fields {
            if self.is_encrypted(table_name, &field_name) {
                let plaintext = self.decrypt_field(table_name, &field_name, &encrypted, user_id, trace_id)?;
                result.insert(field_name, plaintext);
            } else {
                result.insert(field_name, String::from_utf8_lossy(encrypted.ciphertext()).to_string());
            }
        }
        
        Ok(result)
    }
    
    /// 获取或创建 SM4 加密器
    fn get_or_create_encryptor(&mut self, key: &crate::tde::EncryptedKey) -> Result<Sm4> {
        let key_id = key.key_id().as_str();
        
        if let Some(sm4) = self.sm4_encryptors.get(key_id) {
            return Ok(sm4.clone());
        }
        
        // 创建新的 SM4 加密器
        let sm4_key = Sm4Key::from_bytes(key.key().as_bytes())?;
        let sm4 = Sm4::new(sm4_key, Sm4Mode::Gcm)?;
        
        self.sm4_encryptors.insert(key_id.to_string(), sm4.clone());
        
        Ok(sm4)
    }
    
    /// 获取审计日志
    pub fn audit_log(&self) -> Arc<Mutex<TdeAuditLog>> {
        self.audit_log.clone()
    }
    
    /// 验证审计链完整性
    pub fn verify_audit_chain(&self) -> Result<bool> {
        self.audit_log.lock().unwrap().verify_chain()
    }
    
    /// 生成合规报告
    pub fn generate_compliance_report(&self, start: i64, end: i64) -> crate::tde::audit::ComplianceReport {
        self.audit_log.lock().unwrap().generate_compliance_report(start, end)
    }
    
    /// 获取所有加密字段配置
    pub fn all_encrypted_fields(&self) -> Vec<&FieldEncryptionConfig> {
        self.registry.all_encrypted_fields()
    }
    
    /// 获取表的加密字段列表
    pub fn table_encrypted_fields(&self, table_name: &str) -> Vec<&FieldEncryptionConfig> {
        self.registry.table_encrypted_fields(table_name)
    }
    
    /// 设置懒解密模式
    pub fn set_lazy_decryption(&mut self, enabled: bool) {
        self.lazy_decryption = enabled;
    }
    
    /// 设置审计模式
    pub fn set_audit_enabled(&mut self, enabled: bool) {
        self.audit_enabled = enabled;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tde::LocalKeyProvider;
    
    #[test]
    fn test_encrypted_field_storage_format() {
        let encrypted = EncryptedField {
            ciphertext: vec![1, 2, 3, 4],
            key_version: "v1".to_string(),
            algorithm: "SM4-GCM".to_string(),
            encrypted_at: 0,
        };
        
        let storage = encrypted.to_storage_format();
        let parsed = EncryptedField::from_storage_format(&storage).unwrap();
        
        assert_eq!(parsed.key_version(), "v1");
        assert_eq!(parsed.ciphertext(), &[1, 2, 3, 4]);
    }
    
    #[test]
    fn test_tde_engine_creation() {
        let provider = Arc::new(LocalKeyProvider::new());
        let engine = TdeEngine::new(provider);
        
        assert!(!engine.is_encrypted("user", "phone"));
    }
    
    #[test]
    fn test_tde_engine_register_field() {
        let provider = Arc::new(LocalKeyProvider::new());
        let mut engine = TdeEngine::new(provider);
        
        let config = FieldEncryptionConfig::new(
            "user".to_string(),
            "phone".to_string(),
            EncryptionPolicy::default(),
        );
        
        engine.register_field(config);
        
        assert!(engine.is_encrypted("user", "phone"));
    }
}