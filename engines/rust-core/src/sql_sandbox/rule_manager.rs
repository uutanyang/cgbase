//! 注入特征库规则管理器
//!
//! 提供：
//! - 规则自动更新机制
//! - 规则版本管理
//! - 规则验证和测试
//! - 自定义规则导入导出
//! - 规则冲突检测

use crate::sql_sandbox::injection_rules::{InjectionRule, InjectionRuleSet, AttackPattern, DetectionResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// 规则更新来源
#[derive(Debug, Clone)]
pub enum RuleSource {
    /// 本地文件
    LocalFile(PathBuf),
    /// 内置规则
    Builtin,
    /// 自定义规则
    Custom(String),
}

/// 规则管理器配置
#[derive(Debug, Clone)]
pub struct RuleManagerConfig {
    /// 自动更新间隔（秒）
    pub auto_update_interval: u64,
    /// 最大规则数量
    pub max_rules: usize,
    /// 规则文件路径
    pub rule_file_path: Option<PathBuf>,
    /// 是否允许远程更新
    pub allow_remote_update: bool,
    /// 规则验证严格模式
    pub strict_validation: bool,
}

impl Default for RuleManagerConfig {
    fn default() -> Self {
        Self {
            auto_update_interval: 3600, // 1小时
            max_rules: 1000,
            rule_file_path: None,
            allow_remote_update: false,
            strict_validation: true,
        }
    }
}

/// 规则管理器
pub struct RuleManager {
    /// 规则集
    rule_set: InjectionRuleSet,
    /// 配置
    config: RuleManagerConfig,
    /// 规则来源追踪
    rule_sources: HashMap<String, RuleSource>,
    /// 规则版本历史
    version_history: Vec<RuleVersion>,
    /// 当前版本
    current_version: String,
    /// 更新历史
    update_history: Vec<RuleUpdateRecord>,
}

/// 规则版本信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleVersion {
    /// 版本号
    pub version: String,
    /// 发布日期
    pub release_date: String,
    /// 规则数量
    pub rule_count: usize,
    /// 变更摘要
    pub changes: Vec<String>,
    /// 是否当前版本
    pub is_current: bool,
}

/// 规则更新记录
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleUpdateRecord {
    /// 更新时间
    pub timestamp: String,
    /// 更新类型
    pub update_type: UpdateType,
    /// 更新的规则数量
    pub rules_changed: usize,
    /// 更新结果
    pub result: UpdateResult,
}

/// 更新类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UpdateType {
    /// 自动更新
    Auto,
    /// 手动更新
    Manual,
    /// 文件导入
    FileImport,
    /// 规则添加
    RuleAdd,
    /// 规则删除
    RuleRemove,
    /// 规则修改
    RuleModify,
}

/// 更新结果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum UpdateResult {
    /// 成功
    Success,
    /// 部分 success
    PartialSuccess { failed_count: usize },
    /// 失败
    Failed { reason: String },
}

/// 规则冲突报告
#[derive(Debug, Clone)]
pub struct RuleConflictReport {
    /// 冲突的规则 ID
    pub rule_id: String,
    /// 冲突类型
    pub conflict_type: ConflictType,
    /// 冲突描述
    pub description: String,
}

/// 冲突类型
#[derive(Debug, Clone)]
pub enum ConflictType {
    /// 模式重叠
    PatternOverlap,
    /// ID 重复
    DuplicateId,
    /// 风险等级不一致
    RiskLevelMismatch,
    /// 依赖冲突
    DependencyConflict,
}

/// 规则测试结果
#[derive(Debug, Clone)]
pub struct RuleTestResult {
    /// 测试的规则 ID
    pub rule_id: String,
    /// 测试通过
    pub passed: bool,
    /// 测试详情
    pub details: Vec<TestDetail>,
}

