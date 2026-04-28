//! SQL 注入免疫沙箱模块
//!
//! 所有上层生成的 SQL 必须经过 Rust 层 AST 语法树解析与参数化校验，
//! 非参数化查询直接拒绝，从编译期消灭 SQL 注入。
//!
//! ## 核心特性
//!
//! - **AST 解析**：将 SQL 解析为语法树，精确识别结构
//! - **参数化校验**：强制使用参数化查询，拒绝拼接式 SQL
//! - **注入拦截**：100% 拦截 SQL 注入攻击
//! - **多方言支持**：PostgreSQL、MySQL、达梦等
//!
//! ## 性能目标
//!
//! | 指标 | 目标值 |
//! |:---|:---:|
//! | SQL 解析延迟 | ≤0.5ms |
//! | 参数化校验延迟 | ≤0.1ms |
//! | 注入拦截率 | 100% |
//!
//! ## 使用示例
//!
//! ```rust,ignore
//! use cgbase_core::sql_sandbox::{SqlSandbox, Dialect};
//!
//! // 创建沙箱
//! let sandbox = SqlSandbox::new(Dialect::PostgreSQL);
//!
//! // 校验 SQL
//! let result = sandbox.validate("SELECT * FROM users WHERE id = ?", &[1]);
//! assert!(result.is_safe());
//!
//! // 拒绝注入式 SQL
//! let result = sandbox.validate("SELECT * FROM users WHERE id = '1' OR '1'='1'", &[]);
//! assert!(result.is_dangerous());
//! ```

mod ast;
mod tokenizer;
mod parser;
mod validator;
mod injection_rules;
mod rule_manager;
mod dialects;
mod mysql_syntax;
mod dameng_syntax;
mod sandbox;

pub use ast::{SqlAst, SqlStatement, SelectStatement, InsertStatement, UpdateStatement, DeleteStatement};
pub use tokenizer::{Tokenizer, Token, TokenKind, Keyword, ParameterStyle};
pub use parser::{SqlParser, ParseResult, ParseError, ParseErrorKind};
pub use validator::{ParameterizedValidator, ValidationResult, SafetyLevel, Parameter, ParameterType};
pub use injection_rules::{InjectionRule, InjectionRuleSet, AttackPattern, DetectionResult};
pub use rule_manager::{RuleManager, RuleManagerConfig, RuleSource, RuleStatistics, RuleVersion, RuleConflictReport};
pub use dialects::{Dialect, DialectAdapter, PostgresDialect, MySqlDialect, DaMengDialect, get_dialect_adapter};
pub use mysql_syntax::{MySqlSyntaxHandler, MySqlTableOptions, MySqlSpecialStatement};
pub use dameng_syntax::{DaMengSyntaxHandler, DaMengSpecialStatement, DaMengFunction, DataType, DAMENG_DANGEROUS_FUNCTIONS, DAMENG_SAFE_FUNCTIONS};
pub use sandbox::{SqlSandbox, SandboxConfig, ValidationReport};

/// SQL 沙箱版本
pub const SANDBOX_VERSION: &str = "1.0.0";

/// 默认解析超时（毫秒）
pub const DEFAULT_PARSE_TIMEOUT_MS: u64 = 100;

/// 最大 SQL 长度（字节）
pub const MAX_SQL_LENGTH: usize = 1024 * 1024; // 1MB

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_creation() {
        let sandbox = SqlSandbox::new(Dialect::PostgreSQL);
        assert!(sandbox.is_enabled());
    }

    #[test]
    fn test_safe_sql_validation() {
        let sandbox = SqlSandbox::new(Dialect::PostgreSQL);
        let result = sandbox.validate("SELECT * FROM users WHERE id = $1", None);
        assert!(result.is_safe());
    }

    #[test]
    fn test_dangerous_sql_detection() {
        let sandbox = SqlSandbox::new(Dialect::PostgreSQL);
        let result = sandbox.validate("SELECT * FROM users WHERE id = '1' OR '1'='1'", None);
        assert!(result.is_dangerous());
    }
}