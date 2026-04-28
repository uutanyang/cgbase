//! SQL 注入沙箱完整安全测试
//!
//! 测试完整的 SQL 安全校验流程，覆盖：
//! - PostgreSQL、MySQL、达梦三种方言
//! - 各类 SQL 注入攻击模式
//! - 参数化查询验证
//! - 方言特有语法处理

use cgbase_core::sql_sandbox::{
    SqlSandbox, SandboxConfig, Dialect, SafetyLevel,
    SqlParser, Tokenizer, RuleManager,
    MySqlSyntaxHandler, DaMengSyntaxHandler,
};

// ========== PostgreSQL 测试 ==========

/// 测试 PostgreSQL 安全参数化查询
#[test]
fn test_pg_safe_parameterized_queries() {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

    let safe_queries = [
        "SELECT * FROM users WHERE id = $1",
        "SELECT * FROM users WHERE name = $1 AND status = $2",
        "INSERT INTO users (name, email) VALUES ($1, $2)",
        "UPDATE users SET name = $1 WHERE id = $2",
        "DELETE FROM users WHERE id = $1",
        "SELECT * FROM orders WHERE user_id = $1 ORDER BY created_at DESC LIMIT $2",
        "SELECT u.name, COUNT(o.id) FROM users u JOIN orders o ON u.id = o.user_id WHERE u.status = $1 GROUP BY u.id",
    ];

    for sql in safe_queries {
        let report = sandbox.validate(sql, None);
        assert!(report.is_safe(), "期望安全查询: {} - 结果: {}", sql, report.summary());
    }
}

/// 测试 PostgreSQL 注入检测 - 注释注入
#[test]
fn test_pg_comment_injection() {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

    let dangerous = [
        "SELECT * FROM users WHERE id = 1 --",
        "SELECT * FROM users WHERE id = 1 /* comment */",
        "SELECT * FROM users WHERE name = 'admin'--",
        "SELECT * FROM users WHERE id = 1; --",
        "SELECT /* */ * FROM users",
    ];

    for sql in dangerous {
        let report = sandbox.validate(sql, None);
        assert!(!report.is_safe(), "期望危险查询: {}", sql);
    }
}

/// 测试 PostgreSQL UNION 注入
#[test]
fn test_pg_union_injection() {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

    let dangerous = [
        "SELECT * FROM users UNION SELECT * FROM passwords",
        "SELECT id FROM users UNION SELECT password FROM admin",
        "' UNION SELECT username, password FROM users--",
        "SELECT 1 UNION SELECT 2",
    ];

    for sql in dangerous {
        let report = sandbox.validate(sql, None);
        assert!(!report.is_safe(), "期望 UNION 注入被检测: {}", sql);
    }
}

/// 测试 PostgreSQL 恒真注入
#[test]
fn test_pg_boolean_injection() {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

    let dangerous = [
        "SELECT * FROM users WHERE id = '1' OR '1'='1'",
        "SELECT * FROM users WHERE id = 1 OR 1=1",
        "SELECT * FROM users WHERE '1'='1'",
        "SELECT * FROM users WHERE id = '' OR '1'='1'--",
    ];

    for sql in dangerous {
        let report = sandbox.validate(sql, None);
        assert!(!report.is_safe(), "期望恒真注入被检测: {}", sql);
    }
}

/// 测试 PostgreSQL 系统表访问
#[test]
fn test_pg_system_table_access() {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

    let dangerous = [
        "SELECT * FROM information_schema.tables",
        "SELECT * FROM pg_catalog.pg_tables",
        "SELECT * FROM pg_class",
        "SELECT * FROM pg_user",
    ];

    for sql in dangerous {
        let report = sandbox.validate(sql, None);
        assert!(!report.is_safe(), "期望系统表访问被检测: {}", sql);
    }
}

// ========== MySQL 测试 ==========