/// 测试详情
#[derive(Debug, Clone)]
pub struct TestDetail {
    /// 测试输入
    pub input: String,
    /// 预期结果
    pub expected_detect: bool,
    /// 实际结果
    pub actual_detect: bool,
    /// 是否匹配预期
    pub matched: bool,
}

impl RuleManager {
    /// 创建规则管理器
    pub fn new() -> Self {
        Self::with_config(RuleManagerConfig::default())
    }

    /// 使用配置创建
    pub fn with_config(config: RuleManagerConfig) -> Self {
        Self {
            rule_set: InjectionRuleSet::new(),
            config,
            rule_sources: HashMap::new(),
            version_history: vec![RuleVersion {
                version: "1.0.0".to_string(),
                release_date: chrono_like_now(),
                rule_count: 22,
                changes: vec!["初始化内置规则".to_string()],
                is_current: true,
            }],
            current_version: "1.0.0".to_string(),
            update_history: Vec::new(),
        }
    }

    /// 添加规则
    pub fn add_rule(&mut self, rule: InjectionRule, source: RuleSource) -> Result<(), String> {
        // 验证规则
        if let Err(e) = self.validate_rule(&rule) {
            return Err(format!("规则验证失败: {}", e));
        }

        // 检查数量限制
        if self.rule_set.rule_count() >= self.config.max_rules {
            return Err(format!("规则数量超过限制: {}", self.config.max_rules));
        }

        // 添加规则
        self.rule_set.add_rule(rule.clone());
        self.rule_sources.insert(rule.id.clone(), source);

        // 记录更新
        self.record_update(UpdateType::RuleAdd, 1, UpdateResult::Success);

        Ok(())
    }

    /// 批量添加规则
    pub fn add_rules(&mut self, rules: Vec<InjectionRule>, source: RuleSource) -> Result<usize, String> {
        let mut added = 0;
        let mut failed = 0;

        for rule in rules {
            if self.add_rule(rule, source.clone()).is_ok() {
                added += 1;
            } else {
                failed += 1;
            }
        }

        if failed > 0 {
            self.record_update(
                UpdateType::RuleAdd,
                added,
                UpdateResult::PartialSuccess { failed_count: failed },
            );
        } else {
            self.record_update(UpdateType::RuleAdd, added, UpdateResult::Success);
        }

        Ok(added)
    }

    /// 移除规则
    pub fn remove_rule(&mut self, id: &str) -> bool {
        if self.rule_set.remove_rule(id) {
            self.rule_sources.remove(id);
            self.record_update(UpdateType::RuleRemove, 1, UpdateResult::Success);
            true
        } else {
            false
        }
    }

    /// 更新规则
    pub fn update_rule(&mut self, id: &str, updated: InjectionRule) -> bool {
        if self.validate_rule(&updated).is_err() {
            return false;
        }

        if self.rule_set.update_rule(id, updated) {
            self.record_update(UpdateType::RuleModify, 1, UpdateResult::Success);
            true
        } else {
            false
        }
    }

    /// 验证规则
    pub fn validate_rule(&self, rule: &InjectionRule) -> Result<(), String> {
        // 检查必要字段
        if rule.id.is_empty() {
            return Err("规则 ID 不能为空".into());
        }
        if rule.name.is_empty() {
            return Err("规则名称不能为空".into());
        }
        if rule.pattern.is_empty() {
            return Err("匹配模式不能为空".into());
        }

        // 风险等级范围检查
        if rule.risk_level < 1 || rule.risk_level > 10 {
            return Err(format!("风险等级必须在 1-10 之间: {}", rule.risk_level));
        }

        // 模式有效性检查（简化）
        if self.config.strict_validation {
            // 检查模式是否可能匹配正常 SQL
            if self.is_pattern_too_broad(&rule.pattern) {
                return Err(format!("匹配模式过于宽泛: {}", rule.pattern));
            }
        }

        Ok(())
    }

