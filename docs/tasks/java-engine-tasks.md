# Java 企业业务中枢引擎功能需求规格任务清单

> **定位**：政务和企业最复杂的业务逻辑铁三角，数据一致性、流程合规性的唯一兜底者。

---

## JV-00 基础模块 (cg-base)

### 功能描述
Java 引擎的公共基础设施，提供通用工具类、异常处理、日志规范、配置管理、与其他引擎的通信协议等。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| 框架版本 | Spring Boot 3.x |
| Java 版本 | JDK 17+ |
| 通信协议 | gRPC、REST |

### 任务清单

- [ ] **JV-00-001** 项目基础结构搭建
  - Maven 多模块项目初始化
  - 模块依赖关系定义
  - 公共父 POM 配置

- [ ] **JV-00-002** 实现 libs 公共库目录结构
  - libs/cg-common/ 通用工具库
  - libs/cg-proto/ Protobuf 生成代码
  - libs/cg-security/ 安全组件库
  - libs/cg-cache/ 缓存组件库

- [ ] **JV-00-003** Maven 依赖管理（参考 pyproject.toml 结构）
  - Spring Boot 3.x 依赖配置
  - Flowable/Camunda 流程引擎依赖
  - Drools 规则引擎依赖 (drools-core, drools-compiler)
  - gRPC 依赖 (grpc-netty, grpc-protobuf)
  - 数据库依赖 (PostgreSQL, 达梦, 人大金仓驱动)
  - 安全依赖 (国密算法库对接 Rust)
  - 测试依赖 (JUnit 5, Mockito, Testcontainers)

- [ ] **JV-00-004** 公共工具类库
  - 日期时间工具类
  - 字符串处理工具类
  - 集合操作工具类
  - 加密解密工具类（对接 Rust 国密）

- [ ] **JV-00-005** 统一异常处理
  - 全局异常处理器
  - 业务异常定义
  - 错误码规范化

- [ ] **JV-00-006** 统一日志规范
  - 日志配置标准化
  - TraceID 链路追踪集成
  - 操作日志注解

- [ ] **JV-00-007** 统一响应封装
  - 标准响应体定义
  - 分页响应封装
  - 错误响应格式

- [ ] **JV-00-008** 配置中心集成
  - Nacos/Apollo 配置中心集成
  - 配置动态刷新
  - 配置加密存储

- [ ] **JV-00-009** gRPC 通信基础设施
  - Protobuf 定义公共消息
  - gRPC 客户端配置（Rust/Go/Python）
  - gRPC 服务端配置

- [ ] **JV-00-010** 对接 Rust 核心底座
  - 元数据服务接口（RS-02）
  - SQL 沙箱校验接口（RS-04）
  - 国密加解密接口（RS-05/06）
  - 空间算子接口（RS-09）

- [ ] **JV-00-011** 对接 Go 云原生引擎
  - 网关鉴权接口
  - 物联数据接收接口
  - CEP 事件订阅接口

- [ ] **JV-00-012** 对接 Python AI 引擎
  - 算法调用接口（PY-01）
  - 公式计算接口（PY-03）
  - 碳核算模型接口（PY-04）

- [ ] **JV-00-013** 实现 tests 测试模块目录结构
  - tests/cg-test-common/ 测试公共组件
  - tests/cg-integration-tests/ 集成测试
  - tests/cg-performance-tests/ 性能测试

- [ ] **JV-00-014** 信创环境适配
  - 东方通中间件适配
  - 达梦数据库适配
  - 人大金仓数据库适配
  - 鲲鹏/飞腾/海光/龙芯架构测试

---

## JV-01 可视化动态数据模型

### 功能描述
零代码创建业务对象（表）、定义字段及 1:1/1:N/N:N 关联。原生支持：空间字段、时序绑定字段、公式字段（支持跨表引用国标公式）。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| 零代码程度 | Web 可视化配置 |
| 关联类型 | 1:1, 1:N, N:N |
| 特殊字段 | 空间、时序、公式 |

### 模块目录结构 (modules/cg-modeler/)

```
cg-modeler/
├── src/main/java/com/cgbase/modeler/
│   ├── entity/          # 实体类定义
│   ├── repository/      # 数据访问层
│   ├── service/         # 业务服务层
│   ├── controller/      # REST 控制器
│   ├── dto/             # 数据传输对象
│   ├── vo/              # 视图对象
│   ├── mapper/          # MyBatis Mapper
│   ├── config/          # 模块配置
│   └── util/            # 工具类
├── src/main/resources/
│   ├── mapper/          # MyBatis XML
│   └── db/              # 数据库迁移脚本
└── src/test/            # 单元测试
```

### 任务清单

- [ ] **JV-01-001** 实现 cg-modeler 模块目录结构
  - 创建模块基础包结构
  - 配置模块 pom.xml
  - 定义模块依赖关系

- [ ] **JV-01-002** 设计数据模型元数据结构
  - 表元数据定义
  - 字段元数据定义
  - 关联关系元数据定义

- [ ] **JV-01-002** 实现可视化表设计器
  - 拖拽式表创建
  - 字段类型选择器
  - 字段属性配置面板

- [ ] **JV-01-003** 实现关联关系配置
  - 1:1 关联配置
  - 1:N 关联配置
  - N:N 关联配置
  - 级联操作配置

- [ ] **JV-01-004** 实现空间字段支持
  - 几何类型字段(Point/LineString/Polygon)
  - 坐标系配置
  - 空间索引自动创建

- [ ] **JV-01-005** 实现时序绑定字段
  - 时序数据源绑定
  - 降采样策略配置
  - 历史数据查询接口

- [ ] **JV-01-006** 实现公式字段
  - 公式编辑器
  - 跨表引用支持
  - 国标公式库内置
  - 公式校验与计算

- [ ] **JV-01-007** 实现模型版本管理
  - 版本快照
  - 变更历史
  - 版本回滚

- [ ] **JV-01-008** 实现模型导入导出
  - JSON 导入导出
  - Excel 导入导出
  - 模型同步机制

