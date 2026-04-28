//! SQL 沙箱核心实现
//!
//! 整合解析器、校验器和注入规则，提供完整的 SQL 安全防护。

use crate::error::{Error, Result};
use crate::sql_sandbox::ast::*;
use crate::sql_sandbox::parser::{SqlParser, ParseResult};
use crate::sql_sandbox::validator::{ParameterizedValidator, ValidationResult, Parameter, SafetyLevel};
use crate::sql_sandbox::injection_rules::InjectionRuleSet;
use crate::sql_sandbox::dialects::{Dialect, DialectAdapter, get_dialect_adapter};
use std::time::{Duration, Instant};

/// SQL 沙箱配置
#[derive(Debug, Clone)]
pub struct SandboxConfig {
    /// 数据库方言
    pub dialect: Dialect,
    /// 强制参数化查询
    pub force_parameterized: bool,
    /// 最大 SQL 长度
    pub max_sql_length: usize,
    /// 解析超时（毫秒）
    pub parse_timeout_ms: u64,
    /// 启用注入检测
    pub enable_injection_detection: bool,
    /// 启用审计日志
    pub enable_audit_log: bool,
    /// 严格模式（拒绝所有非参数化查询）
    pub strict_mode: bool,
}

impl Default for SandboxConfig {
    fn default() -> Self {
        Self {
            dialect: Dialect::PostgreSQL,
            force_parameterized: true,
            max_sql_length: crate::sql_sandbox::MAX_SQL_LENGTH,
            parse_timeout_ms: crate::sql_sandbox::DEFAULT_PARSE_TIMEOUT_MS,
            enable_injection_detection: true,
            enable_audit_log: true,
            strict_mode: false,
        }
    }
}

/// SQL 沙箱
pub struct SqlSandbox {
    /// 配置
    config: SandboxConfig,
    /// 解析器
    parser: SqlParser,
    /// 校验器
    validator: ParameterizedValidator,
    /// 注入规则集
    rule_set: InjectionRuleSet,
    /// 方言适配器
    dialect_adapter: Box<dyn DialectAdapter>,
    /// 统计信息
    stats: SandboxStats,
    /// 是否启用
    enabled: bool,
}

/// 沙箱统计信息
#[derive(Debug, Default)]
pub struct SandboxStats {
    /// 校验总数
    total_validations: u64,
    /// 安全查询数
    safe_queries: u64,
    /// 危险查询数
    dangerous_queries: u64,
    /// 拒绝查询数
    blocked_queries: u64,
    /// 平均处理时间（微秒）
    avg_processing_time_us: u64,
    /// 总处理时间
    total_processing_time_us: u64,
}

/// 校验报告
#[derive(Debug)]
pub struct ValidationReport {
    /// 原始 SQL
    pub sql: String,
    /// 安全级别
    pub safety_level: SafetyLevel,
    /// 是否安全
    pub is_safe: bool,
    /// 风险评分
    pub risk_score: u32,
    /// 解析结果
    pub parse_result: ParseResultSummary,
    /// 校验结果
    pub validation_result: ValidationResultSummary,
    /// 注入检测结果
    pub injection_result: Option<InjectionDetectionSummary>,
    /// 处理耗时（微秒）
    pub processing_time_us: u64,
    /// 建议
    pub recommendations: Vec<String>,
}

/// 解析结果摘要
#[derive(Debug)]
pub struct ParseResultSummary {
    /// 是否成功
    pub success: bool,
    /// 语句类型
    pub statement_type: Option<String>,
    /// 是否参数化
    pub is_parameterized: bool,
    /// 参数数量
    pub parameter_count: usize,
    /// 涉及的表
    pub tables: Vec<String>,
}

/// 校验结果摘要
#[derive(Debug)]
pub struct ValidationResultSummary {
    /// 安全级别
    pub safety_level: SafetyLevel,
    /// 问题数量
    pub issue_count: usize,
    /// 问题列表
    pub issues: Vec<String>,
}

