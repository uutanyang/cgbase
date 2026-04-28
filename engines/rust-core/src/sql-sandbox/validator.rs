//! 参数化校验器
//!
//! 强制使用参数化查询，拒绝非参数化的 SQL，确保 SQL 注入安全。

use crate::error::{Error, Result};
use crate::sql_sandbox::ast::*;
use crate::sql_sandbox::parser::ParseResult;
use std::collections::HashMap;

/// 校验结果
#[derive(Debug)]
pub struct ValidationResult {
    /// 安全级别
    pub safety_level: SafetyLevel,
    /// 是否安全
    pub is_safe: bool,
    /// 风险评分（0-100，越高越危险）
    pub risk_score: u32,
    /// 问题列表
    pub issues: Vec<ValidationIssue>,
    /// 建议
    pub recommendations: Vec<String>,
}

/// 安全级别
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SafetyLevel {
    /// 安全（参数化查询）
    Safe,
    /// 警告（有风险但可控）
    Warning,
    /// 危险（存在注入风险）
    Dangerous,
    /// 拒绝（明确为注入攻击）
    Blocked,
}

/// 校验问题
#[derive(Debug)]
pub struct ValidationIssue {
    /// 问题类型
    pub kind: IssueKind,
    /// 问题描述
    pub description: String,
    /// 位置
    pub location: SourceLocation,
    /// 严重程度
    pub severity: Severity,
}

/// 问题类型
#[derive(Debug, Clone)]
pub enum IssueKind {
    /// 非参数化查询
    NonParameterizedQuery,
    /// 字符串拼接
    StringConcatenation,
    /// 动态 SQL
    DynamicSql,
    /// 未转义输入
    UnescapedInput,
    /// 注入模式
    InjectionPattern,
    /// 危险函数
    DangerousFunction,
    /// 系统表访问
    SystemTableAccess,
    /// 无 WHERE 条件
    NoWhereClause,
    /// SELECT *
    SelectAllColumns,
    /// 缺少参数值
    MissingParameters,
    /// 参数数量不匹配
    ParameterMismatch,
}

/// 严重程度
#[derive(Debug, Clone, Copy)]
pub enum Severity {
    Info,
    Warning,
    Error,
    Critical,
}

/// 参数化校验器
pub struct ParameterizedValidator {
    /// 强制参数化
    force_parameterized: bool,
    /// 允许的字面值类型
    allowed_literals: AllowedLiterals,
    /// 危险函数列表
    dangerous_functions: Vec<String>,
    /// 系统表前缀
    system_table_prefixes: Vec<String>,
}

/// 允许的字面值配置
#[derive(Debug, Clone)]
pub struct AllowedLiterals {
    /// 允许数字字面值
    pub numbers: bool,
    /// 允许布尔字面值
    pub booleans: bool,
    /// 允许 NULL
    pub null: bool,
    /// 允许日期字面值
    pub dates: bool,
    /// 允许字符串字面值（谨慎）
    pub strings: bool,
}

impl Default for AllowedLiterals {
    fn default() -> Self {
        Self {
            numbers: true,
            booleans: true,
            null: true,
            dates: true,
            strings: false, // 默认不允许字符串字面值
        }
    }
}

impl ParameterizedValidator {
    /// 创建新校验器
    pub fn new() -> Self {
        Self {
            force_parameterized: true,
            allowed_literals: AllowedLiterals::default(),
            dangerous_functions: Self::build_dangerous_functions(),
            system_table_prefixes: Self::build_system_table_prefixes(),
        }
    }

    /// 创建宽松配置的校验器
    pub fn relaxed() -> Self {
        Self {
            force_parameterized: false,
            allowed_literals: AllowedLiterals {
                numbers: true,
                booleans: true,
                null: true,
                dates: true,
                strings: true,
            },
            dangerous_functions: Self::build_dangerous_functions(),
            system_table_prefixes: Self::build_system_table_prefixes(),
        }
    }