- [ ] **JV-01-009** 编写单元测试
  - 模型创建测试
  - 关联关系测试
  - 公式计算测试

---

## JV-02 国标 BPMN 2.0 流程内核 (modules/cg-workflow/)

### 功能描述
基于 Flowable/Camunda 深度定制。支持排他/包容/并行网关、子流程、定时边界事件。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| 流程标准 | BPMN 2.0 |
| 基础框架 | Flowable/Camunda |
| 网关类型 | 排他、包容、并行 |

### 模块目录结构

```
cg-workflow/
├── src/main/java/com/cgbase/workflow/
│   ├── engine/          # 流程引擎核心
│   ├── designer/        # 流程设计器
│   ├── gateway/         # 网关实现
│   ├── subprocess/      # 子流程处理
│   ├── boundary/        # 边界事件
│   ├── variable/        # 流程变量管理
│   ├── instance/        # 流程实例管理
│   ├── listener/        # 流程监听器
│   ├── history/         # 历史记录管理
│   ├── form/            # 流程表单集成
│   ├── schedule/        # 流程调度
│   ├── monitor/         # 流程监控告警
│   ├── controller/      # REST 控制器
│   ├── dto/             # 数据传输对象
│   └── config/          # 模块配置
├── src/main/resources/
│   ├── processes/       # BPMN 流程定义文件
│   └── db/              # Flowable 数据库脚本
└── src/test/            # 单元测试
```

### 任务清单

- [ ] **JV-02-001** 实现 cg-workflow 模块目录结构
  - 创建模块基础包结构
  - 配置模块 pom.xml (Flowable/Camunda 依赖)
  - 定义模块依赖关系

- [ ] **JV-02-002** 集成流程引擎
  - Flowable/Camunda 选型与集成
  - 数据库表结构初始化
  - 引擎配置优化

- [ ] **JV-02-003** 实现流程设计器
  - BPMN 可视化设计器
  - 节点拖拽配置
  - 流程预览与校验

- [ ] **JV-02-004** 实现网关支持
  - 排他网关(Exclusive Gateway)
  - 包容网关(Inclusive Gateway)
  - 并行网关(Parallel Gateway)

- [ ] **JV-02-005** 实现子流程支持
  - 嵌入式子流程
  - 调用活动(子流程引用)
  - 事件子流程

- [ ] **JV-02-006** 实现边界事件
  - 定时边界事件
  - 消息边界事件
  - 信号边界事件
  - 错误边界事件

- [ ] **JV-02-007** 实现流程变量管理
  - 流程变量定义
  - 变量作用域
  - 变量持久化

- [ ] **JV-02-008** 实现流程实例管理
  - 流程启动接口
  - 流程查询接口
  - 流程挂起/激活
  - 流程删除与归档

- [ ] **JV-02-009** 实现流程监听器
  - 开始事件监听器
  - 结束事件监听器
  - 任务创建/完成监听器
  - 自定义监听器扩展点

- [ ] **JV-02-010** 实现历史记录管理
  - 流程历史查询
  - 任务历史查询
  - 变量历史追踪
  - 历史数据归档策略

- [ ] **JV-02-011** 实现流程表单集成
  - 动态表单绑定
  - 表单数据与流程变量映射
  - 表单权限控制
  - 表单版本管理

- [ ] **JV-02-012** 实现流程调度集成
  - 定时启动流程
  - 批量流程启动
  - 流程优先级调度

- [ ] **JV-02-013** 实现流程监控告警
  - 流程超时告警
  - 任务积压告警
  - 异常流程告警
  - 告警通知渠道集成

- [ ] **JV-02-014** 编写单元测试
  - 网关分支测试
  - 子流程测试
  - 边界事件测试
  - 监听器测试
  - 表单集成测试

---

## JV-03 政务审批特色节点 (modules/cg-workflow/approval/)

### 功能描述
扩展实现：会签（全部/一票否决/比例）、或签、加签/减签/转签、退回任意历史节点、挂起/唤醒。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| 会签类型 | 全部通过、一票否决、比例通过 |
| 退回支持 | 任意历史节点 |
| 签批操作 | 加签、减签、转签 |

### 模块目录结构

```
cg-workflow/src/main/java/com/cgbase/workflow/approval/
├── countersign/         # 会签节点
│   ├── AllPassStrategy.java
│   ├── OneVoteVetoStrategy.java
│   └── RatioPassStrategy.java
├── orsign/              # 或签节点
├── addsign/             # 加签功能
├── reducesign/          # 减签功能
├── transfersign/        # 转签功能
├── rollback/            # 退回功能
├── suspend/             # 挂起/唤醒
└── tracker/             # 签批进度跟踪
```

### 任务清单

- [ ] **JV-03-001** 实现审批特色节点包结构
  - 创建 approval 子包结构
  - 定义审批节点接口规范
  - 配置审批节点扩展点

- [ ] **JV-03-002** 实现会签节点
  - 全部通过策略
  - 一票否决策略
  - 比例通过策略
  - 会签进度跟踪

- [ ] **JV-03-003** 实现或签节点
  - 或签触发逻辑
  - 抢签机制
  - 或签结果合并

- [ ] **JV-03-004** 实现加签功能
  - 前加签
  - 后加签
  - 并行加签

- [ ] **JV-03-005** 实现减签功能
  - 减签条件判断
  - 减签通知
  - 减签记录

- [ ] **JV-03-006** 实现转签功能
  - 转签权限控制
  - 转签通知
  - 转签记录

- [ ] **JV-03-007** 实现退回功能
  - 退回历史节点选择
  - 退回路径保存
  - 退回后重新提交

- [ ] **JV-03-008** 实现挂起/唤醒
  - 流程挂起
  - 定时唤醒
  - 手动唤醒

- [ ] **JV-03-009** 编写单元测试
  - 会签场景测试
  - 加减签测试
  - 退回测试

---

## JV-04 动态审批人路由策略 (modules/cg-workflow/routing/)

