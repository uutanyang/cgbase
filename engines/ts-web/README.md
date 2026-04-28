# CGBase TypeScript 全栈交互引擎

> **定位**：取代传统 PHP/前端分离模式，实现端到端类型安全、极致首屏体验与流式 AI 交互。

## 项目结构

```
ts-web/
├── package.json                     # 根 package.json
├── pnpm-workspace.yaml              # pnpm workspace 配置
├── tsconfig.json                    # TypeScript 根配置
├── apps/                            # 应用
│   ├── web/                         # TS-02~03 Next.js 主应用 (SSR/ISR)
│   ├── admin/                       # 管理后台
│   └── bff/                         # TS-06 NestJS BFF 聚合层
├── packages/                        # 共享包
│   ├── schema/                      # TS-01 端到端类型安全契约 (Zod)
│   ├── ui/                          # TS-04 Streaming AI UI 组件库
│   ├── document/                    # TS-07 国标公文与现代文档引擎
│   ├── collab/                      # TS-08 CRDT 多人协同设计器
│   └── a11y/                        # TS-09 适老化与无障碍
└── tests/                           # 测试
    ├── unit/                        # 单元测试
    ├── e2e/                         # E2E 测试
    └── performance/                 # 性能测试
```

## 技术栈

| 组件 | 技术 | 版本 |
|:---|:---|:---|
| 前端框架 | Next.js | 14+ (App Router) |
| UI 库 | React | 18+ |
| BFF 框架 | NestJS | 10+ |
| 类型安全 | Zod + TypeScript | 5.3+ |
| AI SDK | Vercel AI SDK | 2+ |
| 协同编辑 | Yjs | 13+ |
| 文档生成 | PDFKit + Puppeteer | - |
| 包管理 | pnpm | 8+ |
| 测试 | Vitest + Playwright | - |

## 快速开始

### 环境要求

- Node.js 18.17+
- pnpm 8.10+

### 安装依赖

```bash
cd engines/ts-web
pnpm install
```

### 开发

```bash
# 启动所有应用 (开发模式)
pnpm dev

# 单独启动某个应用
pnpm --filter @cgbase/web dev
pnpm --filter @cgbase/admin dev
pnpm --filter @cgbase/bff dev
```

### 构建

```bash
# 构建所有
pnpm build

# 构建特定应用
pnpm build:web
pnpm build:admin
pnpm build:bff
```

### 测试

```bash
# 运行所有测试
pnpm test

# 运行单元测试
pnpm test:unit

# 运行 E2E 测试
pnpm test:e2e
```

## 模块说明

### TS-01: 端到端类型安全契约 (packages/schema)

- Zod Schema 定义
- 前后端类型推导
- 跨语言类型导出

### TS-02~03: SSR 与 ISR (apps/web)

- Next.js 流式服务端渲染
- ISR 极速静态门户
- 首屏性能优化

### TS-04: Streaming AI UI 组件库 (packages/ui)

- 流式打字机文本框
- 动态 ECharts 图表框
- 渐进式加载表格
- 语音输入波动图

### TS-05: Server Actions (apps/web)

- 表单保存 Server Actions
- 状态变更 Server Actions
- 安全校验与缓存失效

### TS-06: NestJS BFF 聚合层 (apps/bff)

- 并行调用 Java/Python/Go
- 响应聚合
- 服务发现

### TS-07: 国标公文引擎 (packages/document)

- GB/T 9704 红头文件排版
- PDF 生成
- HTML 邮件排版

### TS-08: CRDT 协同设计器 (packages/collab)

- Yjs 集成
- 表单/流程设计器协同
- 冲突自动合并

### TS-09: 适老化与无障碍 (packages/a11y)

- WCAG 2.1 AA 合规
- 大字版模式
- 语音朗读版
- 键盘导航

## 性能指标

| 指标 | 目标 |
|:---|:---|
| ISR 静态门户访问 | ≤ 50ms |
| AI 首字输出延迟 (TTFT) | ≤ 800ms |
| 简单表单提交保存 | ≤ 300ms |
| ISR QPS 承载 | ≥ 10 万 |

## 许可证

Proprietary
