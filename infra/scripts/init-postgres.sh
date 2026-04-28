#!/bin/bash
# 初始化 PostgreSQL 数据库

set -e

echo "Initializing PostgreSQL databases..."

# 创建应用数据库
psql -v ON_ERROR_STOP=1 --username "$POSTGRES_USER" <<-EOSQL
    -- Python AI 数据库
    CREATE DATABASE cgbase_ai;
    
    -- Java 业务数据库
    CREATE DATABASE cgbase_biz;
    
    -- Go 网关数据库
    CREATE DATABASE cgbase_cloud;
    
    -- Rust 核心数据库
    CREATE DATABASE cgbase_core;
    
    -- 授权
    GRANT ALL PRIVILEGES ON DATABASE cgbase_ai TO postgres;
    GRANT ALL PRIVILEGES ON DATABASE cgbase_biz TO postgres;
    GRANT ALL PRIVILEGES ON DATABASE cgbase_cloud TO postgres;
    GRANT ALL PRIVILEGES ON DATABASE cgbase_core TO postgres;
EOSQL

echo "Databases created successfully"

# 创建扩展
psql -v ON_ERROR_STOP=1 --username "$POSTGRES_USER" --dbname cgbase_biz <<-EOSQL
    -- PostGIS 空间扩展
    CREATE EXTENSION IF NOT EXISTS postgis;
    CREATE EXTENSION IF NOT EXISTS postgis_topology;
    
    -- 时间序列扩展
    CREATE EXTENSION IF NOT EXISTS timescaledb CASCADE;
EOSQL

echo "Extensions installed"

# 创建基础表结构
psql -v ON_ERROR_STOP=1 --username "$POSTGRES_USER" --dbname cgbase_ai <<-EOSQL
    -- 算法注册表
    CREATE TABLE IF NOT EXISTS algorithms (
        algo_id VARCHAR(100) PRIMARY KEY,
        name VARCHAR(200) NOT NULL,
        description TEXT,
        version VARCHAR(50),
        status VARCHAR(20),
        endpoint_url VARCHAR(500),
        input_schema JSONB,
        output_schema JSONB,
        tags TEXT[],
        timeout INT DEFAULT 30,
        max_concurrent INT DEFAULT 10,
        created_at TIMESTAMP DEFAULT NOW(),
        updated_at TIMESTAMP DEFAULT NOW()
    );
    
    -- 流量配置表
    CREATE TABLE IF NOT EXISTS traffic_configs (
        algo_id VARCHAR(100) PRIMARY KEY REFERENCES algorithms(algo_id),
        strategy VARCHAR(50),
        versions JSONB,
        sticky_key VARCHAR(100),
        rules JSONB
    );
    
    -- 排放因子表
    CREATE TABLE IF NOT EXISTS emission_factors (
        factor_id VARCHAR(100) PRIMARY KEY,
        name VARCHAR(200),
        energy_type VARCHAR(50),
        value DECIMAL(10, 4),
        unit VARCHAR(50),
        scope VARCHAR(20),
        source_type VARCHAR(50),
        region VARCHAR(50),
        year INT,
        industry VARCHAR(50),
        standard VARCHAR(50),
        uncertainty DECIMAL(5, 2),
        reference TEXT,
        created_at TIMESTAMP DEFAULT NOW()
    );
    
    -- 文档表
    CREATE TABLE IF NOT EXISTS documents (
        doc_id VARCHAR(100) PRIMARY KEY,
        title VARCHAR(500),
        content TEXT,
        source VARCHAR(200),
        metadata JSONB,
        created_at TIMESTAMP DEFAULT NOW()
    );
EOSQL

echo "Schema created successfully"