//! TDE 字段级透明加密性能基准测试
//!
//! 性能目标: 加解密延迟 ≤ 0.05ms/次

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use cgbase_rust_core::crypto::Sm4Mode;
use cgbase_rust_core::tde::{TdeEngine, FieldEncryptionConfig};
use cgbase_rust_core::tde::kms::MockKeyProvider;
use std::sync::Arc;

fn tde_single_operation(c: &mut Criterion) {
    let mut group = c.benchmark_group("tde_single");

    let key_provider = Arc::new(MockKeyProvider::new());
    let engine = TdeEngine::new(key_provider);

    let config = FieldEncryptionConfig::new("key-001".to_string(), 1, Sm4Mode::Cbc);
    engine.register_field("users", "password", config);

    // 单次加密测试 (目标: ≤ 0.05ms = 50μs)
    let plaintext = b"secret password data";
    group.bench_function("encrypt_single", |b| {
        b.iter(|| engine.encrypt(black_box("users"), black_box("password"), black_box(plaintext)).unwrap());
    });

    // 单次解密测试
    let result = engine.encrypt("users", "password", plaintext).unwrap();
    group.bench_function("decrypt_single", |b| {
        b.iter(|| engine.decrypt(black_box("users"), black_box("password"), black_box(&result.ciphertext), black_box(1)).unwrap());
    });

    group.finish();
}

fn tde_batch_operation(c: &mut Criterion) {
    let mut group = c.benchmark_group("tde_batch");

    let key_provider = Arc::new(MockKeyProvider::new());
    let engine = TdeEngine::new(key_provider);

    let config = FieldEncryptionConfig::new("key-001".to_string(), 1, Sm4Mode::Cbc);
    engine.register_field("users", "password", config);

    for batch_size in [10, 50, 100, 500].iter() {
        group.throughput(Throughput::Elements(*batch_size as u64));

        let plaintexts: Vec<Vec<u8>> = (0..*batch_size).map(|i| vec![i as u8; 32]).collect();

        group.bench_with_input(BenchmarkId::new("encrypt_batch", batch_size), &plaintexts, |b, data| {
            b.iter(|| engine.encrypt_batch(black_box("users"), black_box("password"), black_box(data)).unwrap());
        });

        let ciphertexts: Vec<(Vec<u8>, u64)> = engine.encrypt_batch("users", "password", &plaintexts).unwrap()
            .into_iter()
            .map(|r| (r.ciphertext, r.key_version))
            .collect();

        group.bench_with_input(BenchmarkId::new("decrypt_batch", batch_size), &ciphertexts, |b, data| {
            b.iter(|| engine.decrypt_batch(black_box("users"), black_box("password"), black_box(data)).unwrap());
        });
    }

    group.finish();
}

fn key_rotation_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("key_rotation");

    use cgbase_rust_core::key_rotation::{KeyRotationEngine, RotationConfig};

    let config = RotationConfig::default();
    let engine = KeyRotationEngine::new(config);

    let master_key = [0u8; 32];

    // 注册密钥
    engine.register_key("key-001".to_string(), &master_key).unwrap();

    // 密钥派生测试
    group.bench_function("derive_key", |b| {
        b.iter(|| {
            use cgbase_rust_core::key_rotation::derivation::KeyDerivation;
            let derivation = KeyDerivation::new();
            derivation.derive_key(black_box(&"key-001".to_string()), black_box(1), black_box(&master_key)).unwrap()
        });
    });

    // 密钥轮换测试
    group.bench_function("rotate_key", |b| {
        b.iter(|| engine.rotate_key(black_box(&"key-001".to_string()), black_box(&master_key)));
    });

    // 获取密钥测试
    group.bench_function("get_key", |b| {
        b.iter(|| engine.get_key(black_box(&"key-001".to_string()), black_box(1)).unwrap());
    });

    group.finish();
}

criterion_group!(
    tde_benches,
    tde_single_operation,
    tde_batch_operation,
    key_rotation_benchmark,
);

criterion_main!(tde_benches);