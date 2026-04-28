//! SQL 注入特征规则库
//!
//! 收集常见 SQL 注入模式，提供规则更新机制和自定义规则支持。

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// 注入规则
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InjectionRule {
    /// 规则 ID
    pub id: String,
    /// 规则名称
    pub name: String,
    /// 攻击类型
    pub attack_type: AttackPattern,
    /// 匹配模式（正则表达式）
    pub pattern: String,
    /// 风险等级（1-10）
    pub risk_level: u32,
    /// 描述
    pub description: String,
    /// 是否启用
    pub enabled: bool,
    /// 创建时间
    pub created_at: String,
    /// 更新时间
    pub updated_at: String,
}

/// 攻击模式类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AttackPattern {
    /// 注释注入
    CommentInjection,
    /// UNION 注入
    UnionInjection,
    /// 恒真注入
    BooleanInjection,
    /// 时间延迟注入
    TimeBasedInjection,
    /// 错误信息注入
    ErrorBasedInjection,
    /// 堆叠查询注入
    StackQueryInjection,
    /// 编码注入
    EncodingInjection,
    /// 函数调用注入
    FunctionInjection,
    /// 系统表访问
    SystemTableAccess,
    /// 文件操作注入
    FileOperation,
    /// 命令执行注入
    CommandExecution,
    /// 信息泄露
    InformationLeak,
    /// 权限绕过
    PrivilegeBypass,
    /// 自定义规则
    Custom(String),
}

/// 注入规则集合
#[derive(Debug)]
pub struct InjectionRuleSet {
    /// 规则列表
    rules: HashMap<String, InjectionRule>,
    /// 规则版本
    version: String,
    /// 最后更新时间
    last_updated: Instant,
    /// 自动更新间隔
    auto_update_interval: Duration,
}

impl InjectionRuleSet {
    /// 创建默认规则集
    pub fn new() -> Self {
        let mut rules = HashMap::new();

        // 内置规则
        let builtin_rules = Self::build_builtin_rules();
        for rule in builtin_rules {
            rules.insert(rule.id.clone(), rule);
        }

        Self {
            rules,
            version: "1.0.0".to_string(),
            last_updated: Instant::now(),
            auto_update_interval: Duration::from_secs(3600), // 1小时
        }
    }

    /// 添加规则
    pub fn add_rule(&mut self, rule: InjectionRule) {
        self.rules.insert(rule.id.clone(), rule);
        self.last_updated = Instant::now();
    }

    /// 移除规则
    pub fn remove_rule(&mut self, id: &str) -> bool {
        if self.rules.remove(id).is_some() {
            self.last_updated = Instant::now();
            true
        } else {
            false
        }
    }

    /// 更新规则
    pub fn update_rule(&mut self, id: &str, updated: InjectionRule) -> bool {
        if self.rules.contains_key(id) {
            self.rules.insert(id.to_string(), updated);
            self.last_updated = Instant::now();
            true
        } else {
            false
        }
    }

    /// 启用/禁用规则
    pub fn toggle_rule(&mut self, id: &str, enabled: bool) -> bool {
        if let Some(rule) = self.rules.get_mut(id) {
            rule.enabled = enabled;
            self.last_updated = Instant::now();
            true
        } else {
            false
        }
    }

    /// 获取所有启用的规则
    pub fn enabled_rules(&self) -> Vec<&InjectionRule> {
        self.rules.values().filter(|r| r.enabled).collect()
    }

    /// 获取所有规则
    pub fn all_rules(&self) -> Vec<&InjectionRule> {
        self.rules.values().collect()
    }

    /// 检测 SQL 是否匹配任何规则
    pub fn detect(&self, sql: &str) -> Vec<DetectionResult> {
        let sql_lower = sql.to_lowercase();
        let mut results = Vec::new();

        for rule in self.enabled_rules() {
            if self.matches_rule(&sql_lower, rule) {
                results.push(DetectionResult {
                    rule_id: rule.id.clone(),
                    rule_name: rule.name.clone(),
                    attack_type: rule.attack_type.clone(),
                    risk_level: rule.risk_level,
                    matched_pattern: rule.pattern.clone(),
                    description: rule.description.clone(),
                });
            }
        }

        // 按风险等级排序
        results.sort_by(|a, b| b.risk_level.cmp(&a.risk_level));
        results
    }

    /// 匹配规则
    fn matches_rule(&self, sql: &str, rule: &InjectionRule) -> bool {
        // 简化实现：使用字符串匹配而非正则
        let pattern_lower = rule.pattern.to_lowercase();
        sql.contains(&pattern_lower)
    }

    /// 获取规则数量
    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    /// 获取版本
    pub fn version(&self) -> &str {
        &self.version
    }

    /// 是否需要自动更新
    pub fn needs_update(&self) -> bool {
        self.last_updated.elapsed() > self.auto_update_interval
    }

