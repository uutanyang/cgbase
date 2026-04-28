//! SQL 解析器性能基准测试

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use cgbase_core::sql_sandbox::{SqlParser, SqlSandbox, Tokenizer, Dialect};

/// Tokenizer 性能测试
fn tokenizer_benchmark(c: &mut Criterion) {
    let simple_sql = "SELECT * FROM users WHERE id = $1";
    let medium_sql = "SELECT u.id, u.name, COUNT(o.id) FROM users u LEFT JOIN orders o ON u.id = o.user_id WHERE u.status = $1 GROUP BY u.id ORDER BY u.name LIMIT 10";
    let complex_sql = "SELECT 
        u.id, 
        u.name, 
        u.email,
        COUNT(o.id) as order_count,
        SUM(o.total) as total_amount,
        AVG(o.total) as avg_amount
    FROM users u 
    LEFT JOIN orders o ON u.id = o.user_id 
    WHERE u.status = $1 
        AND u.created_at > $2 
        AND o.total > $3
    GROUP BY u.id, u.name, u.email
    HAVING COUNT(o.id) > $4
    ORDER BY total_amount DESC
    LIMIT $5
    OFFSET $6";

    c.bench_function("tokenizer_simple", |b| {
        b.iter(|| {
            let mut tokenizer = Tokenizer::new(black_box(simple_sql), Dialect::PostgreSQL);
            tokenizer.tokenize()
        })
    });

    c.bench_function("tokenizer_medium", |b| {
        b.iter(|| {
            let mut tokenizer = Tokenizer::new(black_box(medium_sql), Dialect::PostgreSQL);
            tokenizer.tokenize()
        })
    });

    c.bench_function("tokenizer_complex", |b| {
        b.iter(|| {
            let mut tokenizer = Tokenizer::new(black_box(complex_sql), Dialect::PostgreSQL);
            tokenizer.tokenize()
        })
    });
}

/// Parser 性能测试
fn parser_benchmark(c: &mut Criterion) {
    let parser = SqlParser::new(Dialect::PostgreSQL);

    let simple_sql = "SELECT * FROM users WHERE id = $1";
    let medium_sql = "SELECT u.id, u.name FROM users u JOIN orders o ON u.id = o.user_id WHERE u.status = $1 AND o.total > $2";
    let complex_sql = "SELECT u.id, u.name, COUNT(o.id) FROM users u LEFT JOIN orders o ON u.id = o.user_id WHERE u.status = $1 GROUP BY u.id HAVING COUNT(o.id) > $2 ORDER BY u.name DESC LIMIT 10";

    c.bench_function("parser_simple", |b| {
        b.iter(|| parser.parse(black_box(simple_sql)))
    });

    c.bench_function("parser_medium", |b| {
        b.iter(|| parser.parse(black_box(medium_sql)))
    });

    c.bench_function("parser_complex", |b| {
        b.iter(|| parser.parse(black_box(complex_sql)))
    });
}

/// Sandbox 完整校验性能测试
fn sandbox_benchmark(c: &mut Criterion) {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

    let safe_sql = "SELECT * FROM users WHERE id = $1";
    let dangerous_sql = "SELECT * FROM users WHERE id = '1' OR '1'='1'";

    c.bench_function("sandbox_safe", |b| {
        b.iter(|| sandbox.validate(black_box(safe_sql), None))
    });

    c.bench_function("sandbox_dangerous", |b| {
        b.iter(|| sandbox.validate(black_box(dangerous_sql), None))
    });
}

/// 不同方言性能对比
fn dialect_comparison_benchmark(c: &mut Criterion) {
    let pg_sql = "SELECT * FROM users WHERE id = $1 AND name = $2";
    let mysql_sql = "SELECT * FROM users WHERE id = ? AND name = ?";
    let dameng_sql = "SELECT * FROM users WHERE id = :1 AND name = :2";

    let mut group = c.benchmark_group("dialect_comparison");

    group.bench_with_input(BenchmarkId::new("PostgreSQL", "$1"), &pg_sql, |b, sql| {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        b.iter(|| parser.parse(black_box(sql)))
    });

    group.bench_with_input(BenchmarkId::new("MySQL", "?"), &mysql_sql, |b, sql| {
        let parser = SqlParser::new(Dialect::MySQL);
        b.iter(|| parser.parse(black_box(sql)))
    });

    group.bench_with_input(BenchmarkId::new("DaMeng", ":1"), &dameng_sql, |b, sql| {
        let parser = SqlParser::new(Dialect::DaMeng);
        b.iter(|| parser.parse(black_box(sql)))
    });

    group.finish();
}

/// 注入检测性能测试
fn injection_detection_benchmark(c: &mut Criterion) {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);

    // 各种注入模式
    let injection_patterns = [
        "SELECT * FROM users WHERE id = '1' OR '1'='1'",
        "SELECT * FROM users UNION SELECT * FROM passwords",
        "SELECT * FROM users WHERE id = 1 --",
        "SELECT * FROM users WHERE id = 1; DROP TABLE users;",
        "SELECT * FROM information_schema.tables",
        "SELECT LOAD_FILE('/etc/passwd')",
    ];

    for (i, pattern) in injection_patterns.iter().enumerate() {
        c.bench_function(format!("injection_detect_{}", i + 1).as_str(), |b| {
            b.iter(|| sandbox.quick_check(black_box(pattern)))
        });
    }
}

/// 批量处理性能测试
fn batch_benchmark(c: &mut Criterion) {
    let sandbox = SqlSandbox::new(Dialect::PostgreSQL);
    let queries = [
        "SELECT * FROM users WHERE id = $1",
        "INSERT INTO users (name, email) VALUES ($1, $2)",
        "UPDATE users SET name = $1 WHERE id = $2",
        "DELETE FROM users WHERE id = $1",
        "SELECT COUNT(*) FROM orders WHERE user_id = $1",
    ];

    c.bench_function("batch_5_queries", |b| {
        b.iter(|| {
            for sql in &queries {
                sandbox.validate(black_box(sql), None);
            }
        })
    });

    c.bench_function("batch_50_queries", |b| {
        b.iter(|| {
            for _ in 0..10 {
                for sql in &queries {
                    sandbox.validate(black_box(sql), None);
                }
            }
        })
    });
}

criterion_group!(
    benches,
    tokenizer_benchmark,
    parser_benchmark,
    sandbox_benchmark,
    dialect_comparison_benchmark,
    injection_detection_benchmark,
    batch_benchmark,
);

criterion_main!(benches);