//! SQL 方言适配器
//!
//! 支持 PostgreSQL、MySQL、达梦等数据库方言的差异化处理。

use serde::{Deserialize, Serialize};
use std::fmt;

/// SQL 方言类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Dialect {
    /// PostgreSQL
    PostgreSQL,
    /// MySQL
    MySQL,
    /// 达梦（信创数据库）
    DaMeng,
    /// 人大金仓（信创数据库）
    Kingbase,
    /// TiDB
    TiDB,
    /// SQLite
    SQLite,
    /// Oracle
    Oracle,
    /// SQL Server
    SqlServer,
    /// 通用 ANSI SQL
    Ansi,
}

/// 方言适配器
pub trait DialectAdapter {
    /// 获取方言类型
    fn dialect(&self) -> Dialect;

    /// 获取参数占位符格式
    fn parameter_placeholder(&self, index: usize) -> String;

    /// 获取标识符引用符
    fn identifier_quote(&self) -> char;

    /// 获取字符串引用符
    fn string_quote(&self) -> char;

    /// 是否支持 RETURNING
    fn supports_returning(&self) -> bool;

    /// 是否支持 LIMIT OFFSET
    fn supports_limit_offset(&self) -> bool;

    /// 获取 LIMIT 语法
    fn limit_syntax(&self) -> LimitSyntax;

    /// 是否区分大小写
    fn case_sensitive(&self) -> bool;

    /// 获取布尔值表示
    fn boolean_literal(&self, value: bool) -> String;

    /// 获取当前时间函数
    fn current_timestamp_function(&self) -> String;

    /// 获取允许的系统函数列表
    fn allowed_functions(&self) -> &[String];

    /// 获取危险函数列表
    fn dangerous_functions(&self) -> &[String];
}

/// LIMIT 语法类型
#[derive(Debug, Clone, Copy)]
pub enum LimitSyntax {
    /// PostgreSQL/MySQL 风格：LIMIT n OFFSET m
    LimitOffset,
    /// Oracle 风格：ROWNUM
    Rownum,
    /// SQL Server 风格：TOP n
    Top,
    /// DB2 风格：FETCH FIRST n ROWS ONLY
    FetchFirst,
    /// ANSI 风格：OFFSET m ROWS FETCH NEXT n ROWS ONLY
    AnsiOffset,
}

/// PostgreSQL 方言适配器
#[derive(Debug, Clone)]
pub struct PostgresDialect {
    allowed_functions: Vec<String>,
    dangerous_functions: Vec<String>,
}

impl PostgresDialect {
    pub fn new() -> Self {
        Self {
            allowed_functions: Self::build_allowed_functions(),
            dangerous_functions: Self::build_dangerous_functions(),
        }
    }

    fn build_allowed_functions() -> Vec<String> {
        vec![
            "count", "sum", "avg", "min", "max",
            "coalesce", "nullif", "greatest", "least",
            "concat", "substring", "upper", "lower", "length",
            "trim", "ltrim", "rtrim", "replace", "position",
            "now", "current_date", "current_time", "current_timestamp",
            "date", "time", "datetime",
            "extract", "to_date", "to_timestamp",
            "abs", "ceil", "floor", "round", "sqrt", "power", "mod",
            "cast", "to_char", "to_number",
            "md5", "sha256",
            "random", "gen_random_uuid",
            "json_array_length", "json_extract_path",
            "array_length", "array_agg",
            "string_agg", "unnest",
            "pg_typeof",
        ]
    }

    fn build_dangerous_functions() -> Vec<String> {
        vec![
            "pg_read_file",
            "pg_read_binary_file",
            "pg_write_file",
            "pg_ls_dir",
            "pg_stat_file",
            "copy",
            "lo_import",
            "lo_export",
            "pg_execute_sql",
            "system",
        ]
    }
}

impl Default for PostgresDialect {
    fn default() -> Self {
        Self::new()
    }
}

impl DialectAdapter for PostgresDialect {
    fn dialect(&self) -> Dialect {
        Dialect::PostgreSQL
    }

    fn parameter_placeholder(&self, index: usize) -> String {
        format!("${}", index)
    }

    fn identifier_quote(&self) -> char {
        '"'
    }

    fn string_quote(&self) -> char {
        '\''
    }

    fn supports_returning(&self) -> bool {
        true
    }

    fn supports_limit_offset(&self) -> bool {
        true
    }

    fn limit_syntax(&self) -> LimitSyntax {
        LimitSyntax::LimitOffset
    }

    fn case_sensitive(&self) -> bool {
        true
    }

    fn boolean_literal(&self, value: bool) -> String {
        if value { "TRUE" } else { "FALSE" }.to_string()
    }

    fn current_timestamp_function(&self) -> String {
        "CURRENT_TIMESTAMP".to_string()
    }