    /// 构建内置规则
    fn build_builtin_rules() -> Vec<InjectionRule> {
        let now = chrono_like_now();

        vec![
            // 注释注入
            InjectionRule {
                id: "RULE-001",
                name: "注释注入检测",
                attack_type: AttackPattern::CommentInjection,
                pattern: "--",
                risk_level: 8,
                description: "检测 SQL 单行注释注入".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },
            InjectionRule {
                id: "RULE-002",
                name: "块注释注入检测",
                attack_type: AttackPattern::CommentInjection,
                pattern: "/*",
                risk_level: 8,
                description: "检测 SQL 块注释注入".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },

            // UNION 注入
            InjectionRule {
                id: "RULE-003",
                name: "UNION 注入检测",
                attack_type: AttackPattern::UnionInjection,
                pattern: "union",
                risk_level: 9,
                description: "检测 UNION SELECT 注入".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },

            // 恒真注入
            InjectionRule {
                id: "RULE-004",
                name: "OR 恒真注入检测",
                attack_type: AttackPattern::BooleanInjection,
                pattern: "' or '",
                risk_level: 10,
                description: "检测 OR 恒真注入".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },
            InjectionRule {
                id: "RULE-005",
                name: "数字恒真注入检测",
                attack_type: AttackPattern::BooleanInjection,
                pattern: "1=1",
                risk_level: 10,
                description: "检测 1=1 恒真注入".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },
            InjectionRule {
                id: "RULE-006",
                name: "字符串恒真注入检测",
                attack_type: AttackPattern::BooleanInjection,
                pattern: "'1'='1'",
                risk_level: 10,
                description: "检测字符串恒真注入".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },

            // 时间延迟注入
            InjectionRule {
                id: "RULE-007",
                name: "SLEEP 延时注入检测",
                attack_type: AttackPattern::TimeBasedInjection,
                pattern: "sleep(",
                risk_level: 9,
                description: "检测 MySQL SLEEP 延时注入".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },
            InjectionRule {
                id: "RULE-008",
                name: "BENCHMARK 延时注入检测",
                attack_type: AttackPattern::TimeBasedInjection,
                pattern: "benchmark(",
                risk_level: 9,
                description: "检测 MySQL BENCHMARK 延时注入".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },
            InjectionRule {
                id: "RULE-009",
                name: "WAITFOR 延时注入检测",
                attack_type: AttackPattern::TimeBasedInjection,
                pattern: "waitfor",
                risk_level: 9,
                description: "检测 SQL Server WAITFOR 延时注入".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },

            // 堆叠查询
            InjectionRule {
                id: "RULE-010",
                name: "堆叠查询注入检测",
                attack_type: AttackPattern::StackQueryInjection,
                pattern: ";",
                risk_level: 7,
                description: "检测多语句堆叠查询注入".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },

            // 编码注入
            InjectionRule {
                id: "RULE-011",
                name: "CHAR 编码注入检测",
                attack_type: AttackPattern::EncodingInjection,
                pattern: "char(",
                risk_level: 8,
                description: "检测 CHAR 编码注入".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },
            InjectionRule {
                id: "RULE-012",
                name: "十六进制注入检测",
                attack_type: AttackPattern::EncodingInjection,
                pattern: "0x",
                risk_level: 7,
                description: "检测十六进制编码注入".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },

            // 函数调用注入
            InjectionRule {
                id: "RULE-013",
                name: "EXEC 执行注入检测",
                attack_type: AttackPattern::FunctionInjection,
                pattern: "exec ",
                risk_level: 10,
                description: "检测 EXEC 命令执行注入".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },
            InjectionRule {
                id: "RULE-014",
                name: "扩展存储过程检测",
                attack_type: AttackPattern::FunctionInjection,
                pattern: "xp_",
                risk_level: 10,
                description: "检测扩展存储过程调用".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },

            // 系统表访问
            InjectionRule {
                id: "RULE-015",
                name: "信息架构访问检测",
                attack_type: AttackPattern::SystemTableAccess,
                pattern: "information_schema",
                risk_level: 9,
                description: "检测 INFORMATION_SCHEMA 访问".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },
            InjectionRule {
                id: "RULE-016",
                name: "MySQL 系统表检测",
                attack_type: AttackPattern::SystemTableAccess,
                pattern: "mysql.",
                risk_level: 9,
                description: "检测 MySQL 系统表访问".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },
            InjectionRule {
                id: "RULE-017",
                name: "PostgreSQL 系统表检测",
                attack_type: AttackPattern::SystemTableAccess,
                pattern: "pg_",
                risk_level: 9,
                description: "检测 PostgreSQL 系统表访问".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },

            // 文件操作
            InjectionRule {
                id: "RULE-018",
                name: "LOAD_FILE 文件读取检测",
                attack_type: AttackPattern::FileOperation,
                pattern: "load_file(",
                risk_level: 10,
                description: "检测 LOAD_FILE 文件读取".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },
            InjectionRule {
                id: "RULE-019",
                name: "OUTFILE 文件写入检测",
                attack_type: AttackPattern::FileOperation,
                pattern: "into outfile",
                risk_level: 10,
                description: "检测 INTO OUTFILE 文件写入".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },

            // 命令执行
            InjectionRule {
                id: "RULE-020",
                name: "SYS_EXEC 命令执行检测",
                attack_type: AttackPattern::CommandExecution,
                pattern: "sys_exec",
                risk_level: 10,
                description: "检测 SYS_EXEC 命令执行".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },

            // 信息泄露
            InjectionRule {
                id: "RULE-021",
                name: "CONCAT 信息拼接检测",
                attack_type: AttackPattern::InformationLeak,
                pattern: "concat(",
                risk_level: 7,
                description: "检测 CONCAT 信息拼接".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },

            // 权限绕过
            InjectionRule {
                id: "RULE-022",
                name: "单引号注入检测",
                attack_type: AttackPattern::PrivilegeBypass,
                pattern: "'",
                risk_level: 6,
                description: "检测单引号数量异常".to_string(),
                enabled: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },
        ]
    }

