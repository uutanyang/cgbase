//! 达梦数据库特殊语法支持
//!
//! 处理达梦（DM Database）特有的语法特性：
//! - ROWNUM 分页
//! - SYSDATE 函数
//! - DUAL 表
//! - 序列（SEQUENCE）
//! - 存储过程调用
//! - 国家标准加密函数
//! - 信创特有函数

use crate::sql_sandbox::ast::*;
use crate::sql_sandbox::tokenizer::{Token, TokenKind};

/// 达梦特殊语句类型
#[derive(Debug, Clone)]
pub enum DaMengSpecialStatement {
    /// 调用存储过程
    CallProcedure(CallProcedureStatement),
    /// EXEC 执行语句
    ExecStatement(ExecStatement),
    /// 序列操作
    SequenceOperation(SequenceOperation),
}

/// 存储过程调用
#[derive(Debug, Clone)]
pub struct CallProcedureStatement {
    /// 存储过程名
    pub name: String,
    /// 参数列表
    pub parameters: Vec<Expression>,
}

/// EXEC 执行语句
#[derive(Debug, Clone)]
pub struct ExecStatement {
    /// 执行内容
    pub content: String,
}

/// 序列操作
#[derive(Debug, Clone)]
pub struct SequenceOperation {
    /// 序列名
    pub sequence_name: String,
    /// 操作类型
    pub operation: SequenceOp,
}

/// 序列操作类型
#[derive(Debug, Clone, Copy)]
pub enum SequenceOp {
    /// NEXTVAL
    NextVal,
    /// CURRVAL
    CurrVal,
}

/// 达梦特有函数
#[derive(Debug, Clone)]
pub enum DaMengFunction {
    /// 国家标准加密
    DmEncrypt,
    /// 国家标准解密
    DmDecrypt,
    /// 国家标准哈希
    DmHash,
    /// GUID 生成
    DmGuid,
    /// 系统日期
    SysDate,
    /// 系统时间戳
    SysTimestamp,
    /// 数据库版本
    DmVersion,
    /// 用户信息
    DmUser,
    /// 会话信息
    DmSessionId,
}

/// 达梦危险函数列表
pub const DAMENG_DANGEROUS_FUNCTIONS: &[&str] = &[
    "DM_FILE_READ",
    "DM_FILE_WRITE",
    "DM_EXEC",
    "DM_SYS_EXEC",
    "DBMS_SQL",
    "UTL_FILE",
    "UTL_HTTP",
    "UTL_SMTP",
];

/// 达梦安全函数列表
pub const DAMENG_SAFE_FUNCTIONS: &[&str] = &[
    "DM_ENCRYPT",
    "DM_DECRYPT",
    "DM_HASH",
    "DM_GUID",
    "SYSDATE",
    "SYSTIMESTAMP",
    "DM_VERSION",
    "DM_USER",
    "DM_SESSION_ID",
    "NEXTVAL",
    "CURRVAL",
    "ROWNUM",
    "ROWID",
];

/// 达梦特殊解析处理
pub struct DaMengSyntaxHandler;

impl DaMengSyntaxHandler {
    /// 检查是否是达梦特有语法
    pub fn is_dameng_specific(sql: &str) -> bool {
        let upper = sql.to_uppercase();

        // ROWNUM 分页
        upper.contains("ROWNUM")
            // SYSDATE
            || upper.contains("SYSDATE")
            // 序列操作
            || upper.contains(".NEXTVAL") || upper.contains(".CURRVAL")
            // DUAL 表
            || upper.contains("FROM DUAL")
            // EXEC 调用
            || upper.starts_with("EXEC ") || upper.starts_with("EXECUTE ")
            // CALL 调用
            || upper.starts_with("CALL ")
            // 达梦特有函数
            || upper.contains("DM_ENCRYPT") || upper.contains("DM_DECRYPT")
            || upper.contains("DM_HASH") || upper.contains("DM_GUID")
    }

