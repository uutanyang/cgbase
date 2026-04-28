# CGBase 能碳与自然资源一体化平台

## 全平台目录架构

```
CGBase/
├── docs/                           # 文档中心
│   ├── 1.0.md                      # 功能需求规格说明书
│   ├── architecture/               # 架构设计文档
│   │   ├── overview.md             # 整体架构概览
│   │   ├── tech-stack.md           # 技术栈选型
│   │   └── deployment.md           # 部署架构
│   ├── api/                        # API 接口文档
│   └── guides/                     # 开发指南
│
├── engines/                        # 五语言引擎核心目录
│   │
│   ├── rust-core/                  # Rust 核心底座引擎（安全与物理法则层）
│   │   ├── Cargo.toml
│   │   ├── Cargo.lock
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── lib.rs
│   │   │   ├── storage/           # RS-01 多态存储路由引擎
│   │   │   ├── metadata/           # RS-02 元数据即时编译器
│   │   │   ├── ddl/                # RS-03 无锁在线DDL引擎
│   │   │   ├── sql-sandbox/        # RS-04 SQL注入免疫沙箱
│   │   │   ├── crypto/             # RS-05~07 国密全栈与密钥管理
│   │   │   ├── tde/                # RS-06 字段级透明加密
│   │   │   ├── key-rotation/       # RS-07 密钥自动轮换引擎
│   │   │   ├── wasm-sandbox/       # RS-08 WASM权限与AI拦截沙箱
│   │   │   ├── spatial/            # RS-09 空间算子加速(SIMD)
│   │   │   ├── timeseries/         # RS-10 时序向量化聚合算子
│   │   │   └── audit/              # RS-11 SM3链式防篡改审计
│   │   ├── benches/                # 性能基准测试
│   │   └── tests/                  # 单元/集成测试
│   │
│   ├── java-biz/                   # Java 企业业务中枢引擎（规则与流转层）
│   │   ├── pom.xml
│   │   ├── modules/
│   │   │   ├── cg-base/            # 基础模块
│   │   │   ├── cg-modeler/         # JV-01 可视化动态数据模型
│   │   │   ├── cg-workflow/        # JV-02~05 BPMN流程引擎
│   │   │   ├── cg-rules/           # JV-06~07 Drools规则引擎
│   │   │   ├── cg-automation/      # JV-08~09 自动化触发器与编排
│   │   │   ├── cg-permission/      # JV-10~11 RBAC+ABAC权限
│   │   │   └── cg-human-loop/      # JV-12 Human-in-the-loop机制
│   │   ├── libs/                   # 公共库
│   │   └── tests/                  # 测试模块
│   │
│   ├── go-cloud/                   # Go 云原生神经引擎（并发与接入层）
│   │   ├── go.mod
│   │   ├── go.sum
│   │   ├── cmd/
│   │   │   ├── gateway/            # GO-01 统一API网关
│   │   │   ├── mqtt-broker/        # GO-04 MQTT Broker集群
│   │   │   └── edge-agent/         # GO-08 边缘容器Agent
│   │   ├── internal/
│   │   │   ├── ratelimit/          # GO-02 动态限流与熔断
│   │   │   ├── router/             # GO-03 协议自适应路由
│   │   │   ├── iot/                # GO-05~07 物联网相关
│   │   │   ├── timeseries/         # GO-06 时序写入优化引擎
│   │   │   ├── cep/                # GO-09 CEP事件驱动调度
│   │   │   └── notification/        # GO-10 融合通信调度总线
│   │   ├── pkg/                    # 公共包
│   │   └── tests/
│   │
│   ├── python-ai/                  # Python AI与算法引擎（认知与多模态层）
│   │   ├── pyproject.toml
│   │   ├── requirements.txt
│   │   ├── src/
│   │   │   ├── algo-bus/            # PY-01 统一算法服务总线
│   │   │   ├── gpu-pool/           # PY-02 GPU资源池化与热加载
│   │   │   ├── formula/            # PY-03 可视化公式编排引擎
│   │   │   ├── carbon/             # PY-04~05 国标碳核算模型与因子库
│   │   │   ├── remote-sensing/     # PY-06~08 遥感影像处理与AI
│   │   │   ├── llm/                # PY-09~12 大模型与智能交互
│   │   │   └── rag/                # PY-10 Agentic RAG检索引擎
│   │   ├── models/                 # 预训练模型文件
│   │   └── tests/
│   │
│   └── ts-web/                     # TypeScript 全栈交互引擎（表现与桥梁层）
│       ├── package.json
│       ├── pnpm-workspace.yaml
│       ├── apps/
│       │   ├── web/                # Next.js 主应用
│       │   ├── admin/              # 管理后台
│       │   └── bff/                # NestJS BFF聚合层
│       ├── packages/
│       │   ├── schema/             # TS-01 端到端类型安全契约
│       │   ├── ui/                 # TS-04 Streaming AI UI组件库
│       │   ├── document/           # TS-07 国标公文与现代文档引擎
│       │   ├── collab/             # TS-08 CRDT多人协同设计器
│       │   └── a11y/               # TS-09 适老化与无障碍
│       └── tests/
│
├── agents/                         # AI 智能体协同网（大脑编排层）
│   ├── pyproject.toml
│   ├── src/
│   │   ├── orchestrator/           # AG-01 Multi-Agent图编排器
│   │   ├── agents/
│   │   │   ├── decision/           # AG-02 决策分析Agent
│   │   │   ├── spatial/            # AG-03 时空感知Agent
│   │   │   ├── builder/            # AG-04 应用构建Agent
│   │   │   └── aiops/              # AG-05 AIOps运维Agent
│   │   └── intent-router/          # AG-06 意图到API动态映射
│   └── tests/
│
├── infra/                          # 基础设施
│   ├── docker/                     # Docker 配置
│   │   ├── Dockerfile.rust
│   │   ├── Dockerfile.java
│   │   ├── Dockerfile.go
│   │   ├── Dockerfile.python
│   │   └── Dockerfile.ts
│   ├── k8s/                        # Kubernetes 编排
│   │   ├── helm/                   # Helm Charts
│   │   └── manifests/              # K8s 原生清单
│   ├── terraform/                  # IaC 基础设施即代码
│   └── scripts/                    # 部署脚本
│
├── proto/                          # 跨语言接口定义
│   ├── rust-java/                  # Rust-Java 通信协议
│   ├── rust-python/                # Rust-Python 通信协议
│   ├── go-java/                    # Go-Java 通信协议
│   └── openapi/                    # OpenAPI 规范
│
├── libs/                           # 跨语言共享库
│   ├── proto-gen/                  # Protobuf 代码生成
│   └── shared-types/               # 共享类型定义
│
├── scripts/                        # 开发脚本
│   ├── dev/                        # 开发环境脚本
│   ├── build/                      # 构建脚本
│   └── test/                       # 测试脚本
│
├── .github/                        # GitHub 工作流
│   └── workflows/
│       ├── ci.yml                  # 持续集成
│       ├── cd.yml                  # 持续部署
│       └── security.yml            # 安全扫描
│
├── Makefile                        # 顶层构建入口
├── docker-compose.yml              # 本地开发编排
├── docker-compose.prod.yml         # 生产环境编排
└── README.md                       # 项目说明
```