    fn allowed_functions(&self) -> &[String] {
        &self.allowed_functions
    }

    fn dangerous_functions(&self) -> &[String] {
        &self.dangerous_functions
    }
}

/// MySQL 方言适配器
#[derive(Debug, Clone)]
pub struct MySqlDialect {
    allowed_functions: Vec<String>,
    dangerous_functions: Vec<String>,
}

impl MySqlDialect {
    pub fn new() -> Self {
        Self {
            allowed_functions: Self::build_allowed_functions(),
            dangerous_functions: Self::build_dangerous_functions(),
        }
    }

    fn build_allowed_functions() -> Vec<String> {
        vec![
            "count", "sum", "avg", "min", "max",
            "coalesce", "ifnull", "nullif", "greatest", "least",
            "concat", "concat_ws", "substring", "substring_index",
            "upper", "lower", "length", "char_length",
            "trim", "ltrim", "rtrim", "replace", "locate",
            "now", "current_date", "current_time", "current_timestamp",
            "date", "time", "datetime", "year", "month", "day", "hour", "minute", "second",
            "date_format", "str_to_date",
            "abs", "ceil", "floor", "round", "sqrt", "power", "mod",
            "cast", "convert",
            "md5", "sha1", "sha2",
            "uuid", "rand",
            "json_array_length", "json_extract",
            "group_concat",
            "if", "case",
        ]
    }

    fn build_dangerous_functions() -> Vec<String> {
        vec![
            "load_file",
            "into outfile",
            "into dumpfile",
            "benchmark",
            "sleep",
            "get_lock",
            "release_lock",
            "sys_exec",
            "sys_eval",
            "exec",
        ]
    }
}

impl Default for MySqlDialect {
    fn default() -> Self {
        Self::new()
    }
}

impl DialectAdapter for MySqlDialect {
    fn dialect(&self) -> Dialect {
        Dialect::MySQL
    }

    fn parameter_placeholder(&self, index: usize) -> String {
        "?" // MySQL 使用 ? 作为参数占位符
    }

    fn identifier_quote(&self) -> char {
        '`' // MySQL 使用反引号
    }

    fn string_quote(&self) -> char {
        '\'' // 单引号或双引号都可以
    }

    fn supports_returning(&self) -> bool {
        false // MySQL 不支持 RETURNING
    }

    fn supports_limit_offset(&self) -> bool {
        true
    }

    fn limit_syntax(&self) -> LimitSyntax {
        LimitSyntax::LimitOffset
    }

    fn case_sensitive(&self) -> bool {
        false // MySQL 默认不区分大小写（取决于配置）
    }

    fn boolean_literal(&self, value: bool) -> String {
        if value { "1" } else { "0" }.to_string() // MySQL 布尔值为 1/0
    }

    fn current_timestamp_function(&self) -> String {
        "NOW()".to_string()
    }

    fn allowed_functions(&self) -> &[String] {
        &self.allowed_functions
    }

    fn dangerous_functions(&self) -> &[String] {
        &self.dangerous_functions
    }
}

/// 达梦方言适配器
#[derive(Debug, Clone)]
pub struct DaMengDialect {
    allowed_functions: Vec<String>,
    dangerous_functions: Vec<String>,
}

impl DaMengDialect {
    pub fn new() -> Self {
        Self {
            allowed_functions: Self::build_allowed_functions(),
            dangerous_functions: Self::build_dangerous_functions(),
        }
    }

    fn build_allowed_functions() -> Vec<String> {
        // 达梦类似 Oracle，但有特有函数
        vec![
            "count", "sum", "avg", "min", "max",
            "coalesce", "nullif", "greatest", "least",
            "concat", "substr", "upper", "lower", "length",
            "trim", "ltrim", "rtrim", "replace", "instr",
            "sysdate", "current_date", "current_timestamp",
            "to_date", "to_char", "to_number",
            "abs", "ceil", "floor", "round", "sqrt", "power", "mod",
            "cast",
            "nvl", "decode",
            "rownum", "rowid",
            "distinct",
            // 达梦特有函数
            "dm_encrypt", "dm_decrypt",
            "dm_hash",
            "dm_guid",
        ]
    }

    fn build_dangerous_functions() -> Vec<String> {
        vec![
            "dbms_output",
            "dbms_sql",
            "utl_file",
            "utl_http",
            "dm_file",
            "dm_exec",
        ]
    }
}

impl Default for DaMengDialect {
    fn default() -> Self {
        Self::new()
    }
}

impl DialectAdapter for DaMengDialect {
    fn dialect(&self) -> Dialect {
        Dialect::DaMeng
    }

    fn parameter_placeholder(&self, index: usize) -> String {
        format!(":{}", index) // 达梦使用 :1, :2 格式
    }

    fn identifier_quote(&self) -> char {
        '"' // 达梦使用双引号
    }