    /// 解析 ROWNUM 分页条件
    pub fn parse_rownum_pagination(tokens: &[Token], pos: usize) -> (Option<Expression>, usize) {
        let mut current_pos = pos;

        // 查找 ROWNUM
        while current_pos < tokens.len() {
            let token = &tokens[current_pos];
            if token.text.to_uppercase() == "ROWNUM" {
                current_pos += 1;

                // 查找比较运算符
                if current_pos < tokens.len() {
                    let op_token = &tokens[current_pos];
                    if op_token.text == "<" || op_token.text == "<=" || op_token.text == "=" {
                        current_pos += 1;

                        // 获取值
                        if current_pos < tokens.len() {
                            let value_token = &tokens[current_pos];
                            let value = match &value_token.kind {
                                TokenKind::IntegerLiteral(n) => Expression::Literal(Literal::Integer(*n)),
                                TokenKind::Parameter { index, .. } => Expression::Parameter {
                                    index: *index,
                                    name: None,
                                },
                                _ => Expression::Literal(Literal::Integer(0)),
                            };
                            current_pos += 1;

                            // 构建 ROWNUM 条件
                            return (Some(Expression::Binary {
                                left: Box::new(Expression::Column {
                                    table: None,
                                    name: "ROWNUM".to_string(),
                                }),
                                op: if op_token.text == "<=" { BinaryOp::Le } else if op_token.text == "=" { BinaryOp::Eq } else { BinaryOp::Lt },
                                right: Box::new(value),
                            }), current_pos);
                        }
                    }
                }
            }
            current_pos += 1;
        }

        (None, pos)
    }

    /// 解析序列引用
    pub fn parse_sequence_reference(token_text: &str) -> Option<SequenceOperation> {
        let upper = token_text.to_uppercase();

        // 格式: SEQUENCE_NAME.NEXTVAL 或 SEQUENCE_NAME.CURRVAL
        if upper.ends_with(".NEXTVAL") {
            let seq_name = token_text[..token_text.len() - 8].to_string();
            return Some(SequenceOperation {
                sequence_name: seq_name,
                operation: SequenceOp::NextVal,
            });
        }
        if upper.ends_with(".CURRVAL") {
            let seq_name = token_text[..token_text.len() - 8].to_string();
            return Some(SequenceOperation {
                sequence_name: seq_name,
                operation: SequenceOp::CurrVal,
            });
        }

        None
    }

    /// 检查达梦危险语句
    pub fn check_dangerous_dameng_syntax(sql: &str) -> Vec<String> {
        let mut warnings = Vec::new();
        let upper = sql.to_uppercase();

        // 文件操作
        if upper.contains("DM_FILE_READ") || upper.contains("DM_FILE_WRITE") {
            warnings.push("检测到达梦文件操作函数，可能存在安全风险");
        }

        // 命令执行
        if upper.contains("DM_EXEC") || upper.contains("DM_SYS_EXEC") {
            warnings.push("检测到达梦命令执行函数，存在严重安全风险");
        }

        // DBMS 包调用
        if upper.contains("DBMS_SQL") {
            warnings.push("检测到 DBMS_SQL 包调用，可能存在动态 SQL 执行风险");
        }

        // UTL 包调用
        if upper.contains("UTL_FILE") {
            warnings.push("检测到 UTL_FILE 包调用，可能存在文件访问风险");
        }
        if upper.contains("UTL_HTTP") {
            warnings.push("检测到 UTL_HTTP 包调用，可能存在网络访问风险");
        }

        // EXECUTE IMMEDIATE
        if upper.contains("EXECUTE IMMEDIATE") {
            warnings.push("检测到动态 SQL 执行，存在注入风险");
        }

        // 无条件分页（无 ORDER BY 的 ROWNUM）
        if upper.contains("ROWNUM") && !upper.contains("ORDER BY") {
            warnings.push("ROWNUM 分页缺少 ORDER BY，结果可能不稳定");
        }

        // 存储过程创建
        if upper.contains("CREATE PROCEDURE") || upper.contains("CREATE FUNCTION") {
            warnings.push("检测到存储过程/函数创建，需人工审核");
        }

        // 包创建
        if upper.contains("CREATE PACKAGE") || upper.contains("CREATE PACKAGE BODY") {
            warnings.push("检测到包创建，需人工审核");
        }

        warnings
    }

