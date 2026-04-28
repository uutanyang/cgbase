//! 国密算法性能基准测试
//!
//! 性能目标:
//! - SM2 签名: ≤ 1ms
//! - SM3 哈希 (1KB): ≤ 0.01ms
//! - SM4 加解密: ≤ 0.05ms

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use cgbase_rust_core::crypto::{Sm2, Sm3, Sm4, Sm4Mode, Sm3Hmac};

fn sm3_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("sm3");

    // 不同数据大小的哈希测试
    for size in [32, 64, 128, 256, 512, 1024, 4096, 16384].iter() {
        group.throughput(Throughput::Bytes(*size as u64));
        let data = vec![0u8; *size];

        group.bench_with_input(BenchmarkId::new("hash", size), &data, |b, data| {
            b.iter(|| Sm3::hash(black_box(data)));
        });
    }

    group.finish();
}

fn sm4_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("sm4");

    let key = [0u8; 16];

    // CBC 模式测试
    {
        let mut cbc_group = group.benchmark_group("cbc");
        let sm4_cbc = Sm4::new(&key, Sm4Mode::Cbc).unwrap();

        for size in [16, 64, 256, 1024, 4096].iter() {
            cbc_group.throughput(Throughput::Bytes(*size as u64));
            let data = vec![0u8; *size];

            cbc_group.bench_with_input(BenchmarkId::new("encrypt", size), &data, |b, data| {
                b.iter(|| sm4_cbc.encrypt(black_box(data)).unwrap());
            });

            let ciphertext = sm4_cbc.encrypt(&data).unwrap();
            cbc_group.bench_with_input(BenchmarkId::new("decrypt", size), &ciphertext, |b, data| {
                b.iter(|| sm4_cbc.decrypt(black_box(data)).unwrap());
            });
        }

        cbc_group.finish();
    }

    // ECB 模式测试
    {
        let mut ecb_group = group.benchmark_group("ecb");
        let sm4_ecb = Sm4::new(&key, Sm4Mode::Ecb).unwrap();

        for size in [16, 64, 256, 1024].iter() {
            ecb_group.throughput(Throughput::Bytes(*size as u64));
            let data = vec![0u8; *size];

            ecb_group.bench_with_input(BenchmarkId::new("encrypt", size), &data, |b, data| {
                b.iter(|| sm4_ecb.encrypt(black_box(data)).unwrap());
            });
        }

        ecb_group.finish();
    }

    group.finish();
}

fn sm2_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("sm2");

    // 密钥生成
    group.bench_function("keypair_generation", |b| {
        b.iter(|| Sm2::generate_keypair().unwrap());
    });

    // 创建测试密钥对
    let keypair = Sm2::generate_keypair().unwrap();
    let message = b"test message for SM2 signature benchmark";
    let user_id = b"benchmark_user";

    // 签名
    group.bench_function("sign", |b| {
        b.iter(|| Sm2::sign(black_box(&keypair), black_box(message), black_box(user_id)).unwrap());
    });

    // 获取签名用于验签测试
    let signature = Sm2::sign(&keypair, message, user_id).unwrap();

    // 验签
    group.bench_function("verify", |b| {
        b.iter(|| Sm2::verify(
            black_box(keypair.public_key()),
            black_box(message),
            black_box(user_id),
            black_box(&signature)
        ).unwrap());
    });

    group.finish();
}

fn sm3_hmac_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("sm3_hmac");

    let key = b"hmac_test_key_16_bytes";
    let data_sizes = [32, 64, 128, 256, 512, 1024];

    for size in data_sizes.iter() {
        group.throughput(Throughput::Bytes(*size as u64));
        let data = vec![0u8; *size];

        group.bench_with_input(BenchmarkId::new("hmac", size), &data, |b, data| {
            b.iter(|| Sm3Hmac::hmac(black_box(key), black_box(data)));
        });
    }

    group.finish();
}

fn tde_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("tde");

    use cgbase_rust_core::tde::{TdeEngine, FieldEncryptionConfig};
    use cgbase_rust_core::tde::kms::MockKeyProvider;
    use std::sync::Arc;

    let key_provider = Arc::new(MockKeyProvider::new());
    let engine = TdeEngine::new(key_provider);

    let config = FieldEncryptionConfig::new("key-001".to_string(), 1, Sm4Mode::Cbc);
    engine.register_field("users", "password", config);

    let plaintext_sizes = [16, 32, 64, 128, 256];

    for size in plaintext_sizes.iter() {
        group.throughput(Throughput::Bytes(*size as u64));
        let plaintext = vec![0u8; *size];

        group.bench_with_input(BenchmarkId::new("encrypt", size), &plaintext, |b, data| {
            b.iter(|| engine.encrypt(black_box("users"), black_box("password"), black_box(data)).unwrap());
        });

        let result = engine.encrypt("users", "password", &plaintext).unwrap();
        group.bench_with_input(BenchmarkId::new("decrypt", size), &result.ciphertext, |b, data| {
            b.iter(|| engine.decrypt(black_box("users"), black_box("password"), black_box(data), black_box(1)).unwrap());
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    sm3_benchmark,
    sm4_benchmark,
    sm2_benchmark,
    sm3_hmac_benchmark,
    tde_benchmark,
);

criterion_main!(benches);