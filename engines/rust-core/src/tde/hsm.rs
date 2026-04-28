//! HSM（硬件安全模块）客户端模块
//!
//! 支持对接硬件安全模块进行密钥管理和加解密操作。

use crate::error::{Error, Result};
use crate::tde::{KeyId, KeyVersion, EncryptedKey, KeyProvider};
use crate::crypto::Sm4Key;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// HSM 类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HsmType {
    /// Thales HSM
    Thales,
    
    /// SafeNet HSM
    SafeNet,
    
    /// 华为 HSM
    Huawei,
    
    /// 其他/通用
    Generic,
}

impl Default for HsmType {
    fn default() -> Self {
        Self::Generic
    }
}

impl HsmType {
    /// 获取类型名称
    pub fn name(&self) -> &'static str {
        match self {
            HsmType::Thales => "thales",
            HsmType::SafeNet => "safenet",
            HsmType::Huawei => "huawei",
            HsmType::Generic => "generic",
        }
    }
}

/// HSM 配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HsmConfig {
    /// HSM 类型
    hsm_type: HsmType,
    
    /// HSM 服务端点
    endpoint: String,
    
    /// HSM 槽位
    slot: u32,
    
    /// HSM 密码
    password: String,
    
    /// 密码来源（从 Secret 获取）
    password_secret: Option<String>,
    
    /// 是否启用硬件加速
    hardware_acceleration: bool,
    
    /// 连接超时（毫秒）
    timeout_ms: u64,
    
    /// 故障降级策略
    fallback_strategy: HsmFallbackStrategy,
}

/// HSM 故障降级策略
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HsmFallbackStrategy {
    /// 不降级（直接报错）
    None,
    
    /// 降级到 KMS
    ToKms,
    
    /// 降级到本地（仅用于低敏感数据）
    ToLocal,
}

impl Default for HsmFallbackStrategy {
    fn default() -> Self {
        Self::ToKms
    }
}

impl HsmConfig {
    /// 创建 HSM 配置
    pub fn new(hsm_type: HsmType, endpoint: String, slot: u32) -> Self {
        Self {
            hsm_type,
            endpoint,
            slot,
            password: String::new(),
            password_secret: None,
            hardware_acceleration: true,
            timeout_ms: 5000,
            fallback_strategy: HsmFallbackStrategy::default(),
        }
    }
    
    /// 设置密码
    pub fn with_password(mut self, password: String) -> Self {
        self.password = password;
        self
    }
    
    /// 设置硬件加速
    pub fn with_hardware_acceleration(mut self, enabled: bool) -> Self {
        self.hardware_acceleration = enabled;
        self
    }
    
    /// 设置降级策略
    pub fn with_fallback(mut self, strategy: HsmFallbackStrategy) -> Self {
        self.fallback_strategy = strategy;
        self
    }
    
    /// 获取 HSM 类型
    pub fn hsm_type(&self) -> HsmType {
        self.hsm_type
    }
    
    /// 获取端点
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }
    
    /// 获取槽位
    pub fn slot(&self) -> u32 {
        self.slot
    }
    
    /// 获取降级策略
    pub fn fallback_strategy(&self) -> HsmFallbackStrategy {
        self.fallback_strategy
    }
}

/// HSM 连接状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HsmConnectionState {
    /// 已连接
    Connected,
    
    /// 已断开
    Disconnected,
    
    /// 连接中
    Connecting,
    
    /// 错误
    Error,
}

/// HSM 客户端
pub struct HsmClient {
    /// 配置
    config: HsmConfig,
    
    /// 连接状态
    state: HsmConnectionState,
    
    /// 密钥缓存（用于懒解密）
    key_cache: HashMap<String, HashMap<String, CachedHsmKey>>,
    
    /// 当前版本映射
    current_versions: HashMap<String, String>,
    
    /// HSM 会话句柄（占位）
    session_handle: Option<u64>,
    
    /// 最后错误信息
    last_error: Option<String>,
}

/// 缓存的 HSM 密钥
#[derive(Clone)]
struct CachedHsmKey {
    key_id: KeyId,
    version: KeyVersion,
    cached_at: i64,
}

impl HsmClient {
    /// 创建 HSM 客户端
    pub fn new(config: HsmConfig) -> Self {
        Self {
            config,
            state: HsmConnectionState::Disconnected,
            key_cache: HashMap::new(),
            current_versions: HashMap::new(),
            session_handle: None,
            last_error: None,
        }
    }
    
    /// 连接 HSM
    pub fn connect(&mut self) -> Result<()> {
        self.state = HsmConnectionState::Connecting;
        
        // 实际实现需要调用 HSM SDK
        // 这里是占位实现
        
        // 模拟连接成功
        self.session_handle = Some(1);
        self.state = HsmConnectionState::Connected;
        self.last_error = None;
        
        Ok(())
    }
    