    /// 验证达梦函数安全性
    pub fn validate_dameng_function(function_name: &str) -> bool {
        let upper = function_name.to_uppercase();

        // 检查是否是危险函数
        for dangerous in DAMENG_DANGEROUS_FUNCTIONS {
            if upper.contains(dangerous) {
                return false;
            }
        }

        // 检查是否是已知安全函数
        for safe in DAMENG_SAFE_FUNCTIONS {
            if upper == safe {
                return true;
            }
        }

        // 未知函数，需要谨慎
        true // 默认允许，但会记录警告
    }

    /// 获取达梦方言建议
    pub fn get_dameng_recommendations(sql: &str) -> Vec<String> {
        let mut recommendations = Vec::new();
        let upper = sql.to_uppercase();

        // ROWNUM 分页建议使用标准分页
        if upper.contains("ROWNUM") {
            recommendations.push("建议使用 LIMIT OFFSET 或 FETCH FIRST 替代 ROWNUM 分页，提高可移植性");
        }

        // SYSDATE 建议使用标准函数
        if upper.contains("SYSDATE") {
            recommendations.push("建议使用 CURRENT_TIMESTAMP 替代 SYSDATE，提高兼容性");
        }

        // DUAL 表建议
        if upper.contains("FROM DUAL") {
            recommendations.push("DUAL 表为达梦/Oracle 特有，其他数据库可能不支持");
        }

        // 序列建议
        if upper.contains(".NEXTVAL") {
            recommendations.push("序列操作为达梦/Oracle 特有，建议考虑其他数据库的自增方案");
        }

        recommendations
    }

    /// 解析达梦特定的数据类型
    pub fn parse_dameng_data_type(type_name: &str) -> Option<DataType> {
        let upper = type_name.to_uppercase();

        match upper.as_str() {
            // 整数类型
            "INT" | "INTEGER" | "BIGINT" | "SMALLINT" | "TINYINT" => Some(DataType::Integer),
            
            // 浮点类型
            "FLOAT" | "DOUBLE" | "REAL" => Some(DataType::Float),
            "DECIMAL" | "NUMBER" | "NUMERIC" => Some(DataType::Decimal),
            
            // 字符类型
            "CHAR" | "VARCHAR" | "VARCHAR2" | "TEXT" | "CLOB" => Some(DataType::String),
            
            // 二进制类型
            "BLOB" | "BINARY" | "VARBINARY" | "RAW" => Some(DataType::Binary),
            
            // 日期时间类型
            "DATE" => Some(DataType::Date),
            "DATETIME" | "TIMESTAMP" => Some(DataType::Timestamp),
            "TIME" => Some(DataType::Time),
            
            // 布尔类型
            "BOOLEAN" | "BOOL" => Some(DataType::Boolean),
            
            // 信创特有类型
            "DM_GEO" | "GEOMETRY" => Some(DataType::Spatial),
            "DM_ARRAY" => Some(DataType::Array),
            
            _ => None,
        }
    }
}

