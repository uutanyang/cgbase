//! 错误处理模块
//!
//! 定义统一的错误类型，供所有模块使用。

use thiserror::Error;

/// CGBase 核心引擎错误类型
#[derive(Error, Debug)]
pub enum Error {
    // ========== 国密相关错误 (RS-05) ==========

    /// SM2 签名错误
    #[error("SM2 signature error: {0}")]
    Sm2Signature(String),

    /// SM2 验签错误
    #[error("SM2 verification error: {0}")]
    Sm2Verification(String),

    /// SM2 密钥生成错误
    #[error("SM2 key generation error: {0}")]
    Sm2KeyGeneration(String),

    /// SM2 密钥交换错误
    #[error("SM2 key exchange error: {0}")]
    Sm2KeyExchange(String),

    /// SM2 解密错误
    #[error("SM2 decryption error: {0}")]
    Sm2Decryption(String),

    /// SM3 哈希计算错误
    #[error("SM3 hash error: {0}")]
    Sm3Hash(String),

    /// SM3 HMAC 错误
    #[error("SM3 HMAC error: {0}")]
    Sm3Hmac(String),

    /// SM4 加密错误
    #[error("SM4 encryption error: {0}")]
    Sm4Encryption(String),

    /// SM4 解密错误
    #[error("SM4 decryption error: {0}")]
    Sm4Decryption(String),

    /// SM4 密钥无效
    #[error("SM4 invalid key: key length must be 16 bytes, got {0}")]
    Sm4InvalidKey(usize),

    /// SM4 IV 无效
    #[error("SM4 invalid IV: IV length must be 16 bytes, got {0}")]
    Sm4InvalidIv(usize),

    /// SM4 认证标签验证失败
    #[error("SM4 GCM authentication tag verification failed")]
    Sm4GcmTagVerification,

    /// 密钥错误
    #[error("Key error: {0}")]
    Key(String),

    /// 密钥版本不存在
    #[error("Key version not found: {0}")]
    KeyVersionNotFound(String),

    // ========== 存储相关错误 (RS-01) ==========

    /// 数据库连接错误
    #[error("Database connection error: {0}")]
    DatabaseConnection(String),

    /// 数据库查询错误
    #[error("Database query error: {0}")]
    DatabaseQuery(String),

    /// 存储路由错误
    #[error("Storage routing error: {0}")]
    StorageRouting(String),

    /// 不支持的存储类型
    #[error("Unsupported storage type: {0}")]
    UnsupportedStorageType(String),

    /// MinIO 错误
    #[error("MinIO error: {0}")]
    MinIO(String),

    /// TDengine 错误
    #[error("TDengine error: {0}")]
    TDengine(String),

    // ========== SQL沙箱相关错误 (RS-04) ==========

    /// SQL 注入检测
    #[error("SQL injection detected: {0}")]
    SqlInjection(String),

    /// SQL 解析错误
    #[error("SQL parse error: {0}")]
    SqlParse(String),

    /// 非参数化查询拒绝
    #[error("Non-parameterized query rejected: {0}")]
    NonParameterizedQuery(String),

    /// SQL 语法不支持
    #[error("Unsupported SQL syntax: {0}")]
    UnsupportedSqlSyntax(String),

    // ========== DDL 相关错误 (RS-03) ==========

    /// DDL 执行错误
    #[error("DDL execution error: {0}")]
    DdlExecution(String),

    /// 字段类型不兼容
    #[error("Field type incompatible: {0}")]
    FieldTypeIncompatible(String),

    /// 字段依赖错误
    #[error("Field dependency error: {0}")]
    FieldDependency(String),

    // ========== 元数据相关错误 (RS-02) ==========

    /// Schema 解析错误
    #[error("Schema parse error: {0}")]
    SchemaParse(String),

    /// Schema 编译错误
    #[error("Schema compile error: {0}")]
    SchemaCompile(String),

    /// Schema 版本错误
    #[error("Schema version error: {0}")]
    SchemaVersion(String),

    // ========== WASM 沙箱相关错误 (RS-08) ==========

    /// WASM 编译错误
    #[error("WASM compile error: {0}")]
    WasmCompile(String),

    /// WASM 执行错误
    #[error("WASM execution error: {0}")]
    WasmExecution(String),

    /// WASM 内存限制超出
    #[error("WASM memory limit exceeded: {0}")]
    WasmMemoryLimit(String),

    /// WASM 执行超时
    #[error("WASM execution timeout")]
    WasmTimeout,

    /// WASM 函数不允许
    #[error("WASM function not allowed: {0}")]
    WasmFunctionNotAllowed(String),

    /// WASM 逃逸检测
    #[error("WASM escape attempt detected")]
    WasmEscape,

    // ========== 空间算子相关错误 (RS-09) ==========

    /// 空间计算错误
    #[error("Spatial calculation error: {0}")]
    SpatialCalculation(String),

    /// 几何类型无效
    #[error("Invalid geometry type: {0}")]
    InvalidGeometry(String),

    /// 坐标系错误
    #[error("Coordinate system error: {0}")]
    CoordinateSystem(String),

    // ========== 时序相关错误 (RS-10) ==========

    /// 时序聚合错误
    #[error("Timeseries aggregation error: {0}")]
    TimeseriesAggregation(String),

    /// 时间窗口错误
    #[error("Time window error: {0}")]
    TimeWindow(String),

    // ========== 审计相关错误 (RS-11) ==========

    /// 链式审计验证失败
    #[error("Chain audit verification failed at index {0}: {1}")]
    AuditChainVerification(u64, String),

    /// 审计日志篡改检测
    #[error("Audit log tampering detected")]
    AuditTampering,

    // ========== 透明加密相关错误 (RS-06) ==========

    /// 透明加密错误
    #[error("Transparent encryption error: {0}")]
    TdeEncryption(String),

    /// 透明解密错误
    #[error("Transparent decryption error: {0}")]
    TdeDecryption(String),

    /// 密钥管理错误
    #[error("Key management error: {0}")]
    KeyManagement(String),

    /// KMS 连接错误
    #[error("KMS connection error: {0}")]
    KmsConnection(String),

    /// HSM 错误
    #[error("HSM error: {0}")]
    HsmError(String),

    // ========== 通用错误 ==========

    /// 配置错误
    #[error("Configuration error: {0}")]
    Config(String),

    /// 参数无效
    #[error("Invalid parameter: {0}")]
    InvalidParameter(String),

    /// 数据长度错误
    #[error("Data length error: expected {expected}, got {actual}")]
    DataLength { expected: usize, actual: usize },

    /// 序列化错误
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// 反序列化错误
    #[error("Deserialization error: {0}")]
    Deserialization(String),

    /// IO 错误
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Anyhow 错误
    #[error("Internal error: {0}")]
    Anyhow(#[from] anyhow::Error),

    /// 内部错误
    #[error("Internal error: {0}")]
    Internal(String),

    /// 未实现
    #[error("Not implemented: {0}")]
    NotImplemented(String),
}

/// 结果类型别名
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = Error::Sm4InvalidKey(8);
        assert!(err.to_string().contains("8"));
    }

    #[test]
    fn test_result_type() {
        fn test_fn() -> Result<()> {
            Err(Error::InvalidParameter("test".into()))
        }
        assert!(test_fn().is_err());
    }
}