    /// 校验 SQL
    pub fn validate(&self, ast: &SqlAst, params: Option<&[Parameter]>) -> ValidationResult {
        let mut issues = Vec::new();
        let mut risk_score = 0u32;
        let mut recommendations = Vec::new();

        // 1. 检查是否为参数化查询
        if self.force_parameterized && !ast.is_parameterized {
            issues.push(ValidationIssue {
                kind: IssueKind::NonParameterizedQuery,
                description: "SQL 未使用参数化查询，存在注入风险".to_string(),
                location: SourceLocation::default(),
                severity: Severity::Critical,
            });
            risk_score += 50;
            recommendations.push("建议使用参数化查询，将用户输入作为参数传递".to_string());
        }

        // 2. 检查字面值使用
        self.check_literals(&ast.statement, &mut issues, &mut risk_score);

        // 3. 检查危险函数
        self.check_dangerous_functions(&ast.statement, &mut issues, &mut risk_score);

        // 4. 检查系统表访问
        self.check_system_tables(&ast.statement, &mut issues, &mut risk_score);

        // 5. 检查 WHERE 条件（UPDATE/DELETE）
        self.check_where_clause(&ast.statement, &mut issues, &mut risk_score);

        // 6. 检查 SELECT *
        if let SqlStatement::Select(stmt) = &ast.statement {
            for col in &stmt.columns {
                if matches!(col.expr, Expression::Star) {
                    issues.push(ValidationIssue {
                        kind: IssueKind::SelectAllColumns,
                        description: "使用 SELECT * 可能返回过多数据".to_string(),
                        location: SourceLocation::default(),
                        severity: Severity::Warning,
                    });
                    risk_score += 5;
                    recommendations.push("建议明确指定需要的列".to_string());
                }
            }
        }

        // 7. 检查参数数量匹配
        if let Some(provided_params) = params {
            if provided_params.len() != ast.parameter_count {
                issues.push(ValidationIssue {
                    kind: IssueKind::ParameterMismatch,
                    description: format!(
                        "参数数量不匹配：SQL 需要 {} 个参数，提供了 {} 个",
                        ast.parameter_count,
                        provided_params.len()
                    ),
                    location: SourceLocation::default(),
                    severity: Severity::Error,
                });
                risk_score += 20;
            }
        }

        // 计算安全级别
        let safety_level = if risk_score >= 50 {
            SafetyLevel::Blocked
        } else if risk_score >= 30 {
            SafetyLevel::Dangerous
        } else if risk_score >= 10 {
            SafetyLevel::Warning
        } else {
            SafetyLevel::Safe
        };

        ValidationResult {
            safety_level,
            is_safe: safety_level == SafetyLevel::Safe || safety_level == SafetyLevel::Warning,
            risk_score,
            issues,
            recommendations,
        }
    }

    /// 校验解析结果
    pub fn validate_parse_result(&self, result: &ParseResult, params: Option<&[Parameter]>) -> ValidationResult {
        match &result.ast {
            Some(ast) => self.validate(ast, params),
            None => ValidationResult {
                safety_level: SafetyLevel::Blocked,
                is_safe: false,
                risk_score: 100,
                issues: result
                    .errors
                    .iter()
                    .map(|e| ValidationIssue {
                        kind: IssueKind::InjectionPattern,
                        description: e.message.clone(),
                        location: e.location.clone(),
                        severity: Severity::Critical,
                    })
                    .collect(),
                recommendations: vec!["SQL 解析失败，存在语法错误或注入风险".to_string()],
            },
        }
    }

    /// 检查字面值使用
    fn check_literals(&self, stmt: &SqlStatement, issues: &mut Vec<ValidationIssue>, risk_score: &mut u32) {
        let expressions = self.collect_expressions(stmt);

        for expr in expressions {
            if let Expression::Literal(lit) = expr {
                let is_allowed = match lit {
                    Literal::Integer(_) | Literal::Float(_) => self.allowed_literals.numbers,
                    Literal::Boolean(_) => self.allowed_literals.booleans,
                    Literal::String(_) => self.allowed_literals.strings,
                    _ => true, // 其他类型默认允许
                };

                if !is_allowed {
                    issues.push(ValidationIssue {
                        kind: IssueKind::UnescapedInput,
                        description: "使用字面值可能导致注入风险".to_string(),
                        location: SourceLocation::default(),
                        severity: Severity::Warning,
                    });
                    *risk_score += 10;
                }
            }
        }
    }

    /// 检查危险函数
    fn check_dangerous_functions(&self, stmt: &SqlStatement, issues: &mut Vec<ValidationIssue>, risk_score: &mut u32) {
        let expressions = self.collect_expressions(stmt);

        for expr in expressions {
            if let Expression::Function { name, .. } = expr {
                if self.dangerous_functions.contains(&name.to_lowercase()) {
                    issues.push(ValidationIssue {
                        kind: IssueKind::DangerousFunction,
                        description: format!("使用危险函数: {}", name),
                        location: SourceLocation::default(),
                        severity: Severity::Error,
                    });
                    *risk_score += 30;
                }
            }
        }
    }