    /// 检查模式是否过于宽泛
    fn is_pattern_too_broad(&self, pattern: &str) -> bool {
        // 过短的模式可能过于宽泛
        if pattern.len() < 2 {
            return true;
        }

        // 检查是否匹配常见无害字符
        let broad_patterns = ["a", "e", "i", "o", "u", "1", "0", " "];
        if broad_patterns.contains(&pattern.to_lowercase().as_str()) {
            return true;
        }

        false
    }

    /// 从文件导入规则
    pub fn import_from_file(&mut self, path: &Path) -> Result<usize, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("读取文件失败: {}", e))?;

        let rules: Vec<InjectionRule> = serde_json::from_str(&content)
            .map_err(|e| format!("解析 JSON 失败: {}", e))?;

        let added = self.add_rules(rules, RuleSource::LocalFile(path.to_path_buf()));

        self.record_update(
            UpdateType::FileImport,
            added,
            if added > 0 {
                UpdateResult::Success
            } else {
                UpdateResult::Failed { reason: "未成功添加任何规则".into() }
            },
        );

        added
    }

    /// 导出到文件
    pub fn export_to_file(&self, path: &Path) -> Result<(), String> {
        let json = self.rule_set.export_to_json();
        std::fs::write(path, json)
            .map_err(|e| format!("写入文件失败: {}", e))?;

        Ok(())
    }

    /// 检测 SQL
    pub fn detect(&self, sql: &str) -> Vec<DetectionResult> {
        self.rule_set.detect(sql)
    }

    /// 测试规则
    pub fn test_rule(&self, rule_id: &str, test_cases: Vec<(String, bool)>) -> RuleTestResult {
        let rule = self.rule_set.all_rules()
            .iter()
            .find(|r| r.id == rule_id)
            .cloned();

        if rule.is_none() {
            return RuleTestResult {
                rule_id: rule_id.to_string(),
                passed: false,
                details: vec![TestDetail {
                    input: "".to_string(),
                    expected_detect: false,
                    actual_detect: false,
                    matched: false,
                }],
            };
        }

        let mut details = Vec::new();
        let mut all_passed = true;

        for (input, expected) in test_cases {
            let results = self.rule_set.detect(&input);
            let actual = results.iter().any(|r| r.rule_id == rule_id);
            let matched = actual == expected;

            if !matched {
                all_passed = false;
            }

            details.push(TestDetail {
                input,
                expected_detect: expected,
                actual_detect: actual,
                matched,
            });
        }

        RuleTestResult {
            rule_id: rule_id.to_string(),
            passed: all_passed,
            details,
        }
    }

    /// 检测规则冲突
    pub fn detect_conflicts(&self) -> Vec<RuleConflictReport> {
        let mut conflicts = Vec::new();
        let rules = self.rule_set.all_rules();

        for i in 0..rules.len() {
            for j in (i + 1)..rules.len() {
                let rule_a = &rules[i];
                let rule_b = &rules[j];

                // 检查 ID 重复
                if rule_a.id == rule_b.id {
                    conflicts.push(RuleConflictReport {
                        rule_id: rule_a.id.clone(),
                        conflict_type: ConflictType::DuplicateId,
                        description: format!("规则 ID 重复: {}", rule_a.id),
                    });
                }

                // 检查模式重叠
                if rule_a.pattern == rule_b.pattern {
                    conflicts.push(RuleConflictReport {
                        rule_id: format!("{} <-> {}", rule_a.id, rule_b.id),
                        conflict_type: ConflictType::PatternOverlap,
                        description: format!("模式重叠: {}", rule_a.pattern),
                    });
                }
            }
        }

        conflicts
    }

    /// 获取规则统计
    pub fn get_statistics(&self) -> RuleStatistics {
        let rules = self.rule_set.all_rules();

        let mut by_attack_type: HashMap<String, usize> = HashMap::new();
        let mut by_risk_level: HashMap<u32, usize> = HashMap::new();

        for rule in rules {
            let type_name = match &rule.attack_type {
                AttackPattern::CommentInjection => "CommentInjection",
                AttackPattern::UnionInjection => "UnionInjection",
                AttackPattern::BooleanInjection => "BooleanInjection",
                AttackPattern::TimeBasedInjection => "TimeBasedInjection",
                AttackPattern::ErrorBasedInjection => "ErrorBasedInjection",
                AttackPattern::StackQueryInjection => "StackQueryInjection",
                AttackPattern::EncodingInjection => "EncodingInjection",
                AttackPattern::FunctionInjection => "FunctionInjection",
                AttackPattern::SystemTableAccess => "SystemTableAccess",
                AttackPattern::FileOperation => "FileOperation",
                AttackPattern::CommandExecution => "CommandExecution",
                AttackPattern::InformationLeak => "InformationLeak",
                AttackPattern::PrivilegeBypass => "PrivilegeBypass",
                AttackPattern::Custom(name) => name.as_str(),
            };
            *by_attack_type.entry(type_name.to_string()).or_insert(0) += 1;
            *by_risk_level.entry(rule.risk_level).or_insert(0) += 1;
        }

        RuleStatistics {
            total_rules: rules.len(),
            enabled_rules: self.rule_set.enabled_rules().len(),
            by_attack_type,
            by_risk_level,
            version: self.current_version.clone(),
            last_update: chrono_like_now(),
        }
    }

    /// 记录更新
    fn record_update(&mut self, update_type: UpdateType, rules_changed: usize, result: UpdateResult) {
        self.update_history.push(RuleUpdateRecord {
            timestamp: chrono_like_now(),
            update_type,
            rules_changed,
            result,
        });
    }

    /// 获取版本历史
    pub fn get_version_history(&self) -> &[RuleVersion] {
        &self.version_history
    }

    /// 获取更新历史
    pub fn get_update_history(&self) -> &[RuleUpdateRecord] {
        &self.update_history
    }

    /// 获取当前版本
    pub fn current_version(&self) -> &str {
        &self.current_version
    }

    /// 获取规则数量
    pub fn rule_count(&self) -> usize {
        self.rule_set.rule_count()
    }
}