---

## 技术栈总览

| 层级 | 语言 | 核心职责 | 关键技术 |
|:---|:---|:---|:---|
| **核心底座** | Rust | 安全、性能、物理计算 | DashMap、SIMD、WASM、国密算法 |
| **业务中枢** | Java | 业务逻辑、流程、规则 | Spring Boot、Flowable/Camunda、Drools |
| **云原生神经** | Go | 并发、网关、物联网 | gRPC、MQTT、协程池 |
| **AI与算法** | Python | 大模型、遥感、碳核算 | FastAPI、PyTorch、Triton、LlamaIndex |
| **全栈交互** | TypeScript | 前后端、SSR、流式AI | Next.js、NestJS、Zod、Yjs |
| **智能体编排** | Python | Agent协同、意图路由 | LangGraph、CrewAI |

---

## 引擎间通信协议

```
┌─────────────────────────────────────────────────────────────────┐
│                        TypeScript (TS-06)                        │
│                      NestJS BFF 聚合层                            │
└───────────────────────┬─────────────────────────────────────────┘
                        │ HTTP/SSR
          ┌─────────────┼─────────────┐
          ▼             ▼             ▼
    ┌──────────┐  ┌──────────┐  ┌──────────┐
    │   Java   │  │   Go     │  │  Python  │
    │ gRPC     │  │ gRPC     │  │ gRPC     │
    └────┬─────┘  └────┬─────┘  └────┬─────┘
         │             │             │
         └─────────────┼─────────────┘
                       ▼
              ┌────────────────┐
              │     Rust       │
              │   FFI/CGSO     │
              │  (底座层调用)   │
              └────────────────┘
```

---

## 信创适配矩阵

| 组件 | 鲲鹏 | 飞腾 | 海光 | 龙芯 | 达梦DB | 人大金仓 |
|:---|:---:|:---:|:---:|:---:|:---:|:---:|
| Rust Core | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Java Biz | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |
| Go Cloud | ✓ | ✓ | ✓ | ✓ | - | - |
| Python AI | ✓ | ✓ | ✓ | ○ | - | - |
| TS Web | ✓ | ✓ | ✓ | ✓ | - | - |

> ✓ 完全支持 | ○ 部分支持 | - 不适用

---

## 性能指标基线

| 业务场景 | 端到端延迟 | 核心贡献层 |
|:---|:---|:---|
| ISR 静态政务门户访问 | ≤ 50ms | Next.js + CDN |
| AI 首字输出延迟 (TTFT) | ≤ 800ms | Python + Go + Next.js |
| 简单业务表单提交保存 | ≤ 300ms | TS Server Action + Java |
| 千万级图斑拉框空间查询 | ≤ 200ms | Go + Rust 空间算子 |
| 百万设备时序并发写入 | ≥ 20万点/秒 | Go 协程池 + TDengine |
| 遥感 AI 图斑推理端到端 | ≤ 3秒/张 | Python GPU + Next.js |
| Rust 国密字段加解密单次 | ≤ 0.05ms | Rust 底层 |