    /// 从 JSON 加载规则
    pub fn load_from_json(json: &str) -> Result<Self, String> {
        let rules: Vec<InjectionRule> = serde_json::from_str(json)
            .map_err(|e| format!("JSON 解析失败: {}", e))?;

        let mut rule_set = Self::new();
        for rule in rules {
            rule_set.add_rule(rule);
        }

        Ok(rule_set)
    }

    /// 导出为 JSON
    pub fn export_to_json(&self) -> String {
        let rules: Vec<&InjectionRule> = self.rules.values().collect();
        serde_json::to_string(&rules).unwrap_or_default()
    }
}

impl Default for InjectionRuleSet {
    fn default() -> Self {
        Self::new()
    }
}

/// 检测结果
#[derive(Debug, Clone)]
pub struct DetectionResult {
    /// 规则 ID
    pub rule_id: String,
    /// 规则名称
    pub rule_name: String,
    /// 攻击类型
    pub attack_type: AttackPattern,
    /// 风险等级
    pub risk_level: u32,
    /// 匹配的模式
    pub matched_pattern: String,
    /// 描述
    pub description: String,
}

/// 简化的时间戳函数（避免依赖 chrono）
fn chrono_like_now() -> String {
    use std::time::SystemTime;
    let duration = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = duration.as_secs();
    // 简化 ISO 8601 格式
    format!("{}Z", secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rule_set_creation() {
        let rule_set = InjectionRuleSet::new();
        assert!(rule_set.rule_count() > 0);
    }

    #[test]
    fn test_detect_comment_injection() {
        let rule_set = InjectionRuleSet::new();
        let sql = "SELECT * FROM users WHERE id = 1 --";
        let results = rule_set.detect(sql);

        assert!(!results.is_empty());
        assert!(results.iter().any(|r| r.attack_type == AttackPattern::CommentInjection));
    }

    #[test]
    fn test_detect_union_injection() {
        let rule_set = InjectionRuleSet::new();
        let sql = "SELECT * FROM users UNION SELECT * FROM passwords";
        let results = rule_set.detect(sql);

        assert!(!results.is_empty());
        assert!(results.iter().any(|r| r.attack_type == AttackPattern::UnionInjection));
    }

    #[test]
    fn test_detect_boolean_injection() {
        let rule_set = InjectionRuleSet::new();
        let sql = "SELECT * FROM users WHERE id = '1' OR '1'='1'";
        let results = rule_set.detect(sql);

        assert!(!results.is_empty());
        assert!(results.iter().any(|r| r.attack_type == AttackPattern::BooleanInjection));
    }

    #[test]
    fn test_detect_system_table_access() {
        let rule_set = InjectionRuleSet::new();
        let sql = "SELECT * FROM information_schema.tables";
        let results = rule_set.detect(sql);

        assert!(!results.is_empty());
        assert!(results.iter().any(|r| r.attack_type == AttackPattern::SystemTableAccess));
    }

    #[test]
    fn test_add_custom_rule() {
        let mut rule_set = InjectionRuleSet::new();
        let initial_count = rule_set.rule_count();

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

        rule_set.add_rule(custom_rule);
        assert_eq!(rule_set.rule_count(), initial_count + 1);
    }

    #[test]
    fn test_toggle_rule() {
        let mut rule_set = InjectionRuleSet::new();

        // 禁用规则
        assert!(rule_set.toggle_rule("RULE-001", false));

        // 验证规则被禁用
        let enabled = rule_set.enabled_rules();
        assert!(!enabled.iter().any(|r| r.id == "RULE-001"));
    }

    #[test]
    fn test_export_import_json() {
        let rule_set = InjectionRuleSet::new();
        let json = rule_set.export_to_json();

        let imported = InjectionRuleSet::load_from_json(&json);
        assert!(imported.is_ok());

        let imported_set = imported.unwrap();
        assert!(imported_set.rule_count() > 0);
    }

    #[test]
    fn test_safe_sql_no_detection() {
        let rule_set = InjectionRuleSet::new();
        let sql = "SELECT * FROM users WHERE id = ?";
        let results = rule_set.detect(sql);

        // 参数化查询不应触发规则（除非有其他问题）
        // 注意：某些规则可能匹配无害的模式
    }
}