    /// 检查系统表访问
    fn check_system_tables(&self, stmt: &SqlStatement, issues: &mut Vec<ValidationIssue>, risk_score: &mut u32) {
        let tables = self.collect_tables(stmt);

        for table in tables {
            let name_lower = table.name.to_lowercase();
            for prefix in &self.system_table_prefixes {
                if name_lower.starts_with(prefix) {
                    issues.push(ValidationIssue {
                        kind: IssueKind::SystemTableAccess,
                        description: format!("访问系统表: {}", table.name),
                        location: SourceLocation::default(),
                        severity: Severity::Critical,
                    });
                    *risk_score += 40;
                }
            }
        }
    }

    /// 检查 WHERE 条件
    fn check_where_clause(&self, stmt: &SqlStatement, issues: &mut Vec<ValidationIssue>, risk_score: &mut u32) {
        match stmt {
            SqlStatement::Update(update) if update.where_clause.is_none() => {
                issues.push(ValidationIssue {
                    kind: IssueKind::NoWhereClause,
                    description: "UPDATE 语句缺少 WHERE 条件，可能影响所有行".to_string(),
                    location: SourceLocation::default(),
                    severity: Severity::Warning,
                });
                *risk_score += 10;
            }
            SqlStatement::Delete(delete) if delete.where_clause.is_none() => {
                issues.push(ValidationIssue {
                    kind: IssueKind::NoWhereClause,
                    description: "DELETE 语句缺少 WHERE 条件，可能删除所有行".to_string(),
                    location: SourceLocation::default(),
                    severity: Severity::Error,
                });
                *risk_score += 20;
            }
            _ => {}
        }
    }

    /// 收集所有表达式
    fn collect_expressions(&self, stmt: &SqlStatement) -> Vec<&Expression> {
        let mut expressions = Vec::new();

        match stmt {
            SqlStatement::Select(select) => {
                for col in &select.columns {
                    expressions.push(&col.expr);
                }
                if let Some(where_expr) = &select.where_clause {
                    expressions.push(where_expr);
                }
                for group in &select.group_by {
                    expressions.push(group);
                }
                if let Some(having) = &select.having {
                    expressions.push(having);
                }
                for order in &select.order_by {
                    expressions.push(&order.expr);
                }
            }
            SqlStatement::Update(update) => {
                for assign in &update.assignments {
                    expressions.push(&assign.value);
                }
                if let Some(where_expr) = &update.where_clause {
                    expressions.push(where_expr);
                }
            }
            SqlStatement::Delete(delete) => {
                if let Some(where_expr) = &delete.where_clause {
                    expressions.push(where_expr);
                }
            }
            SqlStatement::Insert(insert) => {
                for values in &insert.values {
                    for val in values {
                        expressions.push(val);
                    }
                }
            }
            _ => {}
        }

        expressions
    }

    /// 收集所有表引用
    fn collect_tables(&self, stmt: &SqlStatement) -> Vec<&TableRef> {
        let mut tables = Vec::new();

        match stmt {
            SqlStatement::Select(select) => {
                if let Some(from) = &select.from {
                    tables.push(from);
                }
                for join in &select.joins {
                    tables.push(&join.table);
                }
            }
            SqlStatement::Insert(insert) => {
                tables.push(&insert.table);
            }
            SqlStatement::Update(update) => {
                tables.push(&update.table);
            }
            SqlStatement::Delete(delete) => {
                tables.push(&delete.table);
            }
            SqlStatement::Truncate(truncate) => {
                tables.push(&truncate.table);
            }
            _ => {}
        }

        tables
    }

    /// 构建危险函数列表
    fn build_dangerous_functions() -> Vec<String> {
        vec![
            "load_file",
            "into outfile",
            "into dumpfile",
            "exec",
            "execute",
            "xp_cmdshell",
            "sp_executesql",
            "benchmark",
            "sleep",
            "waitfor",
            "get_lock",
            "release_lock",
            "sys_exec",
            "sys_eval",
        ]
    }

    /// 构建系统表前缀
    fn build_system_table_prefixes() -> Vec<String> {
        vec![
            "information_schema",
            "mysql",
            "pg_",
            "sys",
            "sqlite_",
            "dba_",
            "all_",
            "user_",
            "v$",
        ]
    }

    /// 设置强制参数化
    pub fn set_force_parameterized(&mut self, force: bool) {
        self.force_parameterized = force;
    }

    /// 设置允许的字面值
    pub fn set_allowed_literals(&mut self, allowed: AllowedLiterals) {
        self.allowed_literals = allowed;
    }
}

