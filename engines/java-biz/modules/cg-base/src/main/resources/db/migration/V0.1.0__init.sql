-- CGBase Java 引擎数据库初始化脚本
-- 数据库: PostgreSQL
-- 版本: 0.1.0

-- 创建数据库
CREATE DATABASE cgbase
    WITH ENCODING 'UTF8'
    LC_COLLATE = 'zh_CN.UTF-8'
    LC_CTYPE = 'zh_CN.UTF-8'
    TEMPLATE = template0;

\c cgbase

-- 启用 PostGIS 扩展 (空间字段支持)
CREATE EXTENSION IF NOT EXISTS postgis;

-- ============================================
-- JV-01: 数据模型相关表
-- ============================================

-- 数据模型表
CREATE TABLE cg_data_model (
    id              BIGINT PRIMARY KEY,
    name            VARCHAR(100) NOT NULL COMMENT '模型名称',
    code            VARCHAR(50) NOT NULL UNIQUE COMMENT '模型编码',
    table_name      VARCHAR(100) NOT NULL COMMENT '物理表名',
    description     TEXT COMMENT '模型描述',
    version         INTEGER DEFAULT 1 COMMENT '版本号',
    status          INTEGER DEFAULT 0 COMMENT '状态: 0-草稿, 1-已发布, 2-已归档',
    fields          JSONB COMMENT '字段定义 (JSON)',
    relations       JSONB COMMENT '关联关系定义 (JSON)',
    created_by      VARCHAR(50) COMMENT '创建人',
    created_time    TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
    updated_by      VARCHAR(50) COMMENT '更新人',
    updated_time    TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
    deleted         INTEGER DEFAULT 0 COMMENT '逻辑删除: 0-未删除, 1-已删除'
);

COMMENT ON TABLE cg_data_model IS '数据模型表';
CREATE INDEX idx_data_model_code ON cg_data_model(code);
CREATE INDEX idx_data_model_status ON cg_data_model(status);

-- 模型字段表
CREATE TABLE cg_model_field (
    id                  BIGINT PRIMARY KEY,
    model_id            BIGINT NOT NULL REFERENCES cg_data_model(id),
    name                VARCHAR(100) NOT NULL COMMENT '字段名称',
    code                VARCHAR(50) NOT NULL COMMENT '字段编码',
    field_type          VARCHAR(20) NOT NULL COMMENT '字段类型',
    length              INTEGER COMMENT '字段长度',
    precision           INTEGER COMMENT '精度',
    required            BOOLEAN DEFAULT FALSE COMMENT '是否必填',
    default_value       VARCHAR(500) COMMENT '默认值',
    description         TEXT COMMENT '字段描述',
    sort_order          INTEGER DEFAULT 0 COMMENT '排序序号',
    encrypted           BOOLEAN DEFAULT FALSE COMMENT '是否加密',
    formula             TEXT COMMENT '公式表达式',
    spatial_type        VARCHAR(20) COMMENT '空间类型',
    srid                INTEGER COMMENT '坐标系',
    timeseries_source   VARCHAR(100) COMMENT '时序数据源',
    downsampling        VARCHAR(50) COMMENT '降采样策略',
    created_time        TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
    updated_time        TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
    deleted             INTEGER DEFAULT 0 COMMENT '逻辑删除',
    UNIQUE(model_id, code)
);

COMMENT ON TABLE cg_model_field IS '模型字段表';
CREATE INDEX idx_model_field_model_id ON cg_model_field(model_id);

-- ============================================
-- JV-02: 流程引擎相关表 (Flowable)
-- ============================================
-- Flowable 会自动创建所需的表，此处仅创建扩展表

-- 流程审批扩展表
CREATE TABLE cg_workflow_approval (
    id                  BIGINT PRIMARY KEY,
    process_instance_id VARCHAR(64) NOT NULL COMMENT '流程实例ID',
    task_id             VARCHAR(64) NOT NULL COMMENT '任务ID',
    approval_type       VARCHAR(20) NOT NULL COMMENT '审批类型: countersign/orsign/addsign',
    approver_id         BIGINT NOT NULL COMMENT '审批人ID',
    approver_name       VARCHAR(50) COMMENT '审批人姓名',
    approval_result     VARCHAR(20) COMMENT '审批结果: agree/reject/transfer',
    comment             TEXT COMMENT '审批意见',
    sign_image          VARCHAR(500) COMMENT '签章图片',
    created_time        TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间'
);

COMMENT ON TABLE cg_workflow_approval IS '流程审批扩展表';
CREATE INDEX idx_approval_process_id ON cg_workflow_approval(process_instance_id);

-- ============================================
-- JV-06: 规则引擎相关表
-- ============================================

-- 规则定义表
CREATE TABLE cg_rule_definition (
    id              BIGINT PRIMARY KEY,
    name            VARCHAR(100) NOT NULL COMMENT '规则名称',
    code            VARCHAR(50) NOT NULL UNIQUE COMMENT '规则编码',
    description     TEXT COMMENT '规则描述',
    rule_type       VARCHAR(20) NOT NULL COMMENT '规则类型: drl/decision_table',
    rule_content    TEXT NOT NULL COMMENT '规则内容',
    version         INTEGER DEFAULT 1 COMMENT '版本号',
    status          INTEGER DEFAULT 0 COMMENT '状态: 0-草稿, 1-已发布',
    created_by      VARCHAR(50) COMMENT '创建人',
    created_time    TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
    updated_time    TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
    deleted         INTEGER DEFAULT 0 COMMENT '逻辑删除'
);