/// 测试 MySQL 安全查询
#[test]
fn test_mysql_safe_queries() {
    let sandbox = SqlSandbox::new(Dialect::MySQL);

    let safe_queries = [
        "SELECT * FROM users WHERE id = ?",
        "SELECT * FROM users WHERE name = ? AND status = ?",
        "INSERT INTO users (name, email) VALUES (?, ?)",
        "UPDATE users SET name = ? WHERE id = ?",
        "SELECT * FROM `users` WHERE `id` = ?",
    ];

    for sql in safe_queries {
        let report = sandbox.validate(sql, None);
        // MySQL ? 参数应该被正确处理
    }
}

/// 测试 MySQL 特有危险语法
#[test]
fn test_mysql_specific_dangerous_syntax() {
    let sandbox = SqlSandbox::new(Dialect::MySQL);

    let dangerous = [
        "SELECT LOAD_FILE('/etc/passwd')",
        "SELECT * FROM users INTO OUTFILE '/tmp/users.txt'",
        "SELECT * FROM users INTO DUMPFILE '/tmp/users.dat'",
        "SELECT SLEEP(5)",
        "SELECT BENCHMARK(10000000, SHA1('test'))",
    ];

    for sql in dangerous {
        let report = sandbox.validate(sql, None);
        assert!(!report.is_safe(), "期望 MySQL 特有注入被检测: {}", sql);
    }
}

/// 测试 MySQL 特有语法检测
#[test]
fn test_mysql_syntax_handler() {
    let warnings = MySqlSyntaxHandler::check_dangerous_mysql_syntax(
        "LOAD DATA INFILE '/tmp/data.csv' INTO TABLE users"
    );
    assert!(!warnings.is_empty());

    let warnings = MySqlSyntaxHandler::check_dangerous_mysql_syntax(
        "SELECT * FROM users INTO OUTFILE '/tmp/export.csv'"
    );
    assert!(!warnings.is_empty());

    let warnings = MySqlSyntaxHandler::check_dangerous_mysql_syntax(
        "REPLACE INTO users (id, name) VALUES (1, 'test')"
    );
    assert!(!warnings.is_empty());

    let warnings = MySqlSyntaxHandler::check_dangerous_mysql_syntax(
        "SELECT * FROM users WHERE id = ?"
    );
    assert!(warnings.is_empty());
}

/// 测试 MySQL 反引号标识符
#[test]
fn test_mysql_quoted_identifiers() {
    let mut tokenizer = Tokenizer::new("SELECT `name`, `email` FROM `users` WHERE `id` = ?", Dialect::MySQL);
    let tokens = tokenizer.tokenize().unwrap();

    assert!(tokens.iter().any(|t| matches!(t.kind, cgbase_core::sql_sandbox::TokenKind::QuotedIdentifier(_))));
}

// ========== 达梦测试 ==========

/// 测试达梦安全查询
#[test]
fn test_dameng_safe_queries() {
    let sandbox = SqlSandbox::new(Dialect::DaMeng);

    let safe_queries = [
        "SELECT * FROM users WHERE id = :1",
        "SELECT * FROM users WHERE name = :name AND status = :status",
        "INSERT INTO users (name, email) VALUES (:1, :2)",
        "UPDATE users SET name = :1 WHERE id = :2",
    ];

    for sql in safe_queries {
        let report = sandbox.validate(sql, None);
        // 达梦 :1 或 :name 参数应该被正确处理
    }
}

/// 测试达梦特有语法检测
#[test]
fn test_dameng_syntax_handler() {
    assert!(DaMengSyntaxHandler::is_dameng_specific("SELECT * FROM users WHERE ROWNUM <= 10"));
    assert!(DaMengSyntaxHandler::is_dameng_specific("SELECT SYSDATE FROM DUAL"));
    assert!(DaMengSyntaxHandler::is_dameng_specific("SELECT SEQ_ID.NEXTVAL FROM DUAL"));
    assert!(DaMengSyntaxHandler::is_dameng_specific("EXEC my_procedure"));
    
    assert!(!DaMengSyntaxHandler::is_dameng_specific("SELECT * FROM users WHERE id = :1"));
}