    /// 断开连接
    pub fn disconnect(&mut self) {
        self.session_handle = None;
        self.state = HsmConnectionState::Disconnected;
    }
    
    /// 获取连接状态
    pub fn state(&self) -> HsmConnectionState {
        self.state
    }
    
    /// 检查是否已连接
    pub fn is_connected(&self) -> bool {
        self.state == HsmConnectionState::Connected
    }
    
    /// 在 HSM 中执行加密
    pub fn encrypt(&self, key_id: &KeyId, plaintext: &[u8]) -> Result<Vec<u8>> {
        if !self.is_connected() {
            return Err(Error::Sm4Encryption("HSM 未连接".into()));
        }
        
        // 实际实现需要调用 HSM 加密接口
        // 这里是占位实现
        
        Err(Error::Sm4Encryption("HSM 加密失败".into()))
    }
    
    /// 在 HSM 中执行解密
    pub fn decrypt(&self, key_id: &KeyId, ciphertext: &[u8]) -> Result<Vec<u8>> {
        if !self.is_connected() {
            return Err(Error::Sm4Decryption("HSM 未连接".into()));
        }
        
        // 实际实现需要调用 HSM 解密接口
        // 这里是占位实现
        
        Err(Error::Sm4Decryption("HSM 解密失败".into()))
    }
    
    /// 执行故障降级
    fn execute_fallback(&self, operation: &str) -> Result<()> {
        match self.config.fallback_strategy() {
            HsmFallbackStrategy::None => {
                Err(Error::Sm4Encryption(format!("HSM {} 操作失败，无降级策略", operation)))
            }
            HsmFallbackStrategy::ToKms => {
                // 降级到 KMS（需要配置 KMS 提供者）
                Err(Error::Sm4Encryption(format!("HSM {} 操作失败，降级到 KMS", operation)))
            }
            HsmFallbackStrategy::ToLocal => {
                // 降级到本地（仅用于低敏感数据）
                Err(Error::Sm4Encryption(format!("HSM {} 操作失败，降级到本地", operation)))
            }
        }
    }
    
    /// 获取最后错误
    pub fn last_error(&self) -> Option<&String> {
        self.last_error.as_ref()
    }
}

impl KeyProvider for HsmClient {
    fn get_current_key(&self, key_id: &KeyId) -> Result<EncryptedKey> {
        if !self.is_connected() {
            self.execute_fallback("获取密钥")?;
        }
        
        let current_version = self.current_versions.get(key_id.as_str())
            .ok_or_else(|| Error::KeyVersionNotFound(key_id.to_string()))?;
        
        self.get_key(key_id, current_version)
    }
    
    fn get_key(&self, key_id: &KeyId, version: &str) -> Result<EncryptedKey> {
        if !self.is_connected() {
            self.execute_fallback("获取密钥")?;
        }
        
        // HSM 通常不导出密钥，只提供加解密接口
        // 这里返回占位密钥
        Err(Error::Key(format!("HSM 不导出密钥: {}", key_id)))
    }
    
    fn create_key(&self, key_id: &KeyId) -> Result<EncryptedKey> {
        if !self.is_connected() {
            self.execute_fallback("创建密钥")?;
        }
        
        // HSM 创建密钥
        Err(Error::Key(format!("HSM 创建密钥失败: {}", key_id)))
    }
    
    fn rotate_key(&self, key_id: &KeyId) -> Result<KeyVersion> {
        if !self.is_connected() {
            self.execute_fallback("轮换密钥")?;
        }
        
        // HSM 轮换密钥
        Err(Error::Key(format!("HSM 轮换密钥失败: {}", key_id)))
    }
    
    fn get_key_versions(&self, key_id: &KeyId) -> Result<Vec<KeyVersion>> {
        // HSM 查询密钥版本
        Err(Error::Key(format!("HSM 查询版本失败: {}", key_id)))
    }
    
    fn delete_key(&self, key_id: &KeyId) -> Result<()> {
        if !self.is_connected() {
            self.execute_fallback("删除密钥")?;
        }
        
        // HSM 删除密钥
        Err(Error::Key(format!("HSM 删除密钥失败: {}", key_id)))
    }
    
    fn key_exists(&self, key_id: &KeyId) -> bool {
        self.key_cache.contains_key(key_id.as_str()) || self.current_versions.contains_key(key_id.as_str())
    }
}

/// 支持降级的 HSM 密钥提供者
pub struct HsmProviderWithFallback {
    /// HSM 客户端
    hsm_client: Arc<Mutex<HsmClient>>,
    
    /// KMS 提供者（降级备用）
    kms_provider: Option<Arc<dyn KeyProvider>>,
    