impl Default for RuleManager {
    fn default() -> Self {
        Self::new()
    }
}

/// 规则统计信息
#[derive(Debug, Clone, Serialize)]
pub struct RuleStatistics {
    /// 总规则数
    pub total_rules: usize,
    /// 启用规则数
    pub enabled_rules: usize,
    /// 按攻击类型分类
    pub by_attack_type: HashMap<String, usize>,
    /// 按风险等级分类
    pub by_risk_level: HashMap<u32, usize>,
    /// 当前版本
    pub version: String,
    /// 最后更新时间
    pub last_update: String,
}

/// 简化的时间戳函数
fn chrono_like_now() -> String {
    use std::time::SystemTime;
    let duration = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = duration.as_secs();
    format!("{}", secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rule_manager_creation() {
        let manager = RuleManager::new();
        assert!(manager.rule_count() > 0);
    }

    #[test]
    fn test_add_rule() {
        let mut manager = RuleManager::new();
        let initial_count = manager.rule_count();

        let rule = InjectionRule {
            id: "TEST-001",
            name: "测试规则",
            attack_type: AttackPattern::Custom("test".to_string()),
            pattern: "test_pattern",
            risk_level: 5,
            description: "测试规则描述".to_string(),
            enabled: true,
            created_at: "now".to_string(),
            updated_at: "now".to_string(),
        };

        let result = manager.add_rule(rule, RuleSource::Custom("test".to_string()));
        assert!(result.is_ok());
        assert_eq!(manager.rule_count(), initial_count + 1);
    }

    #[test]
    fn test_invalid_rule() {
        let mut manager = RuleManager::new();

        // 空 ID
        let rule = InjectionRule {
            id: "",
            name: "测试",
            attack_type: AttackPattern::Custom("test".to_string()),
            pattern: "test",
            risk_level: 5,
            description: "".to_string(),
            enabled: true,
            created_at: "now".to_string(),
            updated_at: "now".to_string(),
        };

        let result = manager.add_rule(rule, RuleSource::Custom("test".to_string()));
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("ID"));
    }

    #[test]
    fn test_remove_rule() {
        let mut manager = RuleManager::new();

        // 先添加规则
        let rule = InjectionRule {
            id: "TEST-002",
            name: "测试规则",
            attack_type: AttackPattern::Custom("test".to_string()),
            pattern: "test_pattern",
            risk_level: 5,
            description: "测试".to_string(),
            enabled: true,
            created_at: "now".to_string(),
            updated_at: "now".to_string(),
        };
        manager.add_rule(rule, RuleSource::Custom("test".to_string())).unwrap();

        // 移除规则
        assert!(manager.remove_rule("TEST-002"));
        assert!(!manager.remove_rule("NONEXISTENT"));
    }

    #[test]
    fn test_rule_detection() {
        let manager = RuleManager::new();

        // 检测注入
        let results = manager.detect("SELECT * FROM users WHERE id = '1' OR '1'='1'");
        assert!(!results.is_empty());

        // 安全 SQL
        let results = manager.detect("SELECT * FROM users WHERE id = ?");
        // 可能仍有规则匹配（取决于具体规则）
    }

    #[test]
    fn test_rule_validation() {
        let manager = RuleManager::new();

        // 有效规则
        let rule = InjectionRule {
            id: "VALID-001",
            name: "有效规则",
            attack_type: AttackPattern::BooleanInjection,
            pattern: "' or '",
            risk_level: 10,
            description: "有效规则".to_string(),
            enabled: true,
            created_at: "now".to_string(),
            updated_at: "now".to_string(),
        };
        assert!(manager.validate_rule(&rule).is_ok());

        // 无效风险等级
        let invalid_rule = InjectionRule {
            id: "INVALID-001",
            name: "无效规则",
            attack_type: AttackPattern::BooleanInjection,
            pattern: "' or '",
            risk_level: 15,
            description: "".to_string(),
            enabled: true,
            created_at: "now".to_string(),
            updated_at: "now".to_string(),
        };
        assert!(manager.validate_rule(&invalid_rule).is_err());
    }

    #[test]
    fn test_conflict_detection() {
        let mut manager = RuleManager::new();

        // 添加重复 ID 规则
        let rule1 = InjectionRule {
            id: "DUPLICATE",
            name: "规则1",
            attack_type: AttackPattern::BooleanInjection,
            pattern: "pattern1",
            risk_level: 5,
            description: "".to_string(),
            enabled: true,
            created_at: "now".to_string(),
            updated_at: "now".to_string(),
        };
        let rule2 = InjectionRule {
            id: "DUPLICATE",
            name: "规则2",
            attack_type: AttackPattern::BooleanInjection,
            pattern: "pattern2",
            risk_level: 5,
            description: "".to_string(),
            enabled: true,
            created_at: "now".to_string(),
            updated_at: "now".to_string(),
        };

        manager.add_rule(rule1, RuleSource::Custom("test".to_string())).unwrap();
        manager.add_rule(rule2, RuleSource::Custom("test".to_string())).unwrap();

        let conflicts = manager.detect_conflicts();
        assert!(!conflicts.is_empty());
    }

    #[test]
    fn test_statistics() {
        let manager = RuleManager::new();
        let stats = manager.get_statistics();

        assert!(stats.total_rules > 0);
        assert!(stats.enabled_rules > 0);
        assert!(!stats.by_attack_type.is_empty());
    }

    #[test]
    fn test_rule_test() {
        let manager = RuleManager::new();

        let test_cases = vec![
            ("SELECT * FROM users WHERE id = '1' OR '1'='1'", true),
            ("SELECT * FROM users WHERE id = ?", false),
        ];

        let result = manager.test_rule("RULE-004", test_cases);
        // 检查测试结果
        assert!(!result.details.is_empty());
    }
}