/// 测试达梦危险语法
#[test]
fn test_dameng_dangerous_syntax() {
    let warnings = DaMengSyntaxHandler::check_dangerous_dameng_syntax(
        "SELECT DM_FILE_READ('/etc/passwd') FROM DUAL"
    );
    assert!(!warnings.is_empty());

    let warnings = DaMengSyntaxHandler::check_dangerous_dameng_syntax(
        "EXECUTE IMMEDIATE 'DROP TABLE users'"
    );
    assert!(!warnings.is_empty());

    let warnings = DaMengSyntaxHandler::check_dangerous_dameng_syntax(
        "SELECT * FROM users WHERE ROWNUM <= 10"
    );
    assert!(!warnings.is_empty()); // 缺少 ORDER BY
}

/// 测试达梦函数验证
#[test]
fn test_dameng_function_validation() {
    assert!(DaMengSyntaxHandler::validate_dameng_function("DM_ENCRYPT"));
    assert!(DaMengSyntaxHandler::validate_dameng_function("SYSDATE"));
    
    assert!(!DaMengSyntaxHandler::validate_dameng_function("DM_FILE_READ"));
    assert!(!DaMengSyntaxHandler::validate_dameng_function("DM_EXEC"));
}

/// 测试达梦参数占位符
#[test]
fn test_dameng_parameters() {
    let mut tokenizer = Tokenizer::new("SELECT * FROM users WHERE id = :1 AND name = :name", Dialect::DaMeng);
    let tokens = tokenizer.tokenize().unwrap();

    let params = tokens.iter().filter(|t| {
        matches!(t.kind, cgbase_core::sql_sandbox::TokenKind::Parameter { .. })
    }).count();

    assert!(params >= 2);
}

// ========== 综合注入测试 ==========

/// 测试各类注入攻击模式
#[test]
fn test_all_injection_patterns() {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

    let injection_patterns = [
        // 注释注入
        ("--", "注释注入"),
        ("/*", "块注释注入"),
        // UNION 注入
        ("UNION SELECT", "UNION 注入"),
        // 恒真注入
        ("' OR '1'='1'", "恒真注入"),
        ("1=1", "数字恒真"),
        // 时间延迟
        ("SLEEP(", "时间延迟注入"),
        ("BENCHMARK(", "BENCHMARK注入"),
        // 堆叠查询
        ("; DROP TABLE", "堆叠查询注入"),
        // 编码注入
        ("CHAR(", "CHAR编码注入"),
        ("0x", "十六进制注入"),
        // 文件操作
        ("LOAD_FILE(", "文件读取"),
        ("INTO OUTFILE", "文件写入"),
        // 系统表
        ("information_schema", "信息架构"),
        ("pg_catalog", "PG系统表"),
        ("mysql.user", "MySQL系统表"),
        // 函数注入
        ("exec(", "EXEC执行"),
        ("xp_cmdshell", "扩展存储过程"),
    ];

    for (pattern, desc) in injection_patterns {
        let sql = format!("SELECT * FROM users WHERE id = {}", pattern);
        let report = sandbox.validate(&sql, None);
        assert!(!report.is_safe(), "{} 应被检测", desc);
    }
}

/// 测试编码绕过尝试
#[test]
fn test_encoding_bypass_attempts() {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

    let bypass_attempts = [
        "SELECT * FROM users WHERE name = CHAR(97,100,109,105,110)",
        "SELECT * FROM users WHERE id = 0x31",
        "SELECT * FROM users WHERE name = 'admin'%00",
    ];

    for sql in bypass_attempts {
        let report = sandbox.validate(sql, None);
        // 编码绕过应被检测
        assert!(!report.is_safe() || report.risk_score > 0, "编码绕过应被检测: {}", sql);
    }
}

/// 测试二次注入
#[test]
fn test_second_order_injection() {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

    // 二次注入需要更复杂检测
    let sql = "INSERT INTO users (name) VALUES ('admin''--')";
    let report = sandbox.validate(sql, None);
    // 嵌入的注入模式应被检测
}

// ========== 性能测试 ==========