COMMENT ON TABLE cg_rule_definition IS '规则定义表';
CREATE INDEX idx_rule_definition_code ON cg_rule_definition(code);

-- ============================================
-- JV-08: 自动化触发器相关表
-- ============================================

-- 触发器定义表
CREATE TABLE cg_trigger_definition (
    id              BIGINT PRIMARY KEY,
    name            VARCHAR(100) NOT NULL COMMENT '触发器名称',
    code            VARCHAR(50) NOT NULL UNIQUE COMMENT '触发器编码',
    trigger_type    VARCHAR(20) NOT NULL COMMENT '触发类型: data_change/cron/webhook/mq',
    trigger_config  JSONB NOT NULL COMMENT '触发器配置',
    action_config   JSONB NOT NULL COMMENT '动作配置',
    status          INTEGER DEFAULT 1 COMMENT '状态: 0-禁用, 1-启用',
    created_by      VARCHAR(50) COMMENT '创建人',
    created_time    TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
    updated_time    TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
    deleted         INTEGER DEFAULT 0 COMMENT '逻辑删除'
);

COMMENT ON TABLE cg_trigger_definition IS '触发器定义表';

-- 触发器执行日志表
CREATE TABLE cg_trigger_log (
    id              BIGINT PRIMARY KEY,
    trigger_id      BIGINT NOT NULL REFERENCES cg_trigger_definition(id),
    trigger_type    VARCHAR(20) NOT NULL COMMENT '触发类型',
    trigger_data    JSONB COMMENT '触发数据',
    execution_result VARCHAR(20) COMMENT '执行结果: success/failed',
    error_message   TEXT COMMENT '错误信息',
    execution_time  TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '执行时间'
);

COMMENT ON TABLE cg_trigger_log IS '触发器执行日志表';
CREATE INDEX idx_trigger_log_trigger_id ON cg_trigger_log(trigger_id);
CREATE INDEX idx_trigger_log_time ON cg_trigger_log(execution_time);

-- ============================================
-- JV-10: 权限相关表
-- ============================================

-- 角色表
CREATE TABLE cg_role (
    id              BIGINT PRIMARY KEY,
    name            VARCHAR(50) NOT NULL COMMENT '角色名称',
    code            VARCHAR(50) NOT NULL UNIQUE COMMENT '角色编码',
    description     TEXT COMMENT '角色描述',
    role_type       VARCHAR(20) DEFAULT 'RBAC' COMMENT '角色类型: RBAC/ABAC',
    created_time    TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
    updated_time    TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
    deleted         INTEGER DEFAULT 0 COMMENT '逻辑删除'
);

COMMENT ON TABLE cg_role IS '角色表';

-- 权限策略表 (ABAC)
CREATE TABLE cg_permission_policy (
    id              BIGINT PRIMARY KEY,
    name            VARCHAR(100) NOT NULL COMMENT '策略名称',
    code            VARCHAR(50) NOT NULL UNIQUE COMMENT '策略编码',
    policy_type     VARCHAR(20) NOT NULL COMMENT '策略类型: row/column',
    policy_content  JSONB NOT NULL COMMENT '策略内容',
    status          INTEGER DEFAULT 1 COMMENT '状态: 0-禁用, 1-启用',
    created_by      VARCHAR(50) COMMENT '创建人',
    created_time    TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
    updated_time    TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '更新时间',
    deleted         INTEGER DEFAULT 0 COMMENT '逻辑删除'
);

COMMENT ON TABLE cg_permission_policy IS '权限策略表';

-- ============================================
-- JV-12: Human-in-the-loop 相关表
-- ============================================

-- 人工确认记录表
CREATE TABLE cg_human_confirmation (
    id                  BIGINT PRIMARY KEY,
    business_id         VARCHAR(64) NOT NULL COMMENT '业务ID',
    business_type       VARCHAR(50) NOT NULL COMMENT '业务类型',
    data_before         JSONB COMMENT '修改前数据',
    data_after          JSONB COMMENT '修改后数据',
    status              VARCHAR(20) DEFAULT 'PENDING' COMMENT '状态: PENDING/CONFIRMED/REJECTED/TIMEOUT',
    confirmer_id        BIGINT COMMENT '确认人ID',
    confirmer_name      VARCHAR(50) COMMENT '确认人姓名',
    confirm_time        TIMESTAMP COMMENT '确认时间',
    comment             TEXT COMMENT '确认意见',
    sign_image          VARCHAR(500) COMMENT '签章图片',
    timeout_at          TIMESTAMP COMMENT '超时时间',
    created_time        TIMESTAMP DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间'
);

COMMENT ON TABLE cg_human_confirmation IS '人工确认记录表';
CREATE INDEX idx_human_confirmation_status ON cg_human_confirmation(status);
CREATE INDEX idx_human_confirmation_timeout ON cg_human_confirmation(timeout_at);