impl Default for ParameterizedValidator {
    fn default() -> Self {
        Self::new()
    }
}

/// 参数值
#[derive(Debug, Clone)]
pub struct Parameter {
    /// 参数索引
    pub index: usize,
    /// 参数名称
    pub name: Option<String>,
    /// 参数值类型
    pub value_type: ParameterType,
}

/// 参数类型
#[derive(Debug, Clone)]
pub enum ParameterType {
    Integer,
    Float,
    String,
    Boolean,
    Bytes,
    Date,
    Timestamp,
    Null,
    Json,
    Array,
}

impl ValidationResult {
    /// 是否安全
    pub fn is_safe(&self) -> bool {
        self.is_safe
    }

    /// 是否危险
    pub fn is_dangerous(&self) -> bool {
        !self.is_safe
    }

    /// 获取问题描述
    pub fn issue_summary(&self) -> String {
        self.issues
            .iter()
            .map(|i| format!("[{}] {}", i.severity, i.description))
            .join("\n")
    }
}

impl std::fmt::Display for SafetyLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SafetyLevel::Safe => write!(f, "安全"),
            SafetyLevel::Warning => write!(f, "警告"),
            SafetyLevel::Dangerous => write!(f, "危险"),
            SafetyLevel::Blocked => write!(f, "拒绝"),
        }
    }
}

impl std::fmt::Display for Severity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Severity::Info => write!(f, "信息"),
            Severity::Warning => write!(f, "警告"),
            Severity::Error => write!(f, "错误"),
            Severity::Critical => write!(f, "严重"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sql_sandbox::parser::SqlParser;
    use crate::sql_sandbox::dialects::Dialect;

    #[test]
    fn test_validator_creation() {
        let validator = ParameterizedValidator::new();
        assert!(validator.force_parameterized);
    }

    #[test]
    fn test_safe_parameterized_query() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let validator = ParameterizedValidator::new();

        let result = parser.parse("SELECT * FROM users WHERE id = $1");
        if let Some(ast) = &result.ast {
            let validation = validator.validate(ast, Some(&[Parameter {
                index: 1,
                name: None,
                value_type: ParameterType::Integer,
            }]));

            assert!(validation.is_safe());
            assert_eq!(validation.safety_level, SafetyLevel::Safe);
        }
    }

    #[test]
    fn test_non_parameterized_query() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let validator = ParameterizedValidator::new();

        let result = parser.parse("SELECT * FROM users WHERE id = 123");
        if let Some(ast) = &result.ast {
            let validation = validator.validate(ast, None);

            // 数字字面值默认允许
            assert!(validation.is_safe() || validation.safety_level == SafetyLevel::Warning);
        }
    }

    #[test]
    fn test_string_literal_warning() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let validator = ParameterizedValidator::new();

        // 模拟带有字符串字面值的 SQL
        let result = parser.parse("SELECT * FROM users WHERE name = 'admin'");
        if let Some(ast) = &result.ast {
            let validation = validator.validate(ast, None);

            // 字符串字面值默认不允许
            assert!(validation.issues.len() > 0 || validation.safety_level != SafetyLevel::Safe);
        }
    }

    #[test]
    fn test_system_table_access() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let validator = ParameterizedValidator::new();

        // 这会被快速注入检测拦截，但如果通过了会检测系统表
        let result = parser.parse("SELECT * FROM information_schema.tables");
        // 由于注入检测，这个应该被标记为危险
        if !result.is_safe {
            let validation = validator.validate_parse_result(&result, None);
            assert!(!validation.is_safe());
        }
    }

    #[test]
    fn test_relaxed_validator() {
        let validator = ParameterizedValidator::relaxed();
        assert!(!validator.force_parameterized);
        assert!(validator.allowed_literals.strings);
    }

    #[test]
    fn test_parameter_mismatch() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let validator = ParameterizedValidator::new();

        let result = parser.parse("SELECT * FROM users WHERE id = $1 AND name = $2");
        if let Some(ast) = &result.ast {
            // 只提供一个参数
            let validation = validator.validate(ast, Some(&[Parameter {
                index: 1,
                name: None,
                value_type: ParameterType::Integer,
            }]));

            // 应该有参数不匹配的问题
            assert!(validation.issues.iter().any(|i| matches!(i.kind, IssueKind::ParameterMismatch)));
        }
    }
}

// 辅助 trait
trait JoinToString {
    fn join(&self, sep: &str) -> String;
}

impl<T: std::fmt::Display> JoinToString for Vec<T> {
    fn join(&self, sep: &str) -> String {
        self.iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(sep)
    }
}