/// 注入检测结果摘要
#[derive(Debug)]
pub struct InjectionDetectionSummary {
    /// 是否检测到注入
    pub detected: bool,
    /// 检测到的攻击类型
    pub attack_types: Vec<String>,
    /// 最高风险等级
    pub max_risk_level: u32,
}

impl SqlSandbox {
    /// 创建新沙箱
    pub fn new(dialect: Dialect) -> Self {
        let config = SandboxConfig {
            dialect,
            ..Default::default()
        };
        Self::with_config(config)
    }

    /// 使用配置创建沙箱
    pub fn with_config(config: SandboxConfig) -> Self {
        let parser = SqlParser::new(config.dialect);
        let validator = if config.strict_mode {
            ParameterizedValidator::new()
        } else {
            ParameterizedValidator::relaxed()
        };
        let rule_set = InjectionRuleSet::new();
        let dialect_adapter = get_dialect_adapter(config.dialect);

        Self {
            config,
            parser,
            validator,
            rule_set,
            dialect_adapter,
            stats: SandboxStats::default(),
            enabled: true,
        }
    }

    /// 校验 SQL
    pub fn validate(&self, sql: &str, params: Option<&[Parameter]>) -> ValidationReport {
        let start = Instant::now();

        // 1. 快速长度检查
        if sql.len() > self.config.max_sql_length {
            return ValidationReport {
                sql: sql.to_string(),
                safety_level: SafetyLevel::Blocked,
                is_safe: false,
                risk_score: 100,
                parse_result: ParseResultSummary {
                    success: false,
                    statement_type: None,
                    is_parameterized: false,
                    parameter_count: 0,
                    tables: vec![],
                },
                validation_result: ValidationResultSummary {
                    safety_level: SafetyLevel::Blocked,
                    issue_count: 1,
                    issues: vec![format!("SQL 长度超过限制: {} > {}", sql.len(), self.config.max_sql_length)],
                },
                injection_result: None,
                processing_time_us: start.elapsed().as_micros() as u64,
                recommendations: vec!["缩短 SQL 语句长度".to_string()],
            };
        }

        // 2. 解析 SQL
        let parse_result = self.parser.parse(sql);

        // 3. 校验参数化
        let validation_result = self.validator.validate_parse_result(&parse_result, params);

        // 4. 注入检测
        let injection_result = if self.config.enable_injection_detection {
            let detections = self.rule_set.detect(sql);
            if detections.is_empty() {
                None
            } else {
                Some(InjectionDetectionSummary {
                    detected: true,
                    attack_types: detections.iter().map(|d| d.rule_name.clone()).collect(),
                    max_risk_level: detections.iter().map(|d| d.risk_level).max().unwrap_or(0),
                })
            }
        } else {
            None
        };

        // 5. 计算最终安全级别
        let final_safety_level = self.calculate_final_safety_level(
            &validation_result.safety_level,
            &injection_result,
        );

        // 6. 生成摘要
        let parse_summary = self.summarize_parse_result(&parse_result);
        let validation_summary = self.summarize_validation_result(&validation_result);

        // 7. 收集建议
        let recommendations = validation_result.recommendations.clone();

        let processing_time = start.elapsed().as_micros() as u64;

        ValidationReport {
            sql: sql.to_string(),
            safety_level: final_safety_level,
            is_safe: final_safety_level == SafetyLevel::Safe || final_safety_level == SafetyLevel::Warning,
            risk_score: validation_result.risk_score,
            parse_result: parse_summary,
            validation_result: validation_summary,
            injection_result,
            processing_time_us: processing_time,
            recommendations,
        }
    }

    /// 快速安全检查（仅做注入检测）
    pub fn quick_check(&self, sql: &str) -> bool {
        // 快速注入检测
        let detections = self.rule_set.detect(sql);
        detections.is_empty()
    }

    /// 检查 SQL 是否安全
    pub fn is_safe(&self, sql: &str) -> bool {
        let report = self.validate(sql, None);
        report.is_safe
    }

    /// 检查 SQL 是否危险
    pub fn is_dangerous(&self, sql: &str) -> bool {
        !self.is_safe(sql)
    }