    /// 本地提供者（降级备用）
    local_provider: Option<Arc<dyn KeyProvider>>,
}

impl HsmProviderWithFallback {
    /// 创建带降级的 HSM 提供者
    pub fn new(hsm_config: HsmConfig) -> Self {
        Self {
            hsm_client: Arc::new(Mutex::new(HsmClient::new(hsm_config))),
            kms_provider: None,
            local_provider: None,
        }
    }
    
    /// 设置 KMS 降级提供者
    pub fn with_kms_fallback(mut self, provider: Arc<dyn KeyProvider>) -> Self {
        self.kms_provider = Some(provider);
        self
    }
    
    /// 设置本地降级提供者
    pub fn with_local_fallback(mut self, provider: Arc<dyn KeyProvider>) -> Self {
        self.local_provider = Some(provider);
        self
    }
    
    /// 连接 HSM
    pub fn connect(&self) -> Result<()> {
        self.hsm_client.lock().unwrap().connect()
    }
    
    /// 断开 HSM
    pub fn disconnect(&self) {
        self.hsm_client.lock().unwrap().disconnect();
    }
    
    /// 获取连接状态
    pub fn state(&self) -> HsmConnectionState {
        self.hsm_client.lock().unwrap().state()
    }
    
    /// 尝试降级
    fn try_fallback(&self, operation: fn(&dyn KeyProvider, &KeyId) -> Result<EncryptedKey>, key_id: &KeyId) -> Result<EncryptedKey> {
        let hsm = self.hsm_client.lock().unwrap();
        
        match hsm.config.fallback_strategy() {
            crate::tde::hsm::HsmFallbackStrategy::None => {
                Err(Error::Key("HSM 操作失败，无降级策略".into()))
            }
            crate::tde::hsm::HsmFallbackStrategy::ToKms => {
                if let Some(kms) = &self.kms_provider {
                    operation(kms.as_ref(), key_id)
                } else {
                    Err(Error::Key("未配置 KMS 降级提供者".into()))
                }
            }
            crate::tde::hsm::HsmFallbackStrategy::ToLocal => {
                if let Some(local) = &self.local_provider {
                    operation(local.as_ref(), key_id)
                } else {
                    Err(Error::Key("未配置本地降级提供者".into()))
                }
            }
        }
    }
}

impl KeyProvider for HsmProviderWithFallback {
    fn get_current_key(&self, key_id: &KeyId) -> Result<EncryptedKey> {
        if self.hsm_client.lock().unwrap().is_connected() {
            self.hsm_client.lock().unwrap().get_current_key(key_id)
        } else {
            self.try_fallback(KeyProvider::get_current_key, key_id)
        }
    }
    
    fn get_key(&self, key_id: &KeyId, version: &str) -> Result<EncryptedKey> {
        if self.hsm_client.lock().unwrap().is_connected() {
            self.hsm_client.lock().unwrap().get_key(key_id, version)
        } else {
            // 降级获取密钥
            self.try_fallback(|p, id| p.get_current_key(id), key_id)
        }
    }
    
    fn create_key(&self, key_id: &KeyId) -> Result<EncryptedKey> {
        self.hsm_client.lock().unwrap().create_key(key_id)
    }
    
    fn rotate_key(&self, key_id: &KeyId) -> Result<KeyVersion> {
        self.hsm_client.lock().unwrap().rotate_key(key_id)
    }
    
    fn get_key_versions(&self, key_id: &KeyId) -> Result<Vec<KeyVersion>> {
        self.hsm_client.lock().unwrap().get_key_versions(key_id)
    }
    
    fn delete_key(&self, key_id: &KeyId) -> Result<()> {
        self.hsm_client.lock().unwrap().delete_key(key_id)
    }
    
    fn key_exists(&self, key_id: &KeyId) -> bool {
        self.hsm_client.lock().unwrap().key_exists(key_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_hsm_type() {
        let hsm_type = HsmType::Huawei;
        assert_eq!(hsm_type.name(), "huawei");
    }
    
    #[test]
    fn test_hsm_config() {
        let config = HsmConfig::new(HsmType::Generic, "hsm.example.com".into(), 0);
        assert_eq!(config.hsm_type(), HsmType::Generic);
        assert_eq!(config.endpoint(), "hsm.example.com");
        assert_eq!(config.slot(), 0);
    }
    
    #[test]
    fn test_hsm_client_state() {
        let config = HsmConfig::default();
        let client = HsmClient::new(config);
        assert_eq!(client.state(), HsmConnectionState::Disconnected);
        assert!(!client.is_connected());
    }
    
    #[test]
    fn test_hsm_fallback_strategy() {
        let strategy = HsmFallbackStrategy::ToKms;
        assert_eq!(strategy, HsmFallbackStrategy::ToKms);
    }
}