### 功能描述
6种策略：指定人员/角色、发起人领导、表单字段值映射、部门负责人、自定义 Python 脚本函数、发起人自选。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| 路由策略 | 6 种 |
| 动态计算 | Python 脚本支持 |
| 策略组合 | 多策略组合 |

### 模块目录结构

```
cg-workflow/src/main/java/com/cgbase/workflow/routing/
├── strategy/            # 路由策略
│   ├── AssigneeStrategy.java      # 指定人员/角色
│   ├── LeaderStrategy.java        # 发起人领导
│   ├── FieldMappingStrategy.java  # 表单字段值映射
│   ├── DepartmentStrategy.java    # 部门负责人
│   ├── ScriptStrategy.java        # 自定义脚本
│   └── SelfSelectStrategy.java    # 发起人自选
├── combo/               # 策略组合
├── org/                 # 组织机构集成
├── executor/            # 路由执行器
└── resolver/            # 人员解析器
```

### 任务清单

- [ ] **JV-04-001** 实现审批人路由策略包结构
  - 创建 routing 子包结构
  - 定义路由策略接口
  - 配置策略执行器

- [ ] **JV-04-002** 实现指定人员/角色策略
  - 人员选择器
  - 角色选择器
  - 多人/多角色配置

- [ ] **JV-04-003** 实现发起人领导策略
  - 直属领导获取
  - 多级领导配置
  - 领导不存在处理

- [ ] **JV-04-004** 实现表单字段值映射策略
  - 字段值获取
  - 人员/角色映射表
  - 默认值配置

- [ ] **JV-04-005** 实现部门负责人策略
  - 部门树获取
  - 负责人查询
  - 多级部门负责人

- [ ] **JV-04-006** 实现自定义脚本策略
  - Python 脚本编辑器
  - 脚本沙箱执行（对接 Rust WASM 沙箱 RS-08）
  - 脚本结果解析
  - 脚本安全校验

- [ ] **JV-04-007** 实现发起人自选策略
  - 自选人员界面
  - 自选范围限制
  - 多人选择模式
  - 默认值配置

- [ ] **JV-04-008** 实现策略组合
  - 多策略优先级
  - 策略回退机制
  - 策略冲突解决

- [ ] **JV-04-009** 实现组织机构集成
  - 组织机构树同步
  - 部门层级关系维护
  - 岗位与人员关联
  - 外部组织系统对接（LDAP/AD）

- [ ] **JV-04-010** 编写单元测试
  - 各策略测试
  - 策略组合测试
  - 边界条件测试

---

## JV-05 流程仿真与热升级 (modules/cg-workflow/simulation/)

### 功能描述
支持输入模拟数据走完全流程验证分支；流程定义修改后，旧实例走旧版本，新实例走新版本，平滑过渡。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| 仿真支持 | 模拟数据驱动 |
| 版本策略 | 旧实例旧版本，新实例新版本 |
| 热升级 | 无停机升级 |

### 模块目录结构

```
cg-workflow/src/main/java/com/cgbase/workflow/simulation/
├── engine/              # 仿真引擎
│   ├── SimulationEngine.java
│   ├── SimulationContext.java
│   └── SimulationResult.java
├── predictor/           # 分支路径预测
├── report/              # 仿真报告生成
├── version/             # 流程版本管理
│   ├── VersionManager.java
│   ├── VersionSnapshot.java
│   └── VersionQueryService.java
├── binding/             # 实例版本绑定
├── hotupgrade/          # 热升级机制
│   ├── HotUpgradeManager.java
│   ├── GrayscalePublisher.java
│   └── CompatibilityChecker.java
├── migration/           # 流程迁移工具
│   ├── MigrationPlanner.java
│   ├── MigrationExecutor.java
│   └── MigrationRollback.java
└── config/              # 模块配置
```

### 任务清单

- [ ] **JV-05-001** 实现流程仿真与热升级包结构
  - 创建 simulation 子包结构
  - 定义仿真与版本接口
  - 配置热升级策略

- [ ] **JV-05-002** 实现流程仿真引擎
  - 模拟数据输入
  - 分支路径预测
  - 仿真报告生成

- [ ] **JV-05-003** 实现流程版本管理
  - 版本号自动递增
  - 版本快照存储
  - 版本查询接口

- [ ] **JV-05-004** 实现实例版本绑定
  - 实例创建时版本绑定
  - 版本状态跟踪
  - 版本迁移策略

- [ ] **JV-05-005** 实现热升级机制
  - 新版本部署
  - 旧版本兼容
  - 灰度发布支持

- [ ] **JV-05-006** 实现流程迁移工具
  - 迁移计划配置
  - 批量迁移执行
  - 迁移回滚

- [ ] **JV-05-007** 编写单元测试
  - 仿真测试
  - 版本兼容测试
  - 迁移测试

---

## JV-06 Drools 业务规则引擎 (modules/cg-rules/drools/)

### 功能描述
将复杂判断逻辑抽离为 `.drl` 规则文件，支持热部署和版本冲突解决。提供 Web 端 Excel-like 决策表配置界面。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| 规则引擎 | Drools |
| 配置方式 | Web 决策表 + DRL 文件 |
| 热部署 | 支持 |

### 模块目录结构

```
cg-rules/src/main/java/com/cgbase/rules/drools/
├── engine/              # Drools 引擎核心
│   ├── DroolsEngine.java
│   ├── KieSessionManager.java
│   └── RuleExecutionMonitor.java
├── version/             # 规则版本管理
│   ├── RuleVersionStore.java
│   ├── RuleVersionSwitcher.java
│   └── RuleVersionRollback.java
├── decisiontable/       # Web 决策表
│   ├── DecisionTableEditor.java
│   ├── ConditionColumnConfig.java
│   ├── ActionColumnConfig.java
│   └── DecisionTableExporter.java
├── hotdeploy/           # 规则热部署
│   ├── RuleHotDeployer.java
│   ├── RuleCompileCache.java
│   └── RuleDeployValidator.java
├── conflict/            # 规则冲突检测
│   ├── ConflictDetector.java
│   ├── ConflictAlerter.java
│   └── ConflictResolver.java
├── testtool/            # 规则测试工具
│   ├── RuleTestRunner.java
│   ├── BatchTestExecutor.java
│   └── RuleTestReport.java
├── controller/          # REST 控制器
├── dto/                 # 数据传输对象
└── config/              # 模块配置
```