    fn string_quote(&self) -> char {
        '\''
    }

    fn supports_returning(&self) -> bool {
        false
    }

    fn supports_limit_offset(&self) -> bool {
        false // 达梦使用 ROWNUM 或 FETCH FIRST
    }

    fn limit_syntax(&self) -> LimitSyntax {
        LimitSyntax::Rownum // 达梦类似 Oracle
    }

    fn case_sensitive(&self) -> bool {
        true // 达梦区分大小写（取决于配置）
    }

    fn boolean_literal(&self, value: bool) -> String {
        if value { "TRUE" } else { "FALSE" }.to_string()
    }

    fn current_timestamp_function(&self) -> String {
        "SYSDATE".to_string()
    }

    fn allowed_functions(&self) -> &[String] {
        &self.allowed_functions
    }

    fn dangerous_functions(&self) -> &[String] {
        &self.dangerous_functions
    }
}

impl fmt::Display for Dialect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Dialect::PostgreSQL => write!(f, "PostgreSQL"),
            Dialect::MySQL => write!(f, "MySQL"),
            Dialect::DaMeng => write!(f, "达梦"),
            Dialect::Kingbase => write!(f, "人大金仓"),
            Dialect::TiDB => write!(f, "TiDB"),
            Dialect::SQLite => write!(f, "SQLite"),
            Dialect::Oracle => write!(f, "Oracle"),
            Dialect::SqlServer => write!(f, "SQL Server"),
            Dialect::Ansi => write!(f, "ANSI SQL"),
        }
    }
}

/// 获取方言适配器
pub fn get_dialect_adapter(dialect: Dialect) -> Box<dyn DialectAdapter> {
    match dialect {
        Dialect::PostgreSQL => Box::new(PostgresDialect::new()),
        Dialect::MySQL => Box::new(MySqlDialect::new()),
        Dialect::DaMeng => Box::new(DaMengDialect::new()),
        Dialect::Kingbase => Box::new(DaMengDialect::new()), // 人大金仓类似达梦
        Dialect::TiDB => Box::new(MySqlDialect::new()), // TiDB 兼容 MySQL
        Dialect::SQLite => Box::new(MySqlDialect::new()),
        Dialect::Oracle => Box::new(DaMengDialect::new()), // Oracle 类似达梦
        Dialect::SqlServer => Box::new(MySqlDialect::new()), // 简化处理
        Dialect::Ansi => Box::new(PostgresDialect::new()), // ANSI SQL 类似 PostgreSQL
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_postgres_dialect() {
        let dialect = PostgresDialect::new();
        assert_eq!(dialect.dialect(), Dialect::PostgreSQL);
        assert_eq!(dialect.parameter_placeholder(1), "$1");
        assert_eq!(dialect.identifier_quote(), '"');
        assert!(dialect.supports_returning());
    }

    #[test]
    fn test_mysql_dialect() {
        let dialect = MySqlDialect::new();
        assert_eq!(dialect.dialect(), Dialect::MySQL);
        assert_eq!(dialect.parameter_placeholder(1), "?");
        assert_eq!(dialect.identifier_quote(), '`');
        assert!(!dialect.supports_returning());
    }

    #[test]
    fn test_dameng_dialect() {
        let dialect = DaMengDialect::new();
        assert_eq!(dialect.dialect(), Dialect::DaMeng);
        assert_eq!(dialect.parameter_placeholder(1), ":1");
        assert_eq!(dialect.identifier_quote(), '"');
        assert!(!dialect.supports_limit_offset());
    }

    #[test]
    fn test_dialect_adapter_factory() {
        let adapter = get_dialect_adapter(Dialect::PostgreSQL);
        assert_eq!(adapter.dialect(), Dialect::PostgreSQL);

        let adapter = get_dialect_adapter(Dialect::MySQL);
        assert_eq!(adapter.dialect(), Dialect::MySQL);

        let adapter = get_dialect_adapter(Dialect::DaMeng);
        assert_eq!(adapter.dialect(), Dialect::DaMeng);
    }

    #[test]
    fn test_allowed_functions() {
        let postgres = PostgresDialect::new();
        assert!(postgres.allowed_functions().contains(&"count".to_string()));
        assert!(!postgres.allowed_functions().contains(&"pg_read_file".to_string()));

        let mysql = MySqlDialect::new();
        assert!(mysql.allowed_functions().contains(&"concat".to_string()));
        assert!(mysql.dangerous_functions().contains(&"load_file".to_string()));
    }

    #[test]
    fn test_dialect_display() {
        assert_eq!(Dialect::PostgreSQL.to_string(), "PostgreSQL");
        assert_eq!(Dialect::MySQL.to_string(), "MySQL");
        assert_eq!(Dialect::DaMeng.to_string(), "达梦");
    }
}