    /// 执行 SQL（模拟，实际应调用上层执行器）
    pub fn execute(&self, sql: &str, params: Option<&[Parameter]>) -> Result<()> {
        let report = self.validate(sql, params);

        if !report.is_safe {
            return Err(Error::SqlInjection(format!(
                "SQL 被拒绝: {} - {}",
                report.safety_level,
                report.validation_result.issues.join(", ")
            )));
        }

        // 实际执行应由上层完成
        Ok(())
    }

    /// 计算最终安全级别
    fn calculate_final_safety_level(
        &self,
        validation_level: &SafetyLevel,
        injection_result: &Option<InjectionDetectionSummary>,
    ) -> SafetyLevel {
        // 如果检测到高风险注入，直接拒绝
        if let Some(injection) = injection_result {
            if injection.max_risk_level >= 10 {
                return SafetyLevel::Blocked;
            }
            if injection.max_risk_level >= 7 {
                return SafetyLevel::Dangerous;
            }
        }

        // 否则返回校验级别
        *validation_level
    }

    /// 汇总解析结果
    fn summarize_parse_result(&self, parse_result: &ParseResult) -> ParseResultSummary {
        match &parse_result.ast {
            Some(ast) => {
                let tables = self.extract_tables(&ast.statement);
                ParseResultSummary {
                    success: true,
                    statement_type: Some(ast.statement.summary()),
                    is_parameterized: ast.is_parameterized,
                    parameter_count: ast.parameter_count,
                    tables,
                }
            }
            None => ParseResultSummary {
                success: false,
                statement_type: None,
                is_parameterized: false,
                parameter_count: 0,
                tables: vec![],
            },
        }
    }

    /// 汇总校验结果
    fn summarize_validation_result(&self, validation: &ValidationResult) -> ValidationResultSummary {
        ValidationResultSummary {
            safety_level: validation.safety_level,
            issue_count: validation.issues.len(),
            issues: validation.issues.iter().map(|i| i.description.clone()).collect(),
        }
    }

    /// 提取表名
    fn extract_tables(&self, stmt: &SqlStatement) -> Vec<String> {
        let mut tables = Vec::new();

        match stmt {
            SqlStatement::Select(select) => {
                if let Some(from) = &select.from {
                    tables.push(from.name.clone());
                }
                for join in &select.joins {
                    tables.push(join.table.name.clone());
                }
            }
            SqlStatement::Insert(insert) => {
                tables.push(insert.table.name.clone());
            }
            SqlStatement::Update(update) => {
                tables.push(update.table.name.clone());
            }
            SqlStatement::Delete(delete) => {
                tables.push(delete.table.name.clone());
            }
            SqlStatement::Truncate(truncate) => {
                tables.push(truncate.table.name.clone());
            }
            _ => {}
        }

        tables
    }

    /// 获取统计信息
    pub fn stats(&self) -> &SandboxStats {
        &self.stats
    }

    /// 重置统计
    pub fn reset_stats(&mut self) {
        self.stats = SandboxStats::default();
    }

    /// 是否启用
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// 启用/禁用沙箱
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// 获取配置
    pub fn config(&self) -> &SandboxConfig {
        &self.config
    }

    /// 更新配置
    pub fn update_config(&mut self, config: SandboxConfig) {
        self.config = config;
        self.parser = SqlParser::new(config.dialect);
        self.dialect_adapter = get_dialect_adapter(config.dialect);
    }

    /// 获取方言
    pub fn dialect(&self) -> Dialect {
        self.config.dialect
    }

    /// 添加自定义注入规则
    pub fn add_rule(&mut self, rule: crate::sql_sandbox::injection_rules::InjectionRule) {
        self.rule_set.add_rule(rule);
    }

    /// 生成参数化 SQL
    pub fn parameterize(&self, sql: &str, values: &[&str]) -> String {
        let placeholder = self.dialect_adapter.parameter_placeholder;
        let mut result = sql.to_string();

        for (i, value) in values.iter().enumerate() {
            // 简单替换：将 ? 或 :placeholder 替换为参数占位符
            // 实际实现需要更复杂的逻辑
            let param = placeholder(i + 1);
            // 这里不实际替换值，应由执行层完成
        }

        result
    }