### 任务清单

- [ ] **JV-06-001** 实现 cg-rules 模块目录结构
  - 创建 drools 子包结构
  - 配置模块 pom.xml (Drools 依赖)
  - 定义规则引擎接口

- [ ] **JV-06-002** 集成 Drools 引擎
  - Drools 依赖集成
  - KieSession 管理
  - 规则执行监控

- [ ] **JV-06-003** 实现规则版本管理
  - 规则版本存储
  - 版本切换
  - 版本回滚

- [ ] **JV-06-004** 实现 Web 决策表
  - Excel-like 界面
  - 条件列配置
  - 动作列配置
  - 决策表导入导出

- [ ] **JV-06-005** 实现规则热部署
  - 规则实时更新
  - 规则编译缓存
  - 部署验证

- [ ] **JV-06-006** 实现规则冲突检测
  - 规则冲突识别
  - 冲突告警
  - 冲突解决策略

- [ ] **JV-06-007** 实现规则测试工具
  - 规则测试用例
  - 批量测试执行
  - 测试报告

- [ ] **JV-06-008** 编写单元测试
  - 规则执行测试
  - 热部署测试
  - 冲突检测测试

---

## JV-07 国标碳排与执法规则集 (modules/cg-rules/standards/)

### 功能描述
内置 GB/T 2589 折标煤计算、ISO 14064 碳排放核算、耕地非农化判定规则等标准规则集，因子支持动态配置与一键重算。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| 内置标准 | GB/T 2589、ISO 14064、耕地非农化等 |
| 因子配置 | 动态配置 |
| 重算支持 | 一键重算 |

### 模块目录结构

```
cg-rules/src/main/java/com/cgbase/rules/standards/
├── carbon/              # 碳排放规则
│   ├── GBT2589Rule.java           # GB/T 2589 折标煤
│   ├── ISO14064Rule.java          # ISO 14064 碳排放核算
│   ├── CoefficientConfig.java     # 折标系数配置
│   └── EnergyTypeMapping.java     # 能源类型映射
├── land/                # 土地执法规则
│   ├── FarmlandRule.java          # 虫地非农化判定
│   ├── ConstructionLandRule.java  # 建设用地合规
│   └── SpatialBoundaryChecker.java # 空间越界检测
├── ecology/             # 生态环境执法
│   ├── DischargePermitRule.java   # 排污许可合规
│   ├── EiaApprovalRule.java       # 环评审批关联
│   ├── PollutionSourceRule.java   # 污染源超标判定
│   └── EcologicalRedlineRule.java # 生态红线越界
├── resource/            # 自然资源执法
│   ├── MiningRightRule.java       # 矿业权合规
│   ├── ForestLandRule.java        # 林地使用合规
│   ├── WaterResourceRule.java     # 水资源使用合规
│   └── SeaAreaRule.java           # 海域使用合规
├── factor/              # 因子动态配置
│   ├── FactorConfigService.java
│   ├── FactorVersionManager.java
│   └── FactorValidityChecker.java
├── recalc/              # 一键重算功能
│   ├── RecalcPlanner.java
│   ├── RecalcTaskScheduler.java
│   └── RecalcProgressTracker.java
├── controller/          # REST 控制器
├── dto/                 # 数据传输对象
└── config/              # 模块配置
```

### 任务清单

- [ ] **JV-07-001** 实现国标规则集包结构
  - 创建 standards 子包结构
  - 定义规则接口规范
  - 配置因子管理策略

- [ ] **JV-07-002** 实现 GB/T 2589 折标煤规则
  - 折标系数配置
  - 能源类型映射
  - 折标计算公式

- [ ] **JV-07-003** 实现 ISO 14064 碳排放规则
  - 排放源分类
  - 排放因子库
  - 碳排放计算公式

- [ ] **JV-07-004** 实现耕地非农化判定规则
  - 非农化判定条件
  - 土地利用类型匹配
  - 违规面积计算
  - 空间越界检测（对接 Rust RS-09）

- [ ] **JV-07-005** 实现建设用地合规规则
  - 用地性质合规校验
  - 建设规模合规校验
  - 用地审批关联校验

- [ ] **JV-07-006** 实现生态环境执法规则
  - 排污许可合规判定
  - 环评审批关联校验
  - 污染源超标判定
  - 生态红线越界判定

- [ ] **JV-07-007** 实现自然资源执法规则
  - 矿业权合规校验
  - 林地使用合规校验
  - 水资源使用合规校验
  - 海域使用合规校验

- [ ] **JV-07-008** 实现因子动态配置
  - 因子配置界面
  - 因子版本管理
  - 因子有效期

- [ ] **JV-07-009** 实现一键重算功能
  - 重算范围选择
  - 重算任务调度
  - 重算进度跟踪

- [ ] **JV-07-010** 编写单元测试
  - 各标准规则测试
  - 因子配置测试
  - 重算测试

---

## JV-08 多维自动化触发器 (modules/cg-automation/trigger/)

### 功能描述
支持 4 种触发：数据变更、Cron 定时、Webhook、消息队列事件。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| 触发类型 | 数据变更、Cron、Webhook、MQ |
| 触发响应 | 毫秒级 |

### 模块目录结构