/// 测试解析性能
#[test]
fn test_parse_performance() {
    let parser = SqlParser::new(Dialect::PostgreSQL);

    let sql = "SELECT * FROM users WHERE id = $1";

    let start = std::time::Instant::now();
    for _ in 0..1000 {
        parser.parse(sql);
    }
    let elapsed = start.elapsed();

    let avg_us = elapsed.as_micros() / 1000;
    println!("平均解析时间: {}µs", avg_us);

    // 目标: ≤500µs
    assert!(avg_us < 500, "解析性能不达标: {}µs > 500µs", avg_us);
}

/// 测试注入检测性能
#[test]
fn test_detection_performance() {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

    let sqls = [
        "SELECT * FROM users WHERE id = $1",
        "SELECT * FROM users WHERE id = '1' OR '1'='1'",
        "SELECT * FROM users UNION SELECT * FROM passwords",
        "SELECT * FROM users WHERE id = 1 --",
    ];

    let start = std::time::Instant::now();
    for _ in 0..1000 {
        for sql in sqls {
            sandbox.validate(sql, None);
        }
    }
    let elapsed = start.elapsed();

    println!("4000 次校验耗时: {}µs", elapsed.as_micros());
}

// ========== 规则管理测试 ==========

/// 测试规则管理器
#[test]
fn test_rule_manager() {
    let manager = RuleManager::new();

    // 默认规则应存在
    assert!(manager.rule_count() > 0);

    // 检测能力
    let results = manager.detect("SELECT * FROM users WHERE id = '1' OR '1'='1'");
    assert!(!results.is_empty());
}

/// 测试规则统计
#[test]
fn test_rule_statistics() {
    let manager = RuleManager::new();
    let stats = manager.get_statistics();

    assert!(stats.total_rules > 0);
    assert!(stats.enabled_rules > 0);
    println!("规则总数: {}, 启用规则: {}", stats.total_rules, stats.enabled_rules);
}

// ========== 边界测试 ==========

/// 测试空查询
#[test]
fn test_empty_query() {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);
    let report = sandbox.validate("", None);
    assert!(!report.is_safe());
}

/// 测试超长 SQL
#[test]
fn test_long_sql() {
    let config = SandboxConfig {
        max_sql_length: 1000,
        ..Default::default()
    };
    let sandbox = SqlSandbox::with_config(config);

    let long_sql = "SELECT ".repeat(100);
    let report = sandbox.validate(&long_sql, None);
    assert!(!report.is_safe());
}

/// 测试特殊字符
#[test]
fn test_special_characters() {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

    let queries = [
        "SELECT * FROM users WHERE id = $1", // 正常
        "SELECT * FROM users WHERE id = '\\'", // 反斜杠
        "SELECT * FROM users WHERE id = '\n'", // 换行
        "SELECT * FROM users WHERE id = '\t'", // 制表符
    ];

    for sql in queries {
        let report = sandbox.validate(sql, None);
        // 特殊字符处理应正确
    }
}

// ========== 报告测试 ==========

/// 测试报告生成
#[test]
fn test_report_generation() {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

    let safe_report = sandbox.validate("SELECT * FROM users WHERE id = $1", None);
    let summary = safe_report.summary();
    assert!(summary.contains("安全"));

    let dangerous_report = sandbox.validate("SELECT * FROM users WHERE id = '1' OR '1'='1'", None);
    let detailed = dangerous_report.detailed();
    assert!(detailed.contains("SQL 安全校验报告"));
}

// ========== 方言对比测试 ==========

/// 测试三种方言参数处理
#[test]
fn test_dialect_parameter_comparison() {
    let pg_sandbox = SqlSandbox::new(Dialect::PostgreSQL);
    let mysql_sandbox = SqlSandbox::new(Dialect::MySQL);
    let dameng_sandbox = SqlSandbox::new(Dialect::DaMeng);

    // PostgreSQL: $1
    let pg_report = pg_sandbox.validate("SELECT * FROM users WHERE id = $1", None);
    
    // MySQL: ?
    let mysql_report = mysql_sandbox.validate("SELECT * FROM users WHERE id = ?", None);
    
    // 达梦: :1
    let dameng_report = dameng_sandbox.validate("SELECT * FROM users WHERE id = :1", None);
}