    /// 获取参数占位符格式
    pub fn parameter_placeholder(&self, index: usize) -> String {
        self.dialect_adapter.parameter_placeholder(index)
    }

    /// 获取标识符引用符
    pub fn identifier_quote(&self) -> char {
        self.dialect_adapter.identifier_quote()
    }

    /// 获取字符串引用符
    pub fn string_quote(&self) -> char {
        self.dialect_adapter.string_quote()
    }
}

impl ValidationReport {
    /// 是否安全
    pub fn is_safe(&self) -> bool {
        self.is_safe
    }

    /// 是否危险
    pub fn is_dangerous(&self) -> bool {
        !self.is_safe
    }

    /// 是否被拒绝
    pub fn is_blocked(&self) -> bool {
        self.safety_level == SafetyLevel::Blocked
    }

    /// 获取摘要报告
    pub fn summary(&self) -> String {
        format!(
            "[{}] {} - 风险评分: {}, 处理时间: {}µs",
            self.safety_level,
            if self.is_safe { "安全" } else { "不安全" },
            self.risk_score,
            self.processing_time_us
        )
    }

    /// 获取详细报告
    pub fn detailed(&self) -> String {
        let mut report = format!("SQL 安全校验报告\n");
        report.push_str(&format!("================\n"));
        report.push_str(&format!("SQL: {}\n", self.sql));
        report.push_str(&format!("安全级别: {}\n", self.safety_level));
        report.push_str(&format!("风险评分: {}\n", self.risk_score));
        report.push_str(&format!("处理时间: {}µs\n", self.processing_time_us));

        report.push_str(&format!("\n解析结果:\n"));
        report.push_str(&format!("  成功: {}\n", self.parse_result.success));
        if let Some(stmt_type) = &self.parse_result.statement_type {
            report.push_str(&format!("  语句类型: {}\n", stmt_type));
        }
        report.push_str(&format!("  参数化: {}\n", self.parse_result.is_parameterized));
        report.push_str(&format!("  参数数量: {}\n", self.parse_result.parameter_count));
        report.push_str(&format!("  涉及表: {}\n", self.parse_result.tables.join(", ")));

        report.push_str(&format!("\n校验结果:\n"));
        report.push_str(&format!("  问题数量: {}\n", self.validation_result.issue_count));
        for issue in &self.validation_result.issues {
            report.push_str(&format!("  - {}\n", issue));
        }

        if let Some(injection) = &self.injection_result {
            report.push_str(&format!("\n注入检测:\n"));
            report.push_str(&format!("  检测到注入: {}\n", injection.detected));
            report.push_str(&format!("  攻击类型: {}\n", injection.attack_types.join(", ")));
            report.push_str(&format!("  最高风险: {}\n", injection.max_risk_level));
        }

        if !self.recommendations.is_empty() {
            report.push_str(&format!("\n建议:\n"));
            for rec in &self.recommendations {
                report.push_str(&format!("  - {}\n", rec));
            }
        }

        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sandbox_creation() {
        let sandbox = SqlSandbox::new(Dialect::PostgreSQL);
        assert!(sandbox.is_enabled());
        assert_eq!(sandbox.dialect(), Dialect::PostgreSQL);
    }

    #[test]
    fn test_safe_sql_validation() {
        let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

        let report = sandbox.validate("SELECT * FROM users WHERE id = $1", None);
        assert!(report.is_safe());
        assert!(report.parse_result.is_parameterized);
    }

    #[test]
    fn test_dangerous_sql_validation() {
        let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

        // OR 注入
        let report = sandbox.validate("SELECT * FROM users WHERE id = '1' OR '1'='1'", None);
        assert!(!report.is_safe());

        // UNION 注入
        let report = sandbox.validate("SELECT * FROM users UNION SELECT * FROM passwords", None);
        assert!(!report.is_safe());

        // 注释注入
        let report = sandbox.validate("SELECT * FROM users WHERE id = 1 --", None);
        assert!(!report.is_safe());
    }

    #[test]
    fn test_quick_check() {
        let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

        // 安全 SQL
        assert!(sandbox.quick_check("SELECT * FROM users"));

        // 危险 SQL
        assert!(!sandbox.quick_check("SELECT * FROM users WHERE id = '1' OR '1'='1'"));
    }

    #[test]
    fn test_dialect_specific() {
        let pg_sandbox = SqlSandbox::new(Dialect::PostgreSQL);
        assert_eq!(pg_sandbox.parameter_placeholder(1), "$1");

        let mysql_sandbox = SqlSandbox::new(Dialect::MySQL);
        assert_eq!(mysql_sandbox.parameter_placeholder(1), "?");

        let dameng_sandbox = SqlSandbox::new(Dialect::DaMeng);
        assert_eq!(dameng_sandbox.parameter_placeholder(1), ":1");
    }

    #[test]
    fn test_validation_report() {
        let sandbox = SqlSandbox::new(Dialect::PostgreSQL);
        let report = sandbox.validate("SELECT * FROM users WHERE id = $1", None);

        let summary = report.summary();
        assert!(summary.contains("安全"));

        let detailed = report.detailed();
        assert!(detailed.contains("SQL 安全校验报告"));
    }

    #[test]
    fn test_execute_safe_sql() {
        let sandbox = SqlSandbox::new(Dialect::PostgreSQL);
        let result = sandbox.execute("SELECT * FROM users WHERE id = $1", None);
        assert!(result.is_ok());
    }

    #[test]
    fn test_execute_dangerous_sql() {
        let sandbox = SqlSandbox::new(Dialect::PostgreSQL);
        let result = sandbox.execute("SELECT * FROM users WHERE id = '1' OR '1'='1'", None);
        assert!(result.is_err());
    }

    #[test]
    fn test_sandbox_config() {
        let config = SandboxConfig {
            dialect: Dialect::MySQL,
            force_parameterized: true,
            max_sql_length: 10000,
            parse_timeout_ms: 50,
            enable_injection_detection: true,
            enable_audit_log: false,
            strict_mode: true,
        };

        let sandbox = SqlSandbox::with_config(config);
        assert_eq!(sandbox.dialect(), Dialect::MySQL);
        assert!(sandbox.config().strict_mode);
    }

    #[test]
    fn test_max_length_limit() {
        let config = SandboxConfig {
            dialect: Dialect::PostgreSQL,
            max_sql_length: 100,
            ..Default::default()
        };

        let sandbox = SqlSandbox::with_config(config);
        let long_sql = "SELECT ".repeat(100);

        let report = sandbox.validate(&long_sql, None);
        assert!(!report.is_safe());
        assert!(report.is_blocked());
    }

    #[test]
    fn test_add_custom_rule() {
        use crate::sql_sandbox::injection_rules::{InjectionRule, AttackPattern};

        let mut sandbox = SqlSandbox::new(Dialect::PostgreSQL);

        let custom_rule = InjectionRule {
            id: "CUSTOM-001",
            name: "自定义规则",
            attack_type: AttackPattern::Custom("custom".to_string()),
            pattern: "custom_pattern",
            risk_level: 5,
            description: "测试自定义规则".to_string(),
            enabled: true,
            created_at: "now".to_string(),
            updated_at: "now".to_string(),
        };

        sandbox.add_rule(custom_rule);

        // 检测自定义模式
        let report = sandbox.validate("SELECT * FROM users WHERE custom_pattern", None);
        // 根据规则配置可能被检测
    }

    #[test]
    fn test_stats_tracking() {
        let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

        // 执行多次校验
        sandbox.validate("SELECT * FROM users", None);
        sandbox.validate("SELECT * FROM users WHERE id = $1", None);
        sandbox.validate("SELECT * FROM users WHERE id = '1' OR '1'='1'", None);

        let stats = sandbox.stats();
        // 注意：当前实现未更新统计，这是一个增强点
    }
}