```
cg-automation/src/main/java/com/cgbase/automation/trigger/
├── cdc/                 # 数据变更触发器
│   ├── CdcTrigger.java
│   ├── CdcEventCapture.java
│   └── CdcFilterCondition.java
├── cron/                # Cron 定时触发器
│   ├── CronTrigger.java
│   ├── CronExpressionParser.java
│   ├── TaskScheduler.java
│   └── DistributedLock.java
├── webhook/             # Webhook 触发器
│   ├── WebhookTrigger.java
│   ├── WebhookEndpointRegistry.java
│   ├── SignatureValidator.java
│   └── RetryMechanism.java
├── mq/                  # 消息队列触发器
│   ├── MqTrigger.java
│   ├── KafkaConsumer.java
│   ├── RabbitMqConsumer.java
│   └── MessageDeduplicator.java
├── manager/             # 触发器管理
│   ├── TriggerManager.java
│   ├── TriggerConfigService.java
│   └── TriggerLogService.java
├── controller/          # REST 控制器
├── dto/                 # 数据传输对象
└── config/              # 模块配置
```

### 任务清单

- [ ] **JV-08-001** 实现 cg-automation 模块目录结构
  - 创建 trigger 子包结构
  - 配置模块 pom.xml
  - 定义触发器接口

- [ ] **JV-08-002** 实现数据变更触发器
  - 数据库 CDC 集成
  - 变更事件捕获
  - 变更过滤条件

- [ ] **JV-08-003** 实现 Cron 定时触发器
  - Cron 表达式解析
  - 定时任务调度
  - 分布式锁支持

- [ ] **JV-08-004** 实现 Webhook 触发器
  - Webhook 端点注册
  - 请求签名验证
  - 重试机制

- [ ] **JV-08-005** 实现消息队列触发器
  - Kafka 消费者
  - RabbitMQ 消费者
  - 消息去重

- [ ] **JV-08-006** 实现触发器管理
  - 触发器配置界面
  - 触发器启用/禁用
  - 触发日志查询

- [ ] **JV-08-007** 编写单元测试
  - 各触发器测试
  - 触发器组合测试
  - 性能测试

---

## JV-09 自动化节点编排 (modules/cg-automation/orchestration/)

### 功能描述
可视化拖拽编排：条件分支、循环、CRUD、调外部 API、发通知、启动流程、调 Python 算法。支持指数退避重试与死信队列。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| 编排方式 | 可视化拖拽 |
| 节点类型 | 条件、循环、CRUD、API、通知、流程、算法 |
| 重试策略 | 指数退避 |

### 模块目录结构

```
cg-automation/src/main/java/com/cgbase/automation/orchestration/
├── model/               # 编排流程元模型
│   ├── NodeDefinition.java
│   ├── ConnectionRule.java
│   ├── ProcessVariable.java
│   └── OrchestrationFlow.java
├── designer/            # 可视化编排器
│   ├── OrchestrationDesigner.java
│   ├── NodeDragHandler.java
│   ├── ConnectionDrawer.java
│   └── NodeConfigPanel.java
├── node/                # 编排节点实现
│   ├── condition/       # 条件分支节点
│   │   ├── ConditionNode.java
│   │   └── MultiBranchNode.java
│   ├── loop/            # 循环节点
│   │   ├── LoopNode.java
│   │   └── LoopVariable.java
│   ├── crud/            # CRUD 节点
│   │   ├── CreateNode.java
│   │   ├── UpdateNode.java
│   │   ├── DeleteNode.java
│   │   └── QueryNode.java
│   ├── api/             # 外部 API 节点
│   │   ├── HttpApiNode.java
│   │   ├── AuthSupport.java
│   │   └── ResponseParser.java
│   ├── notify/          # 通知节点
│   │   ├── SmsNotifyNode.java
│   │   ├── EmailNotifyNode.java
│   │   ├── InAppNotifyNode.java
│   │   └── ImNotifyNode.java
│   ├── workflow/        # 启动流程节点
│   │   ├── StartProcessNode.java
│   │   └── AsyncProcessLauncher.java
│   └── algo/            # 调用算法节点
│   │   ├── AlgoCallNode.java
│   │   ├── ParamMapper.java
│   │   └── ResultHandler.java
├── retry/               # 重试与死信队列
│   ├── ExponentialBackoffRetry.java
│   ├── MaxRetryCounter.java
│   ├── DeadLetterQueue.java
│   └── DeadLetterReprocessor.java
├── executor/            # 编排执行器
├── controller/          # REST 控制器
├── dto/                 # 数据传输对象
└── config/              # 模块配置
```

### 任务清单

- [ ] **JV-09-001** 实现自动化编排包结构
  - 创建 orchestration 子包结构
  - 定义节点类型接口
  - 配置编排执行器

- [ ] **JV-09-002** 设计编排流程元模型
  - 节点类型定义
  - 连线规则
  - 流程变量

- [ ] **JV-09-003** 实现可视化编排器
  - 节点拖拽
  - 连线绘制
  - 节点配置面板

- [ ] **JV-09-004** 实现条件分支节点
  - 条件表达式
  - 多分支支持
  - 默认分支

- [ ] **JV-09-005** 实现循环节点
  - 循环条件
  - 循环变量
  - 最大循环次数

- [ ] **JV-09-006** 实现 CRUD 节点
  - 数据创建
  - 数据更新
  - 数据删除
  - 数据查询

- [ ] **JV-09-007** 实现外部 API 节点
  - HTTP 请求配置
  - 认证支持
  - 响应解析

- [ ] **JV-09-008** 实现通知节点
  - 短信通知
  - 邮件通知
  - 站内通知
  - 第三方 IM 通知

- [ ] **JV-09-009** 实现启动流程节点
  - 流程选择
  - 参数传递
  - 同步/异步启动

- [ ] **JV-09-010** 实现调用 Python 算法节点
  - 算法选择
  - 参数映射
  - 结果处理

- [ ] **JV-09-011** 实现重试与死信队列
  - 指数退避重试
  - 最大重试次数
  - 死信队列存储
  - 死信重处理

- [ ] **JV-09-012** 编写单元测试
  - 各节点测试
  - 编排流程测试
  - 重试测试

---

## JV-10 RBAC + ABAC 混合权限模型 (modules/cg-permission/rbac-abac/)