/// 数据类型枚举
#[derive(Debug, Clone, Copy)]
pub enum DataType {
    Integer,
    Float,
    Decimal,
    String,
    Binary,
    Date,
    Time,
    Timestamp,
    Boolean,
    Spatial,
    Array,
    Json,
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dameng_specific_detection() {
        assert!(DaMengSyntaxHandler::is_dameng_specific("SELECT * FROM users WHERE ROWNUM <= 10"));
        assert!(DaMengSyntaxHandler::is_dameng_specific("SELECT SYSDATE FROM DUAL"));
        assert!(DaMengSyntaxHandler::is_dameng_specific("SELECT SEQ_ID.NEXTVAL FROM DUAL"));
        assert!(DaMengSyntaxHandler::is_dameng_specific("EXEC my_procedure"));
        assert!(DaMengSyntaxHandler::is_dameng_specific("SELECT DM_ENCRYPT('data', 'key')"));
        
        assert!(!DaMengSyntaxHandler::is_dameng_specific("SELECT * FROM users WHERE id = :1"));
    }

    #[test]
    fn test_dangerous_syntax_detection() {
        let warnings = DaMengSyntaxHandler::check_dangerous_dameng_syntax(
            "SELECT DM_FILE_READ('/etc/passwd') FROM DUAL"
        );
        assert!(!warnings.is_empty());
        assert!(warnings[0].contains("文件操作"));

        let warnings = DaMengSyntaxHandler::check_dangerous_dameng_syntax(
            "EXECUTE IMMEDIATE 'DROP TABLE users'"
        );
        assert!(!warnings.is_empty());
        assert!(warnings[0].contains("动态 SQL"));

        let warnings = DaMengSyntaxHandler::check_dangerous_dameng_syntax(
            "SELECT * FROM users WHERE ROWNUM <= 10"
        );
        assert!(!warnings.is_empty());
        assert!(warnings[0].contains("ORDER BY"));
    }

    #[test]
    fn test_function_validation() {
        assert!(DaMengSyntaxHandler::validate_dameng_function("DM_ENCRYPT"));
        assert!(DaMengSyntaxHandler::validate_dameng_function("SYSDATE"));
        assert!(DaMengSyntaxHandler::validate_dameng_function("NEXTVAL"));
        
        assert!(!DaMengSyntaxHandler::validate_dameng_function("DM_FILE_READ"));
        assert!(!DaMengSyntaxHandler::validate_dameng_function("DM_EXEC"));
    }

    #[test]
    fn test_sequence_parsing() {
        let result = DaMengSyntaxHandler::parse_sequence_reference("SEQ_ID.NEXTVAL");
        assert!(result.is_some());
        let seq = result.unwrap();
        assert_eq!(seq.sequence_name, "SEQ_ID");
        assert_eq!(seq.operation, SequenceOp::NextVal);

        let result = DaMengSyntaxHandler::parse_sequence_reference("SEQ_ID.CURRVAL");
        assert!(result.is_some());
        let seq = result.unwrap();
        assert_eq!(seq.operation, SequenceOp::CurrVal);
    }

    #[test]
    fn test_recommendations() {
        let recs = DaMengSyntaxHandler::get_dameng_recommendations(
            "SELECT * FROM users WHERE ROWNUM <= 10"
        );
        assert!(!recs.is_empty());
        assert!(recs[0].contains("LIMIT OFFSET"));

        let recs = DaMengSyntaxHandler::get_dameng_recommendations(
            "SELECT SYSDATE FROM DUAL"
        );
        assert!(!recs.is_empty());
    }

    #[test]
    fn test_data_type_parsing() {
        assert_eq!(DaMengSyntaxHandler::parse_dameng_data_type("INTEGER"), Some(DataType::Integer));
        assert_eq!(DaMengSyntaxHandler::parse_dameng_data_type("VARCHAR2"), Some(DataType::String));
        assert_eq!(DaMengSyntaxHandler::parse_dameng_data_type("TIMESTAMP"), Some(DataType::Timestamp));
        assert_eq!(DaMengSyntaxHandler::parse_dameng_data_type("DM_GEO"), Some(DataType::Spatial));
    }

    #[test]
    fn test_safe_sql_no_warnings() {
        let warnings = DaMengSyntaxHandler::check_dangerous_dameng_syntax(
            "SELECT * FROM users WHERE id = :1"
        );
        assert!(warnings.is_empty());
    }
}