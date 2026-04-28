# CGBase Rust Core Engine

> **定位**：平台的安全底座、性能极限突破者。所有跨语言调用的最终防线，所有涉密计算的执行沙箱。

## 模块概览

| 模块 | 功能 | 状态 |
|:---|:---|:---:|
| `crypto` | RS-05~07 国密全栈与密钥管理 | ✅ 已完成 |
| `storage` | RS-01 多态存储路由引擎 | 🚧 开发中 |
| `metadata` | RS-02 元数据即时编译器 | 🔴 待开发 |
| `ddl` | RS-03 无锁在线DDL引擎 | 🔴 待开发 |
| `sql_sandbox` | RS-04 SQL注入免疫沙箱 | 🔴 待开发 |
| `tde` | RS-06 字段级透明加密 | 🔴 待开发 |
| `key_rotation` | RS-07 密钥自动轮换引擎 | 🔴 待开发 |
| `wasm_sandbox` | RS-08 WASM权限与AI拦截沙箱 | 🔴 待开发 |
| `spatial` | RS-09 空间算子加速(SIMD) | 🔴 待开发 |
| `timeseries` | RS-10 时序向量化聚合算子 | 🔴 待开发 |
| `audit` | RS-11 SM3链式防篡改审计 | 🔴 待开发 |

## 国密模块 (crypto)

已完成纯 Rust 实现的国密算法：

### SM2 椭圆曲线公钥密码算法

```rust
use cgbase_core::crypto::Sm2;

// 密钥生成
let keypair = Sm2::generate_keypair()?;

// 签名验签
let signature = keypair.sign("message")?;
let valid = keypair.verify("message", &signature)?;

// 密钥交换
let shared_key = sm2_a.key_exchange(keypair_b.public_key())?;
```

### SM3 密码哈希算法

```rust
use cgbase_core::crypto::Sm3;

// 哈希计算
let hash = Sm3::hash("data");

// HMAC-SM3
let hmac = Sm3Hmac::hmac(key, data);
```

### SM4 分组密码算法

```rust
use cgbase_core::crypto::{Sm4, Sm4Mode, Sm4Key};

// CBC 模式加解密
let key = Sm4Key::generate();
let sm4_cbc = Sm4::new(key, Sm4Mode::Cbc)?;
let ciphertext = sm4_cbc.encrypt(plaintext)?;
let decrypted = sm4_cbc.decrypt(&ciphertext)?;

// GCM 认证加密
let sm4_gcm = Sm4::new(key, Sm4Mode::Gcm)?;
let ciphertext = sm4_gcm.encrypt(plaintext)?;
```

## 性能指标

| 算法 | 目标延迟 | 说明 |
|:---|:---:|:---|
| SM4 加解密 | ≤0.05ms | 单次操作 |
| SM3 哈希 | ≤0.1ms | 单次操作（≤64字节） |
| SM2 签名 | ≤1ms | 单次签名 |
| SM2 验签 | ≤1ms | 单次验签 |

## 构建命令

```bash
# 构建（包含国密模块）
make build

# 开发构建
make dev

# 运行测试
make test

# 性能基准测试
make bench

# 代码检查
make check

# 格式化
make fmt

# Lint
make lint
```

## 信创适配

支持以下架构的交叉编译：

- 鲲鹏 (aarch64-unknown-linux-gnu)
- 飞腾 (aarch64-unknown-linux-gnu)
- 海光 (x86_64-unknown-linux-gnu)
- 龙芯 (loongarch64-unknown-linux-gnu)

```bash
# 鲲鹏架构编译
make build-kunpeng
```

## 目录结构

```
rust-core/
├── Cargo.toml           # 项目配置
├── Makefile             # 构建脚本
├── src/
│   ├── main.rs          # 服务入口
│   ├── lib.rs           # 库入口
│   ├── error.rs         # 错误定义
│   ├── config.rs        # 配置管理
│   └── crypto/          # 国密模块
│       ├── mod.rs
│       ├── sm2.rs       # SM2 签名验签、密钥交换
│       ├── sm3.rs       # SM3 哈希、HMAC
│       ├── sm4.rs       # SM4-CBC/GCM 加解密
│       ├── certificate.rs # 国密证书
│       └── util.rs      # 辅助工具
├── benches/
│   └── crypto_bench.rs  # 性能基准测试
└── tests/               # 集成测试
```

## 安全特性

- **纯 Rust 实现**：不依赖 OpenSSL
- **内存安全**：使用 `zeroize` 清零敏感数据
- **密钥隔离**：私钥自动清零（ZeroizeOnDrop）
- **国密局认证**：符合 GM/T 标准

## 许可证

proprietary - CGBase 项目专用