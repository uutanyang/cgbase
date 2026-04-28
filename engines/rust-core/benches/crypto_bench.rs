//! 国密算法性能基准测试

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use cgbase_core::crypto::{Sm2, Sm3, Sm4, Sm4Mode, Sm4Key};

fn sm3_benchmark(c: &mut Criterion) {
    let data = b"benchmark test data for SM3 hash calculation";
    
    c.bench_function("sm3_hash_32b", |b| {
        b.iter(|| Sm3::hash(black_box(data)))
    });
    
    let data_1k = vec![0u8; 1024];
    c.bench_function("sm3_hash_1k", |b| {
        b.iter(|| Sm3::hash(black_box(&data_1k)))
    });
    
    let data_64k = vec![0u8; 64 * 1024];
    c.bench_function("sm3_hash_64k", |b| {
        b.iter(|| Sm3::hash(black_box(&data_64k)))
    });
}

fn sm4_benchmark(c: &mut Criterion) {
    let key = Sm4Key::generate();
    let sm4_cbc = Sm4::new(key.clone(), Sm4Mode::Cbc).unwrap();
    let sm4_gcm = Sm4::new(key.clone(), Sm4Mode::Gcm).unwrap();
    
    let plaintext_16 = vec![0u8; 16];
    let plaintext_1k = vec![0u8; 1024];
    
    // CBC 加解密
    c.bench_function("sm4_cbc_encrypt_16b", |b| {
        b.iter(|| sm4_cbc.encrypt(black_box(&plaintext_16)))
    });
    
    c.bench_function("sm4_cbc_encrypt_1k", |b| {
        b.iter(|| sm4_cbc.encrypt(black_box(&plaintext_1k)))
    });
    
    // GCM 加解密
    c.bench_function("sm4_gcm_encrypt_16b", |b| {
        b.iter(|| sm4_gcm.encrypt(black_box(&plaintext_16)))
    });
    
    c.bench_function("sm4_gcm_encrypt_1k", |b| {
        b.iter(|| sm4_gcm.encrypt(black_box(&plaintext_1k)))
    });
}

fn sm2_benchmark(c: &mut Criterion) {
    c.bench_function("sm2_keygen", |b| {
        b.iter(|| Sm2::generate_keypair())
    });
    
    let keypair = Sm2::generate_keypair().unwrap();
    let sm2 = Sm2::with_keypair(keypair.clone());
    let message = b"benchmark message for SM2 signature";
    
    c.bench_function("sm2_sign", |b| {
        b.iter(|| sm2.sign(black_box(message)))
    });
    
    let signature = sm2.sign(message).unwrap();
    c.bench_function("sm2_verify", |b| {
        b.iter(|| sm2.verify(black_box(message), black_box(&signature)))
    });
}

criterion_group!(benches, sm3_benchmark, sm4_benchmark, sm2_benchmark);
criterion_main!(benches);