### 功能描述
RBAC 控制基础功能；ABAC 基于用户/资源/环境属性（时间/IP/设备）动态控制。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| 权限模型 | RBAC + ABAC 混合 |
| RBAC 功能 | 角色、权限、资源 |
| ABAC 属性 | 用户、资源、环境属性 |

### 模块目录结构

```
cg-permission/src/main/java/com/cgbase/permission/
├── rbac/                # RBAC 模型
│   ├── UserManager.java
│   ├── RoleManager.java
│   ├── PermissionManager.java
│   ├── ResourceManager.java
│   ├── RolePermissionBinding.java
│   ├── UserRoleBinding.java
│   └── PermissionInheritance.java
├── abac/                # ABAC 模型
│   ├── AttributeDefinition.java
│   ├── AttributePolicyConfig.java
│   ├── AttributeValueFetcher.java
│   ├── TimeAttributeChecker.java
│   ├── IpAttributeChecker.java
│   └── DeviceAttributeChecker.java
├── engine/              # 权限判断引擎
│   ├── RbacEvaluator.java
│   ├── AbacEvaluator.java
│   └── HybridPermissionEngine.java
├── admin/               # 权限管理界面
│   ├── RoleConfigService.java
│   ├── PermissionConfigService.java
│   └── AttributePolicyService.java
├── controller/          # REST 控制器
├── dto/                 # 数据传输对象
└── config/              # 模块配置
```

### 任务清单

- [ ] **JV-10-001** 实现 cg-permission 模块目录结构
  - 创建 rbac-abac 子包结构
  - 配置模块 pom.xml
  - 定义权限接口

- [ ] **JV-10-002** 实现 RBAC 模型
  - 用户管理
  - 角色管理
  - 权限管理
  - 资源管理

- [ ] **JV-10-003** 实现角色授权
  - 角色权限绑定
  - 用户角色绑定
  - 权限继承

- [ ] **JV-10-004** 实现 ABAC 模型
  - 属性定义
  - 属性策略配置
  - 属性值获取

- [ ] **JV-10-005** 实现环境属性控制
  - 时间属性（工作时间/非工作时间）
  - IP 属性（内网/外网）
  - 设备属性（移动端/PC端）

- [ ] **JV-10-006** 实现权限判断引擎
  - RBAC 判断逻辑
  - ABAC 判断逻辑
  - 混合判断策略

- [ ] **JV-10-007** 实现权限管理界面
  - 角色配置
  - 权限配置
  - 属性策略配置

- [ ] **JV-10-008** 编写单元测试
  - RBAC 测试
  - ABAC 测试
  - 混合测试

---

## JV-11 行级/列级数据权限 (modules/cg-permission/data-permission/)

### 功能描述
行级：基于数据字段条件过滤（如仅看本区县数据）；列级：精确控制字段可见/可编辑/隐藏。权限条件编译为 SQL WHERE 子句交由 Rust 校验。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| 行级权限 | SQL WHERE 条件 |
| 列级权限 | 字段可见/可编辑/隐藏 |
| 性能要求 | 编译为 SQL |

### 模块目录结构

```
cg-permission/src/main/java/com/cgbase/permission/data/
├── rowlevel/            # 行级权限
│   ├── RowPermissionModel.java
│   ├── ConditionSyntaxParser.java
│   ├── ConditionCompileRule.java
│   ├── SqlWhereGenerator.java
│   ├── RustValidateClient.java
│   └── template/
│   │   ├── DeptDataTemplate.java
│   │   ├── DistrictDataTemplate.java
│   │   ├── OwnerDataTemplate.java
│   │   └── CustomConditionTemplate.java
├── columnlevel/         # 列级权限
│   ├── ColumnPermissionModel.java
│   ├── FieldVisibilityManager.java
│   ├── FieldEditabilityManager.java
│   ├── FieldMaskingManager.java
│   └── FieldPermissionQuery.java
├── config/              # 权限配置界面
│   ├── RowPermissionConfig.java
│   ├── ColumnPermissionConfig.java
│   └── PermissionPreview.java
├── controller/          # REST 控制器
├── dto/                 # 数据传输对象
└── service/             # 服务层
```

### 任务清单

- [ ] **JV-11-001** 实现数据权限包结构
  - 创建 data-permission 子包结构
  - 定义权限条件语法
  - 配置 Rust 校验接口

- [ ] **JV-11-002** 设计行级权限模型
  - 权限条件语法
  - 条件编译规则
  - 条件存储结构

- [ ] **JV-11-003** 实现行级权限判断
  - 条件解析
  - SQL WHERE 生成
  - Rust 校验接口

- [ ] **JV-11-004** 实现常见行级权限模板
  - 本部门数据
  - 本区县数据
  - 本人创建数据
  - 自定义条件

- [ ] **JV-11-005** 设计列级权限模型
  - 字段可见性
  - 字段可编辑性
  - 字段隐藏

- [ ] **JV-11-006** 实现列级权限判断
  - 字段权限查询
  - 字段过滤
  - 字段脱敏

- [ ] **JV-11-007** 实现权限配置界面
  - 行级权限配置
  - 列级权限配置
  - 权限预览

- [ ] **JV-11-008** 编写单元测试
  - 行级权限测试
  - 列级权限测试
  - 性能测试

---

## JV-12 Human-in-the-loop 机制 (modules/cg-human-loop/)

### 功能描述
AI Agent 调用 Java 接口修改关键数据时，强制将状态挂起，推送至前端等待人类点击"确认签章"后才真正落库。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| 触发场景 | AI Agent 修改关键数据 |
| 挂起机制 | 状态挂起 |
| 确认方式 | 前端确认签章 |

### 模块目录结构

