# CGBase 跨语言接口定义中心

本目录定义各语言引擎间的通信协议，确保跨语言通信的类型安全和一致性。

## 目录结构

```
proto/
├── rust-java/            # Rust-Java gRPC 协议 (核心层 → 业务层)
│   └── core.proto        # RS-01~11 核心服务接口
│
├── rust-python/          # Rust-Python gRPC 协议 (核心层 → AI层)
│   └── bridge.proto      # AI 模型推理、遥感、碳核算、国密接口
│
├── rust-ts/              # Rust-TypeScript 协议 (核心层 → 前端层)
│   └── web.proto         # Web 安全、加密、审计接口
│
├── go-java/              # Go-Java gRPC 协议 (接入层 → 业务层)
│   └── gateway.proto     # API 网关、MQTT、时序、CEP 接口
│
├── go-python/            # Go-Python 协议 (接入层 → AI层)
│   └── bridge.proto      # AI 任务调度、GPU 资源接口
│
├── openapi/              # OpenAPI 3.0 规范
│   └── openapi.yaml      # RESTful API 文档
│
└── README.md             # 本文件
```

## 协议层级关系

```
┌─────────────────────────────────────────────────────────────────┐
│                        TypeScript (TS-06)                        │
│                      NestJS BFF 聚合层                            │
└───────────────────────┬─────────────────────────────────────────┘
                        │ HTTP/SSR + rust-ts/web.proto
          ┌─────────────┼─────────────┐
          ▼             ▼             ▼
    ┌──────────┐  ┌──────────┐  ┌──────────┐
    │   Java   │  │   Go     │  │  Python  │
    │ gRPC     │  │ gRPC     │  │ gRPC     │
    │go-java/  │  │go-python/│  │rust-python│
    └──────────┘  └──────────┘  └──────────┘
         │             │             │
         └─────────────┼─────────────┘
                       ▼
              ┌────────────────┐
              │     Rust       │
              │ rust-java/core │
              │  (底座层调用)   │
              └────────────────┘
```

## 服务接口概览

### Rust-Java (rust-java/core.proto)

| 服务 | 接口 | 说明 |
|:---|:---|:---|
| **存储服务** | RouteStorage | RS-01 多态存储路由 |
| **元数据服务** | CompileMetadata | RS-02 元数据即时编译 |
| **DDL 服务** | ExecuteDDL | RS-03 无锁在线 DDL |
| **SQL 沙箱** | ExecuteSQLSafe | RS-04 SQL 注入免疫 |
| **国密服务** | SM2Encrypt/Decrypt, SM3Hash, SM4Encrypt | RS-05~07 |
| **密钥轮换** | RotateKey | RS-07 密钥自动轮换 |
| **WASM 沙箱** | ExecuteWASM | RS-08 AI 函数安全执行 |
| **空间算子** | QuerySpatial, ComputeSpatial | RS-09 SIMD 空间加速 |
| **时序算子** | AggregateTimeseries | RS-10 向量化聚合 |
| **审计服务** | RecordAudit, VerifyAudit | RS-11 SM3 链式审计 |

### Rust-Python (rust-python/bridge.proto)

| 服务 | 接口 | 说明 |
|:---|:---|:---|
| **AI 推理** | InferModel | 模型推理执行 |
| **遥感处理** | ProcessImage, DetectChanges | PY-06~07 |
| **空间计算** | AnalyzeSpatial | Rust SIMD 空间加速 |
| **碳核算** | CalculateCarbon, MatchFactor | PY-04~05 |
| **国密加密** | EncryptData, DecryptData | Rust 底层加解密 |
| **安全执行** | ExecuteFormulaSafe, ExecuteWASMAIFunction | 公式/WASM 安全执行 |

### Go-Java (go-java/gateway.proto)

| 服务 | 接口 | 说明 |
|:---|:---|:---|
| **API 网关** | Route | GO-01 统一网关 |
| **限流熔断** | CheckRateLimit, CheckCircuitBreaker | GO-02 动态限流 |
| **MQTT 服务** | PublishMQTT, SubscribeMQTT | GO-04 MQTT Broker |
| **设备接入** | ReportDeviceData | GO-05 物联网设备 |
| **时序写入** | WriteTimeseries, QueryTimeseries | GO-06 时序优化 |
| **CEP 事件** | TriggerEvent, MatchRules | GO-09 CEP 事件处理 |
| **通知服务** | SendNotification | GO-10 融合通信 |
| **边缘计算** | ExecuteEdgeTask, HeartbeatEdge | GO-08 边缘 Agent |

### Go-Python (go-python/bridge.proto)

| 服务 | 接口 | 说明 |
|:---|:---|:---|
| **AI 任务** | SubmitAITask, GetAITaskStatus | AI 任务调度 |
| **GPU 资源** | AllocateGPU, ReleaseGPU | GPU 资源调度 |
| **数据流** | StreamData | 大数据流传输 |
| **缓存协同** | WarmupCache, QueryCache | 缓存预热查询 |

## 代码生成

### 使用脚本生成

```bash
# 生成所有语言代码
./libs/proto-gen/generate.sh all

# 生成特定语言
./libs/proto-gen/generate.sh rust
./libs/proto-gen/generate.sh python
./libs/proto-gen/generate.sh go
./libs/proto-gen/generate.sh java
./libs/proto-gen/generate.sh ts

# 清理生成的代码
./libs/proto-gen/generate.sh clean
```

### 手动生成

```bash
# Python
python3 -m grpc_tools.protoc -I./proto --python_out=./libs/proto-gen/python --grpc_python_out=./libs/proto-gen/python ./proto/rust-python/*.proto

# Go
protoc --go_out=./libs/proto-gen/go --go-grpc_out=./libs/proto-gen/go -I./proto ./proto/go-java/*.proto

# Rust (需要 protobuf-codegen)
protoc --rust_out=./libs/proto-gen/rust -I./proto ./proto/rust-java/*.proto

# Java
protoc --java_out=./libs/proto-gen/java -I./proto ./proto/rust-java/*.proto
```

## OpenAPI 规范

`openapi/openapi.yaml` 定义了 Python AI 引擎的 RESTful API：

- 访问 Swagger UI: http://localhost:8001/docs
- 访问 ReDoc: http://localhost:8001/redoc

## 类型安全保证

各语言共享类型定义在 `libs/shared-types/`：

| 语言 | 目录 |
|:---|:---|
| Python | `libs/shared-types/src/cgbase_types/` |
| Rust | `libs/shared-types/src/lib.rs` |
| Go | `libs/shared-types/go/types.go` |
| TypeScript | 使用 OpenAPI 生成 |

共享类型包括：

- `BaseRequest` / `BaseResponse` - 基础请求响应
- `PaginationRequest` / `PaginationResponse` - 分页
- `TimeRange` - 时间范围
- `GeoBounds` / `GeoPoint` - 空间范围
- `ServiceCall` / `ServiceResult` - 服务间调用
- `AuditLog` - 审计日志
- `Metric` - 指标
- `Permission` / `Role` / `UserContext` - 权限上下文