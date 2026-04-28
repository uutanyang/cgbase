# CGBase 跨语言共享库

本目录包含各语言引擎共享的库和工具。

## 目录结构

```
libs/
├── proto-gen/            # Protobuf 代码生成工具
│   ├── generate.sh       # 代码生成脚本
│   └── README.md         # 生成工具说明
│
├── shared-types/         # 跨语言共享类型定义
│   ├── Cargo.toml        # Rust 配置
│   ├── pyproject.toml    # Python 配置
│   ├── go/               # Go 类型定义
│   └── src/              # Rust/Python 源码
│
└── README.md             # 本文件
```

## 共享类型库

### 安装方式

**Python:**
```bash
cd libs/shared-types
pip install -e .
```

**Rust:**
```rust
// Cargo.toml
[dependencies]
cgbase-shared-types = { path = "../libs/shared-types" }
```

**Go:**
```go
import "cgbase/libs/shared-types/go"
```

### 使用示例

**Python:**
```python
from cgbase_types import BaseRequest, BaseResponse, PaginationRequest

req = BaseRequest()
resp = BaseResponse.success(req.request_id, 123.45)
```

**Rust:**
```rust
use cgbase_types::{BaseRequest, BaseResponse};

let req = BaseRequest::default();
let resp = BaseResponse::success(req.request_id, 123.45);
```

**Go:**
```go
import "cgbase/libs/shared-types/go/types"

req := types.NewBaseRequest()
resp := types.SuccessResponse(req.RequestID, 123.45)
```

## Protobuf 代码生成

### 依赖安装

```bash
# protoc (协议编译器)
# macOS
brew install protobuf

# Linux
apt install protobuf-compiler

# Rust 插件
cargo install protobuf-codegen

# Python 插件
pip install grpcio-tools

# Go 插件
go install google.golang.org/protobuf/cmd/protoc-gen-go@latest
go install google.golang.org/grpc/cmd/protoc-gen-go-grpc@latest
```

### 生成代码

```bash
# 生成所有语言
./libs/proto-gen/generate.sh all

# 查看生成的代码
ls libs/proto-gen/
```

### 输出目录

```
libs/proto-gen/
├── rust/              # Rust Protobuf 代码
├── python/            # Python Protobuf 代码
├── go/                # Go Protobuf 代码
├── java/              # Java Protobuf 代码
└── ts/                # TypeScript Protobuf 代码
```

## 类型对照表

| 类型 | Python | Rust | Go | TypeScript |
|:---|:---|:---|:---|:---|
| BaseRequest | BaseRequest | BaseRequest | BaseRequest | BaseRequest |
| BaseResponse | BaseResponse | BaseResponse | BaseResponse | BaseResponse |
| PaginationRequest | PaginationRequest | PaginationRequest | PaginationRequest | PaginationRequest |
| TimeRange | TimeRange | TimeRange | TimeRange | TimeRange |
| GeoBounds | GeoBounds | GeoBounds | GeoBounds | GeoBounds |
| ServiceLayer | ServiceLayer (Enum) | ServiceLayer | ServiceLayer | ServiceLayer |
| ErrorCode | ErrorCode (Enum) | ErrorCode | ErrorCode | ErrorCode |
| AuditLog | AuditLog | AuditLog | AuditLog | AuditLog |
| Metric | Metric | Metric | Metric | Metric |

## 版本兼容性

| 库 | Python | Rust | Go | Node.js |
|:---|:---|:---|:---|:---|
| shared-types | ≥3.11 | ≥1.75 | ≥1.21 | ≥20 |
| protobuf | grpcio-tools | protobuf | protoc-gen-go | ts-proto |