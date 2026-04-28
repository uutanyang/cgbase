# CGBase 任务清单索引

本目录包含各引擎的功能需求规格任务清单，基于 `docs/1.0.md` 整理。

---

## 核心文档

| 文档 | 用途 | 说明 |
|:---|:---|:---|
| [global-task-list.md](./global-task-list.md) | **全局任务清单** | 项目管理总入口，汇总所有任务、里程碑、依赖关系 |
| [p0-tasks.md](./p0-tasks.md) | **P0 任务清单** | 必须完成的关键任务，阻塞其他任务，约 20 周工期 |
| [config-checklist.md](./config-checklist.md) | **全平台配置清单** | 部署配置指南，311 个配置项 |

---

## 详细文档列表

| 文档 | 引擎 | 模块数 | 任务项数 |
|:---|:---|:---:|:---:|
| [rust-engine-tasks.md](./rust-engine-tasks.md) | Rust 核心底座引擎 | 11 | 86 |
| [java-engine-tasks.md](./java-engine-tasks.md) | Java 企业业务中枢引擎 | 12 | 96 |
| [go-engine-tasks.md](./go-engine-tasks.md) | Go 云原生神经引擎 | 10 | 81 |
| [python-engine-tasks.md](./python-engine-tasks.md) | Python AI 与算法引擎 | 12 | 96 |
| [typescript-engine-tasks.md](./typescript-engine-tasks.md) | TypeScript 全栈交互引擎 | 9 | 66 |
| [agents-tasks.md](./agents-tasks.md) | AI 智能体协同网 | 6 + 安全/工具 | 62 |
| [config-checklist.md](./config-checklist.md) | **全平台配置清单** | 10 分类 | **311 配置项** |

**总计**：50 个功能模块，487 个开发任务，311 个配置项，497 个总任务项

---

## 快速导航

- **项目管理入口** → [global-task-list.md](./global-task-list.md)
- **部署配置指南** → [config-checklist.md](./config-checklist.md)
- **各引擎详细任务** → 下方文档列表

---

## 各引擎概览

### Rust 核心底座引擎
- **定位**：安全底座、性能极限突破者
- **模块**：多态存储、元数据编译、无锁DDL、SQL注入沙箱、国密全栈、字段加密、密钥轮换、WASM沙箱、空间算子、时序聚合、链式审计
- **关键指标**：国密加解密 ≤0.05ms，元数据编译 ≤2ms，100万时序聚合 ≤200ms

### Java 企业业务中枢引擎
- **定位**：业务逻辑铁三角，数据一致性兜底者
- **模块**：动态数据模型、BPMN流程、政务审批节点、审批人路由、流程仿真、Drools规则、国标碳排规则、自动化触发器、自动化编排、RBAC+ABAC权限、行列级权限、Human-in-the-loop
- **关键指标**：表单提交 ≤300ms，流程启动 ≤500ms

### Go 云原生神经引擎
- **定位**：百万并发吞噬者、云原生主人、边缘控制中枢
- **模块**：API网关、限流熔断、协议路由、MQTT集群、物联协议网关、时序写入优化、设备物模型、边缘容器Agent、CEP事件调度、融合通信总线
- **关键指标**：MQTT连接 ≥100万，时序写入 ≥20万点/秒

### Python AI 与算法引擎
- **定位**：平台大脑，意图理解、图文识别、科学计算
- **模块**：算法服务总线、GPU池化热加载、公式编排引擎、碳核算模型库、排放因子库、遥感预处理、遥感变化检测AI、地灾/生态反演、多模态大模型接入、Agentic RAG、NL2SQL、政务材料预审
- **关键指标**：AI TTFT ≤800ms，遥感推理 ≤3秒/张

### TypeScript 全栈交互引擎
- **定位**：端到端类型安全、极致首屏、流式AI交互
- **模块**：类型安全契约、SSR流式渲染、ISR静态门户、Streaming AI UI、Server Actions、BFF聚合层、国标公文引擎、CRDT协同设计器、适老化无障碍
- **关键指标**：ISR访问 ≤50ms，ISR QPS ≥10万

### AI 智能体协同网
- **定位**：大脑编排层，五语言能力封装为Tools
- **模块**：Multi-Agent编排器、决策分析Agent、时空感知Agent、应用构建Agent、AIOps运维Agent、意图到API映射
- **关键指标**：意图理解 ≤500ms，多Agent协商 ≤2s

---

## 非功能性全局底线

### 性能底线
| 业务场景 | 端到端延迟 | 核心贡献层 |
|:---|:---|:---|
| ISR 静态政务门户访问 | ≤ 50ms | Next.js + CDN |
| AI 首字输出延迟 (TTFT) | ≤ 800ms | Python + Go + Next.js |
| 简单业务表单提交保存 | ≤ 300ms | TS Server Action + Java |
| 千万级图斑拉框空间查询 | ≤ 200ms | Go + Rust 空间算子 |
| 百万设备时序并发写入 | ≥ 20万点/秒 | Go 协程池 + TDengine |
| 遥感 AI 图斑推理端到端 | ≤ 3秒/张 | Python GPU + Next.js |
| Rust 国密字段加解密单次 | ≤ 0.05ms | Rust 底层 |

### 安全合规底线
| 安全域 | 强制达标标准 |
|:---|:---|
| 密评（商用密码） | 纯 Rust SM2/3/4，不依赖 OpenSSL |
| 等保三级 | SQL注入免疫 + WASM沙箱 + SM3链式审计 |
| AI 防越狱与防泄密 | 输入清洗 + 工具白名单 + 输出权限过滤 |
| 信创全栈适配 | 鲲鹏/飞腾/海光/龙芯交叉编译 |

---

## 相关文档

- [架构设计概览](../architecture/README.md)
- [功能需求规格说明书](../1.0.md)
- [架构图](../1.0.mmd)