```
cg-human-loop/src/main/java/com/cgbase/humanloop/
├── flow/                # Human-in-the-loop 流程
│   ├── SuspendedState.java
│   ├── TriggerCondition.java
│   ├── ConfirmationFlow.java
│   └── FlowDesignService.java
├── marker/              # 关键数据标记
│   ├── DataSensitivityLevel.java
│   ├── ModifyTriggerRule.java
│   ├── ExceptionConfig.java
│   └── DataMarkerService.java
├── suspend/             # 挂起机制
│   ├── StateSuspender.java
│   ├── SuspendedDataStore.java
│   ├── TimeoutHandler.java
│   └── SuspendedDataRepository.java
├── confirm/             # 前端确认界面
│   ├── ConfirmMessagePusher.java
│   ├── ConfirmUiRenderer.java
│   ├── ConfirmOperationHandler.java
│   └── RejectOperationHandler.java
├── sign/                # 签章确认
│   ├── EsignIntegration.java
│   ├── SignatureValidator.java
│   ├── SignatureRecord.java
│   └── EsignClient.java
├── commit/              # 确认后落库
│   ├── ConfirmStateUpdater.java
│   ├── DataCommitter.java
│   ├── OperationLogger.java
│   └── TransactionManager.java
├── integration/         # AI Agent 接口
│   ├── AIAgentCallback.java
│   └── AIAgentInterceptor.java
├── controller/          # REST 控制器
├── dto/                 # 数据传输对象
└── config/              # 模块配置
```

### 任务清单

- [ ] **JV-12-001** 实现 cg-human-loop 模块目录结构
  - 创建模块基础包结构
  - 配置模块 pom.xml
  - 定义 Human-in-the-loop 接口

- [ ] **JV-12-002** 设计 Human-in-the-loop 流程
  - 挂起状态定义
  - 挂起触发条件
  - 确认流程设计

- [ ] **JV-12-003** 实现关键数据标记
  - 数据敏感级别
  - 修改触发规则
  - 例外配置

- [ ] **JV-12-004** 实现挂起机制
  - 状态挂起
  - 挂起数据暂存
  - 挂起超时处理

- [ ] **JV-12-005** 实现前端确认界面
  - 确认消息推送
  - 确认界面展示
  - 确认/拒绝操作

- [ ] **JV-12-006** 实现签章确认
  - 电子签章集成
  - 签章验证
  - 签章记录

- [ ] **JV-12-007** 实现确认后落库
  - 确认状态更新
  - 数据正式落库
  - 操作日志

- [ ] **JV-12-008** 编写单元测试
  - 挂起测试
  - 确认测试
  - 超时测试

---

## JV-13 测试与质量保障 (tests/)

### 功能描述
建立完整的测试体系，包括单元测试、集成测试、性能测试、安全测试，确保代码质量和系统稳定性。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| 单元测试覆盖率 | ≥ 80% |
| 集成测试 | 端到端场景覆盖 |
| 性能测试 | 满足性能基线 |
| 安全测试 | 等保三级、密评合规 |

### 模块目录结构

```
java-biz/tests/
├── cg-test-common/              # 测试公共组件
│   ├── src/main/java/com/cgbase/test/
│   │   ├── TestDataPreparer.java
│   │   ├── TestEnvironment.java
│   │   ├── MockFactory.java
│   │   └── TestAssertionUtils.java
│   └── pom.xml
├── cg-integration-tests/        # 集成测试
│   ├── src/test/java/com/cgbase/test/integration/
│   │   ├── JavaRustIntegrationTest.java
│   │   ├── JavaGoIntegrationTest.java
│   │   ├── JavaPythonIntegrationTest.java
│   │   ├── FullChainIntegrationTest.java
│   │   ├── workflow/
│   │   ├── rules/
│   │   ├── automation/
│   │   └── permission/
│   └── pom.xml
├── cg-performance-tests/        # 性能测试
│   ├── src/test/java/com/cgbase/test/performance/
│   │   ├── FormSubmitPerfTest.java
│   │   ├── WorkflowStartPerfTest.java
│   │   ├── PermissionEvalPerfTest.java
│   │   ├── RuleExecPerfTest.java
│   │   └── GatlingSimulation.java
│   └── pom.xml
├── cg-security-tests/           # 安全测试
│   ├── src/test/java/com/cgbase/test/security/
│   │   ├── SqlInjectionTest.java
│   │   ├── PermissionBypassTest.java
│   │   ├── DataLeakageTest.java
│   │   └── GmCryptoValidationTest.java
│   └── pom.xml
```

### 任务清单

- [ ] **JV-13-001** 实现 tests 模块目录结构
  - 创建测试模块包结构
  - 配置测试模块 pom.xml
  - 定义测试公共组件

- [ ] **JV-13-002** 建立单元测试框架
  - JUnit 5 集成
  - Mockito 集成
  - 测试数据准备工具
  - 测试覆盖率报告（JaCoCo）

- [ ] **JV-13-003** 编写核心模块单元测试
  - cg-modeler 模块测试
  - cg-workflow 模块测试
  - cg-rules 模块测试
  - cg-automation 模块测试
  - cg-permission 模块测试
  - cg-human-loop 模块测试

- [ ] **JV-13-004** 建立集成测试框架
  - Testcontainers 集成
  - 测试数据库隔离
  - 测试环境配置
  - 测试数据清理

- [ ] **JV-13-005** 编写引擎间集成测试
  - Java-Rust 集成测试
  - Java-Go 集成测试
  - Java-Python 集成测试
  - 全链路集成测试

- [ ] **JV-13-006** 建立性能测试体系
  - JMeter/Gatling 集成
  - 性能基线测试用例
  - 性能回归测试
  - 性能报告生成

- [ ] **JV-13-007** 建立安全测试体系
  - SQL 注入测试
  - 权限绕过测试
  - 敏感数据泄露测试
  - 国密算法验证测试

- [ ] **JV-13-008** 建立 CI/CD 质量门禁
  - 代码质量检查（SonarQube）
  - 单元测试覆盖率门禁
  - 安全扫描集成
  - 自动化部署流水线

---

## JV-14 文档与交付 (docs/)

### 功能描述
编写完整的技术文档、API 文档、部署文档，确保项目可维护、可交付。

### 技术规格

| 指标 | 要求 |
|:---|:---|
| API 文档 | OpenAPI 3.0 规范 |
| 技术文档 | Markdown 格式 |
| 部署文档 | Docker/K8s |

