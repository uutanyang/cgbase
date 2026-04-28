# CGBase Java 企业业务中枢引擎

> **定位**：政务和企业最复杂的业务逻辑铁三角，数据一致性、流程合规性的唯一兜底者。

## 项目结构

```
java-biz/
├── pom.xml                              # 父 POM
├── libs/                                # 公共库
│   ├── cg-common/                       # 通用工具库
│   ├── cg-proto/                        # Protobuf 生成代码
│   ├── cg-security/                     # 安全组件库 (对接 Rust 国密)
│   └── cg-cache/                        # 缓存组件库
├── modules/                             # 业务模块
│   ├── cg-base/                         # JV-00 基础模块
│   ├── cg-modeler/                      # JV-01 可视化动态数据模型
│   ├── cg-workflow/                     # JV-02~05 BPMN 流程引擎
│   ├── cg-rules/                        # JV-06~07 Drools 规则引擎
│   ├── cg-automation/                   # JV-08~09 自动化触发器与编排
│   ├── cg-permission/                   # JV-10~11 RBAC+ABAC 权限
│   └── cg-human-loop/                   # JV-12 Human-in-the-loop 机制
└── tests/                               # 测试模块
    ├── cg-test-common/                  # 测试公共组件
    ├── cg-integration-tests/            # 集成测试
    └── cg-performance-tests/            # 性能测试
```

## 技术栈

| 组件 | 技术 | 版本 |
|:---|:---|:---|
| 框架 | Spring Boot | 3.2.x |
| JDK | OpenJDK | 17+ |
| 流程引擎 | Flowable | 7.0.x |
| 规则引擎 | Drools | 9.0.x |
| ORM | MyBatis Plus | 3.5.x |
| 数据库 | PostgreSQL / 达梦 / 人大金仓 | - |
| 缓存 | Redis | - |
| 通信 | gRPC | 1.60.x |

## 快速开始

### 环境要求

- JDK 17+
- Maven 3.8+
- PostgreSQL 14+ (或达梦/人大金仓)
- Redis 6+

### 构建项目

```bash
# 克隆项目
git clone https://github.com/cgbase/cgbase.git
cd cgbase/engines/java-biz

# 编译 (开发环境)
mvn clean install -P dev

# 编译 (信创环境)
mvn clean install -P xinchuang
```

### 启动服务

```bash
# 启动 cg-base 模块
cd modules/cg-base
mvn spring-boot:run
```

### 运行测试

```bash
# 运行所有测试
mvn test

# 运行集成测试
cd tests/cg-integration-tests
mvn test

# 运行性能测试
cd tests/cg-performance-tests
mvn test
```

## 模块说明

### JV-00: 基础模块 (cg-base)

- Spring Boot 应用主模块
- gRPC 通信基础设施
- 配置中心集成
- 跨引擎通信 (Rust/Go/Python)

### JV-01: 可视化动态数据模型 (cg-modeler)

- 零代码创建业务对象（表）
- 定义字段及 1:1/1:N/N:N 关联
- 支持空间字段、时序绑定字段、公式字段

### JV-02~05: BPMN 流程引擎 (cg-workflow)

- 国标 BPMN 2.0 流程内核
- 政务审批特色节点（会签、或签、加签等）
- 动态审批人路由策略
- 流程仿真与热升级

### JV-06~07: Drools 规则引擎 (cg-rules)

- Drools 业务规则引擎
- 国标碳排与执法规则集
- Web 决策表配置界面

### JV-08~09: 自动化触发器与编排 (cg-automation)

- 多维自动化触发器（数据变更、Cron、Webhook、MQ）
- 可视化节点编排

### JV-10~11: RBAC+ABAC 权限 (cg-permission)

- RBAC + ABAC 混合权限模型
- 行级/列级数据权限

### JV-12: Human-in-the-loop 机制 (cg-human-loop)

- AI 修改关键数据时人工确认
- 电子签章集成

## 性能指标

| 指标 | 目标 |
|:---|:---|
| 表单提交延迟 | ≤ 300ms |
| 流程启动延迟 | ≤ 500ms |
| 权限判断延迟 | ≤ 10ms |
| 规则执行延迟 | ≤ 50ms |

## 信创适配

| 组件 | 鲲鹏 | 飞腾 | 海光 | 龙芯 | 达梦 | 人大金仓 |
|:---|:---:|:---:|:---:|:---:|:---:|:---:|
| Java Biz | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ |

## 开发指南

详细开发指南请参考 [docs/tasks/java-engine-tasks.md](../../../docs/tasks/java-engine-tasks.md)。

## 许可证

Proprietary
