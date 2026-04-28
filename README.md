# CGBase 能碳与自然资源一体化平台

> 五语言引擎协同的政务级低代码平台，AI Agent 编排复杂业务场景。

## 项目结构

```
CGBase/
├── engines/                    # 五语言引擎核心
│   ├── rust-core/              # Rust 核心底座引擎
│   ├── java-biz/               # Java 企业业务中枢
│   ├── go-cloud/               # Go 云原生神经引擎
│   ├── python-ai/              # Python AI与算法引擎
│   └── ts-web/                 # TypeScript 全栈交互引擎
├── agents/                     # AI 智能体协同网
├── docs/                       # 文档中心
├── infra/                      # 基础设施
├── proto/                      # 跨语言接口定义
├── libs/                       # 跨语言共享库
├── scripts/                    # 开发脚本
└── .github/                    # GitHub 工作流
```

## 技术栈

| 层级 | 语言 | 核心职责 |
|:---|:---|:---|
| **核心底座** | Rust | 安全、性能、物理计算 |
| **业务中枢** | Java | 业务逻辑、流程、规则 |
| **云原生神经** | Go | 并发、网关、物联网 |
| **AI与算法** | Python | 大模型、遥感、碳核算 |
| **全栈交互** | TypeScript | 前后端、SSR、流式AI |
| **智能体编排** | Python | Agent协同、意图路由 |

## 快速开始

```bash
# 克隆项目
git clone https://github.com/cgbase/cgbase.git
cd cgbase

# 查看帮助
make help

# 启动开发环境
make dev
```

## 引擎模块

### Rust 核心底座 (engines/rust-core)

```bash
cd engines/rust-core
cargo build --release
cargo test
cargo bench
```

### Java 业务中枢 (engines/java-biz)

```bash
cd engines/java-biz
mvn clean install
```

### Go 云原生 (engines/go-cloud)

```bash
cd engines/go-cloud
go build ./cmd/gateway
go test ./...
```

### Python AI (engines/python-ai)

```bash
cd engines/python-ai
pip install -e ".[dev]"
pytest tests/
```

### TypeScript 全栈 (engines/ts-web)

```bash
cd engines/ts-web
pnpm install
pnpm dev
```

### Agents 智能体 (agents)

```bash
cd agents
pip install -e ".[dev]"
pytest tests/
```

## 信创适配

| 组件 | 鲲鹏 | 飞腾 | 海光 | 龙芯 |
|:---|:---:|:---:|:---:|:---:|
| Rust Core | ✓ | ✓ | ✓ | ✓ |
| Java Biz | ✓ | ✓ | ✓ | ✓ |
| Go Cloud | ✓ | ✓ | ✓ | ✓ |
| Python AI | ✓ | ✓ | ✓ | ○ |
| TS Web | ✓ | ✓ | ✓ | ✓ |

## 文档

- [功能需求规格说明书](docs/1.0.md)
- [架构设计](docs/architecture/)
- [任务清单](docs/tasks/)

## 许可证

MIT License

Copyright (c) 2026 武汉草果科技有限公司

详见 [LICENSE](LICENSE) 文件。