### 文档目录结构

```
java-biz/docs/
├── api/                        # API 文档
│   ├── openapi.yaml            # OpenAPI 规范
│   ├── swagger-ui/             # Swagger UI 配置
│   └── examples/               # 接口示例
├── design/                     # 技术设计文档
│   ├── module-design.md        # 模块设计文档
│   ├── database-design.md      # 数据库设计文档
│   ├── interface-design.md     # 接口设计文档
│   └── adr/                    # 架构决策记录
├── deployment/                 # 部署运维文档
│   ├── docker-build.md         # Docker 镜像构建
│   ├── k8s-deploy.md           # K8s 部署
│   ├── config-guide.md         # 配置说明
│   └── ops-manual.md           # 运维手册
├── user/                       # 用户手册
│   ├── user-guide.md           # 功能使用手册
│   ├── faq.md                  # 常见问题解答
│   └── best-practices.md       # 最佳实践指南
└── README.md                   # 模块说明
```

### 任务清单

- [ ] **JV-14-001** 实现 docs 文档目录结构
  - 创建文档目录结构
  - 配置 Swagger UI
  - 定义文档规范

- [ ] **JV-14-002** 编写 API 文档
  - OpenAPI 规范定义
  - Swagger UI 集成
  - 接口示例编写

- [ ] **JV-14-003** 编写技术设计文档
  - 模块设计文档
  - 数据库设计文档
  - 接口设计文档
  - 架构决策记录（ADR）

- [ ] **JV-14-004** 编写部署运维文档
  - Docker 镜像构建文档
  - K8s 部署文档
  - 配置说明文档
  - 运维手册

- [ ] **JV-14-005** 编写用户手册
  - 功能使用手册
  - 常见问题解答
  - 最佳实践指南

---

## 非功能性需求

### 性能要求

| 指标 | 要求 |
|:---|:---|
| 表单提交延迟 | ≤ 300ms |
| 流程启动延迟 | ≤ 500ms |
| 权限判断延迟 | ≤ 10ms |
| 规则执行延迟 | ≤ 50ms |

### 可靠性要求

- [ ] 流程实例数据持久化
- [ ] 规则执行日志完整
- [ ] 权限变更实时生效
- [ ] 触发器高可用

### 兼容性要求

- [ ] 信创中间件适配（东方通等）
- [ ] 信创数据库适配（达梦、人大金仓等）
- [ ] 鲲鹏/飞腾/海光/龙芯架构支持

---

## 里程碑

| 阶段 | 内容 | 预计周期 |
|:---|:---|:---|
| M0 | JV-00 基础模块搭建 | 2周 |
| M1 | JV-01 数据模型 | 3周 |
| M2 | JV-02~05 流程引擎 | 5周 |
| M3 | JV-06~07 规则引擎 | 3周 |
| M4 | JV-08~09 自动化编排 | 3周 |
| M5 | JV-10~12 权限与人机协同 | 3周 |
| M6 | JV-13~14 测试与文档 | 3周 |
| M7 | 集成测试与优化 | 2周 |

---

## 任务统计

| 模块 | 任务数量 | 状态 |
|:---|:---:|:---:|
| JV-00 基础模块 | 14 | 待开始 |
| JV-01 数据模型 | 10 | 待开始 |
| JV-02 流程内核 | 14 | 待开始 |
| JV-03 政务审批节点 | 9 | 待开始 |
| JV-04 审批人路由 | 10 | 待开始 |
| JV-05 流程仿真与热升级 | 7 | 待开始 |
| JV-06 Drools 规则引擎 | 8 | 待开始 |
| JV-07 国标规则集 | 10 | 待开始 |
| JV-08 自动化触发器 | 7 | 待开始 |
| JV-09 自动化节点编排 | 12 | 待开始 |
| JV-10 权限模型 | 8 | 待开始 |
| JV-11 数据权限 | 8 | 待开始 |
| JV-12 Human-in-the-loop | 8 | 待开始 |
| JV-13 测试与质量保障 | 8 | 待开始 |
| JV-14 文档与交付 | 5 | 待开始 |
| **总计** | **126** | 待开始 |

---

## Java 引擎完整目录结构

```
java-biz/
├── pom.xml                        # 父 POM
├── libs/                          # 公共库
│   ├── cg-common/                 # 通用工具库
│   ├── cg-proto/                  # Protobuf 生成代码
│   ├── cg-security/               # 安全组件库
│   └── cg-cache/                  # 缓存组件库
├── modules/                       # 业务模块
│   ├── cg-base/                   # JV-00 基础模块
│   ├── cg-modeler/                # JV-01 数据模型
│   ├── cg-workflow/               # JV-02~05 流程引擎
│   │   ├── engine/
│   │   ├── designer/
│   │   ├── gateway/
│   │   ├── subprocess/
│   │   ├── boundary/
│   │   ├── variable/
│   │   ├── instance/
│   │   ├── listener/
│   │   ├── history/
│   │   ├── form/
│   │   ├── schedule/
│   │   ├── monitor/
│   │   ├── approval/              # JV-03 政务审批节点
│   │   ├── routing/               # JV-04 审批人路由
│   │   └── simulation/            # JV-05 仿真与热升级
│   ├── cg-rules/                  # JV-06~07 规则引擎
│   │   ├── drools/
│   │   └── standards/
│   ├── cg-automation/             # JV-08~09 自动化
│   │   ├── trigger/
│   │   └── orchestration/
│   ├── cg-permission/             # JV-10~11 权限
│   │   ├── rbac-abac/
│   │   └── data-permission/
│   └── cg-human-loop/             # JV-12 人机协同
├── tests/                         # JV-13 测试模块
│   ├── cg-test-common/
│   ├── cg-integration-tests/
│   ├── cg-performance-tests/
│   └── cg-security-tests/
├── docs/                          # JV-14 文档
│   ├── api/
│   ├── design/
│   ├── deployment/
│   └── user/
└── README.md
```