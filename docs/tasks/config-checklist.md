# CGBase 全平台配置清单

> **用途**：供安装部署人员在系统部署、运维阶段使用，涵盖所有需要配置的参数及说明示例。

---

## 配置清单总览

| 分类 | 配置项数量 | 配置文件 | 重要级别 |
|:---|:---:|:---|:---:|
| 基础设施 | 45 | config/infra.yaml | ★★★★★ |
| 数据存储 | 38 | config/storage.yaml | ★★★★★ |
| 安全密钥 | 32 | config/security.yaml | ★★★★★ |
| 网关路由 | 28 | config/gateway.yaml | ★★★★ |
| 物联网 | 35 | config/iot.yaml | ★★★★ |
| AI 模型 | 42 | config/ai.yaml | ★★★★ |
| 业务流程 | 36 | config/biz.yaml | ★★★ |
| 前端渲染 | 25 | config/frontend.yaml | ★★★ |
| 运维监控 | 30 | config/ops.yaml | ★★★★ |
| **总计** | **311** | - | - |

---

## 一、基础设施配置

### 1.1 集群基础配置

```yaml
# config/infra.yaml
cluster:
  # 集群名称
  name: "cgbase-prod"
  # 示例: cgbase-prod, cgbase-dev, cgbase-test
  
  # 集群节点数
  nodes: 3
  # 示例: 1 (单机), 3 (小型), 5 (中型), 7+ (大型)
  
  # 集群模式
  mode: "ha"
  # 示例: standalone (单机), ha (高可用), distributed (分布式)

kubernetes:
  # K8s API Server 地址
  api_server: "https://k8s-api.example.com:6443"
  # 示例: https://192.168.1.100:6443
  
  # K8s 版本
  version: "1.28"
  # 示例: 1.26, 1.27, 1.28
  
  # Namespace
  namespace: "cgbase"
  # 示例: cgbase, cgbase-prod, default
  
  # Helm Chart 版本
  helm_chart_version: "v1.0.0"
  # 示例: v1.0.0, v1.1.0, v2.0.0
```

### 1.2 容器镜像配置

```yaml
images:
  # 镜像仓库地址
  registry: "registry.example.com/cgbase"
  # 示例: registry.cn-hangzhou.aliyuncs.com/cgbase
  
  # 镜像拉取策略
  pull_policy: "IfNotPresent"
  # 示例: Always, IfNotPresent, Never
  
  # 镜像拉取密钥
  pull_secret: "registry-secret"
  # 示例: 需预先创建 k8s secret
  
  # 各引擎镜像版本
  versions:
    rust_core: "v1.0.0"
    java_biz: "v1.0.0"
    go_cloud: "v1.0.0"
    python_ai: "v1.0.0"
    ts_web: "v1.0.0"
    agents: "v1.0.0"
```

### 1.3 资源限制配置

```yaml
resources:
  # Rust 核心底座
  rust_core:
    replicas: 2
    cpu_request: "500m"
    cpu_limit: "2000m"
    memory_request: "512Mi"
    memory_limit: "2Gi"
    # 示例: 生产环境建议 2 核 4G
    
  # Java 业务中枢
  java_biz:
    replicas: 3
    cpu_request: "1000m"
    cpu_limit: "4000m"
    memory_request: "2Gi"
    memory_limit: "8Gi"
    # 示例: 生产环境建议 4 核 8G，3副本
    
  # Go 云原生神经
  go_cloud:
    replicas: 3
    cpu_request: "500m"
    cpu_limit: "2000m"
    memory_request: "1Gi"
    memory_limit: "4Gi"
    # 示例: 网关需要更高并发，建议多副本
    
  # Python AI 算法
  python_ai:
    replicas: 2
    cpu_request: "2000m"
    cpu_limit: "8000m"
    memory_request: "4Gi"
    memory_limit: "16Gi"
    gpu_limit: "1"
    # 示例: AI 服务需要 GPU，建议 8 核 16G
    
  # TypeScript 全栈
  ts_web:
    replicas: 2
    cpu_request: "500m"
    cpu_limit: "2000m"
    memory_request: "1Gi"
    memory_limit: "4Gi"
    # 示例: SSR 渲染需要足够内存
```

### 1.4 网络配置

```yaml
network:
  # 服务端口配置
  ports:
    gateway_http: 80
    gateway_https: 443
    java_grpc: 9090
    python_grpc: 9091
    rust_cgso: 9092
    mqtt_broker: 1883
    mqtt_broker_ssl: 8883
    
  # 内部服务通信
  internal:
    # 服务发现方式
    discovery: "k8s-service"
    # 示例: k8s-service, nacos, consul
    
    # 服务通信协议
    protocol: "grpc"
    # 示例: grpc, http
    
  # 外部访问配置
  external:
    # 域名
    domain: "cgbase.example.com"
    # 示例: cgbase.gov.cn
    
    # CDN 域名
    cdn_domain: "cdn.example.com"
    # 示例: cdn.cgbase.gov.cn
    
    # SSL 证书
    ssl_cert_secret: "cgbase-tls"
```

---

## 二、数据存储配置

### 2.1 关系型数据库配置

```yaml
database:
  # PostgreSQL 主库
  postgresql:
    # 主库地址
    host: "postgres-primary.example.com"
    # 示例: 192.168.1.10
    
    # 主库端口
    port: 5432
    # 示例: 5432 (默认)
    
    # 数据库名
    database: "cgbase"
    # 示例: cgbase
    
    # 用户名
    username: "cgbase_user"
    # 示例: cgbase_admin
    
    # 密码 (建议使用 Secret)
    password_secret: "postgres-password"
    # 示例: k8s secret 名称
    
    # 连接池配置
    pool:
      min_size: 10
      max_size: 100
      idle_timeout: 300000  # ms
      # 示例: 生产环境建议 10-100 连接
      
    # 从库配置 (读写分离)
    replicas:
      - host: "postgres-replica1.example.com"
        port: 5432
        read_weight: 50
      - host: "postgres-replica2.example.com"
        port: 5432
        read_weight: 50
```

### 2.2 信创数据库配置

```yaml
database:
  # 达梦数据库
  dameng:
    host: "dameng.example.com"
    port: 5236
    database: "CGBASE"
    username: "CGBASE_USER"
    password_secret: "dameng-password"
    # 示例: 信创环境替换 PostgreSQL
    
  # 人大金仓数据库
  kingbase:
    host: "kingbase.example.com"
    port: 54321
    database: "cgbase"
    username: "cgbase_user"
    password_secret: "kingbase-password"
    # 示例: 信创环境替换 PostgreSQL
```

### 2.3 时序数据库配置

```yaml
timeseries:
  # TDengine 配置
  tdengine:
    # 服务地址
    host: "tdengine.example.com"
    # 示例: 192.168.1.20
    
    # 端口
    port: 6041
    # 示例: 6041 (REST API)
    
    # 数据库名
    database: "cgbase_ts"
    # 示例: cgbase_ts
    
    # 用户名
    username: "root"
    
    # 密码
    password_secret: "tdengine-password"
    
    # 连接池配置
    pool_size: 50
    # 示例: 20-200
    
    # 写入优化配置
    write:
      batch_size: 1000
      # 示例: 100-10000 条/批次
      
      flush_interval: 1000  # ms
      # 示例: 500-5000 ms
      
      max_buffer_size: 10000
      # 示例: 内存缓冲区最大条数
```

### 2.4 空间数据库配置

```yaml
spatial:
  # PostGIS 配置
  postgis:
    # 使用 PostgreSQL 同一实例或独立实例
    host: "postgres-primary.example.com"
    port: 5432
    database: "cgbase_spatial"
    username: "cgbase_user"
    password_secret: "postgres-password"
    
    # 空间索引配置
    index:
      type: "gist"
      # 示例: gist, btree
      
      auto_create: true
      # 示例: 自动为空间字段创建索引
```

### 2.5 文件存储配置

```yaml
storage:
  # MinIO 配置
  minio:
    # 服务地址
    endpoint: "minio.example.com:9000"
    # 示例: 192.168.1.30:9000
    
    # 控制台地址
    console_endpoint: "minio-console.example.com:9001"
    
    # Access Key
    access_key_secret: "minio-access-key"
    
    # Secret Key
    secret_key_secret: "minio-secret-key"
    
    # 存储桶配置
    buckets:
      - name: "cgbase-documents"
        policy: "private"
        # 示例: 文档存储桶
        
      - name: "cgbase-images"
        policy: "private"
        # 示例: 图片存储桶
        
      - name: "cgbase-remote-sensing"
        policy: "private"
        # 示例: 遥感影像存储桶
        
      - name: "cgbase-public"
        policy: "public"
        # 示例: 公共资源存储桶
        
    # 分片上传配置
    upload:
      chunk_size: 10485760  # 10MB
      # 示例: 5MB-50MB
      
      max_concurrent: 5
      # 示例: 并发分片数
```

### 2.6 缓存配置

```yaml
cache:
  # Redis 配置
  redis:
    # 服务地址
    host: "redis.example.com"
    # 示例: 192.168.1.40
    
    # 端口
    port: 6379
    
    # 密码
    password_secret: "redis-password"
    
    # 数据库索引
    database: 0
    # 示例: 0-15
    
    # 连接池配置
    pool:
      min_size: 5
      max_size: 50
      
    # 集群配置
    cluster:
      enabled: false
      nodes:
        - "redis-node1.example.com:6379"
        - "redis-node2.example.com:6379"
        - "redis-node3.example.com:6379"
```

---

## 三、安全密钥配置

### 3.1 国密算法配置

```yaml
crypto:
  # SM2 签名密钥
  sm2:
    # 私钥文件路径
    private_key_file: "/etc/cgbase/keys/sm2_private.key"
    # 示例: HSM 存储路径或文件路径
    
    # 公钥文件路径
    public_key_file: "/etc/cgbase/keys/sm2_public.key"
    
    # 密钥来源
    key_source: "file"
    # 示例: file, hsm, kms
    
  # SM4 加密密钥
  sm4:
    # 主密钥
    master_key_secret: "sm4-master-key"
    # 示例: 32字节十六进制密钥
    
    # 密钥版本
    current_version: "v1"
    
    # 轮换周期
    rotation_period: 90  # 天
    # 示例: 30-365 天
```

### 3.2 KMS/HSM 配置

```yaml
key_management:
  # KMS 配置
  kms:
    # KMS 服务地址
    endpoint: "kms.example.com"
    # 示例: 内部 KMS 服务地址
    
    # API 密钥
    api_key_secret: "kms-api-key"
    
    # 密钥 ID 映射
    key_ids:
      sm2_sign: "key-sm2-sign-001"
      sm4_data: "key-sm4-data-001"
      sm4_audit: "key-sm4-audit-001"
      
  # HSM 配置
  hsm:
    # HSM 类型
    type: "thales"
    # 示例: thales, safenet, huawei
    
    # HSM 地址
    endpoint: "hsm.example.com"
    
    # HSM 槽位
    slot: 0
    
    # HSM 密码
    password_secret: "hsm-password"
    
    # 降级策略
    fallback:
      enabled: true
      fallback_to: "kms"
      # 示例: HSM 故障时降级到 KMS
```

### 3.3 字段加密配置

```yaml
encryption:
  # 加密字段配置
  fields:
    # 全局加密字段列表
    encrypted_fields:
      - table: "user"
        field: "phone"
        algorithm: "sm4_gcm"
        
      - table: "user"
        field: "id_card"
        algorithm: "sm4_gcm"
        
      - table: "audit_log"
        field: "detail"
        algorithm: "sm4_cbc"
        
    # 敏感级别定义
    sensitivity_levels:
      - level: "high"
        algorithm: "sm4_gcm"
        requires_hsm: true
        
      - level: "medium"
        algorithm: "sm4_cbc"
        requires_kms: true
        
      - level: "low"
        algorithm: "sm4_cbc"
        requires_file: true
```

### 3.4 JWT 配置

```yaml
jwt:
  # JWT 签名算法
  algorithm: "SM2"
  # 示例: SM2 (国密), RS256 (RSA)
  
  # JWT 密钥
  signing_key_secret: "jwt-signing-key"
  
  # JWT 过期时间
  expiration: 7200  # 秒
  # 示例: 3600 (1小时), 7200 (2小时), 86400 (1天)
  
  # Refresh Token 过期时间
  refresh_expiration: 604800  # 秒 (7天)
  
  # Token 黑名单
  blacklist:
    enabled: true
    storage: "redis"
    # 示例: redis, memory
```

### 3.5 SQL注入防护配置

```yaml
sql_sandbox:
  # 启用状态
  enabled: true
  
  # 严格模式
  strict_mode: true
  # 示例: true (拒绝所有非参数化), false (允许白名单)
  
  # 支持的 SQL 方言
  dialects:
    - "postgresql"
    - "mysql"
    - "dameng"
    
  # 白名单表
  whitelist_tables:
    - "system_config"
    - "public_data"
```

### 3.6 WASM 沙箱配置

```yaml
wasm_sandbox:
  # WASM 运行时
  runtime: "wasmtime"
  # 示例: wasmtime, wasmer
  
  # 内存限制
  memory_limit: 10485760  # 10MB
  # 示例: 1MB-50MB
  
  # 执行超时
  execution_timeout: 5000  # ms
  # 示例: 1000-10000 ms
  
  # 允许的函数白名单
  allowed_functions:
    - "check_permission"
    - "filter_result"
    - "validate_input"
    
  # 禁止的系统调用
  blocked_syscalls:
    - "file_read"
    - "file_write"
    - "network_connect"
```

---

## 四、网关路由配置

### 4.1 API 网关配置

```yaml
gateway:
  # 网关名称
  name: "cgbase-gateway"
  
  # 监听地址
  listen:
    http: "0.0.0.0:80"
    https: "0.0.0.0:443"
    
  # SSL 配置
  ssl:
    cert_file: "/etc/cgbase/ssl/server.crt"
    key_file: "/etc/cgbase/ssl/server.key"
    
  # 路由配置
  routes:
    # Java 业务路由
    - path: "/api/v1/biz/**"
      backend: "java-biz"
      protocol: "grpc"
      # 示例: Java 业务 API
      
    # Python AI 路由
    - path: "/api/v1/ai/**"
      backend: "python-ai"
      protocol: "grpc"
      # 示例: AI 服务 API
      
    # Rust 核心路由
    - path: "/api/v1/core/**"
      backend: "rust-core"
      protocol: "cgso"
      # 示例: Rust 核心 API
      
    # TS 前端路由
    - path: "/api/v1/web/**"
      backend: "ts-web"
      protocol: "http"
      # 示例: BFF 聚合 API
```

### 4.2 限流配置

```yaml
rate_limit:
  # 全局限流
  global:
    # 算法
    algorithm: "token_bucket"
    # 示例: token_bucket, sliding_window
    
    # 每秒请求数
    rate: 10000
    # 示例: 1000-100000
    
    # 桶容量
    burst: 20000
    # 示例: 2x rate
    
  # 按维度限流
  dimensions:
    # 用户级
    user:
      rate: 100
      burst: 200
      # 示例: 单用户每秒 100 请求
      
    # IP 级
    ip:
      rate: 500
      burst: 1000
      # 示例: 单 IP 每秒 500 请求
      
    # API 级
    api:
      - path: "/api/v1/ai/chat"
        rate: 10
        burst: 20
        # 示例: AI 聊天接口限流
        
      - path: "/api/v1/data/query"
        rate: 50
        burst: 100
        # 示例: 数据查询接口限流
        
    # 租户级
    tenant:
      - tenant_id: "tenant-001"
        rate: 1000
        burst: 2000
        # 示例: 租户级限流配置
```

### 4.3 熔断配置

```yaml
circuit_breaker:
  # 状态机配置
  thresholds:
    # 失败阈值
    failure_threshold: 50
    # 示例: 50 次失败触发熔断
    
    # 失败率阈值
    failure_rate_threshold: 0.5
    # 示例: 50% 失败率触发熔断
    
    # 半开探测数量
    half_open_requests: 5
    # 示例: 5-20 次探测请求
    
    # 恢复时间
    recovery_timeout: 30000  # ms
    # 示例: 30 秒后尝试恢复
    
  # 熔断策略
  strategies:
    - service: "java-biz"
      failure_threshold: 30
      recovery_timeout: 20000
      
    - service: "python-ai"
      failure_threshold: 20
      recovery_timeout: 60000
      # 示例: AI 服务熔断配置
```

### 4.4 IP 黑白名单配置

```yaml
ip_filter:
  # 黑名单
  blacklist:
    enabled: true
    ips:
      - "192.168.100.0/24"
      - "10.0.0.100"
    # 示例: 禁止访问的 IP
      
  # 白名单
  whitelist:
    enabled: true
    ips:
      - "192.168.1.0/24"   # 内网
      - "10.0.1.0/24"      # VPN
    # 示例: 只允许白名单 IP 访问管理接口
    
  # 管理接口白名单
  admin_whitelist:
    ips:
      - "192.168.1.10"
      - "192.168.1.11"
```

---

## 五、物联网配置

### 5.1 MQTT Broker 配置

```yaml
mqtt:
  # Broker 类型
  broker_type: "emqx"
  # 示例: emqx, mosquitto, custom
  
  # 集群配置
  cluster:
    # 集群节点
    nodes:
      - "mqtt-node1.example.com:1883"
      - "mqtt-node2.example.com:1883"
      - "mqtt-node3.example.com:1883"
      
    # 负载均衡策略
    load_balance: "round_robin"
    # 示例: round_robin, least_connections
    
  # 连接配置
  connection:
    # 最大连接数
    max_connections: 1000000
    # 示例: 100000-1000000
    
    # 连接超时
    connect_timeout: 5000  # ms
    
    # Keep Alive
    keep_alive: 60  # 秒
    # 示例: 30-120 秒
    
  # MQTT 5.0 特性
  mqtt5:
    enabled: true
    shared_subscription: true
    topic_alias: true
    message_expiry: 3600  # 秒
    
  # Topic 权限配置
  acl:
    - client_id: "device-*"
      allow:
        - "pub: device/${client_id}/data"
        - "sub: device/${client_id}/command"
      # 示例: 设备只能发布订阅自己的 Topic
      
    - client_id: "platform-*"
      allow:
        - "pub: **"
        - "sub: **"
      # 示例: 平台服务全部权限
```

### 5.2 物联协议配置

```yaml
protocols:
  # Modbus 配置
  modbus:
    # TCP 配置
    tcp:
      enabled: true
      port: 502
      timeout: 5000  # ms
      
    # RTU 配置
    rtu:
      enabled: true
      baud_rate: 9600
      data_bits: 8
      stop_bits: 1
      parity: "none"
      # 示例: 串口参数
      
    # 数据点映射
    data_points:
      - register: 0
        name: "voltage"
        unit: "V"
        type: "float32"
        
      - register: 2
        name: "current"
        unit: "A"
        type: "float32"
        
  # DL/T 645 电能表配置
  dlt645:
    enabled: true
    baud_rate: 2400
    data_items:
      - code: "00FF00FF"
        name: "总电能"
        unit: "kWh"
        
      - code: "00FF01FF"
        name: "电压"
        unit: "V"
        
  # Cj/T 188 水热表配置
  cj188:
    enabled: true
    data_items:
      - code: "01"
        name: "累计流量"
        unit: "m³"
        
      - code: "02"
        name: "瞬时流量"
        unit: "m³/h"
        
  # GB/T 28181 视频配置
  gbt28181:
    enabled: true
    sip:
      domain: "example.com"
      sip_server: "sip.example.com:5060"
      sip_id: "34020000002000000001"
      # 示例: SIP 服务配置
```

### 5.3 时序写入配置

```yaml
timeseries_write:
  # 写入优化配置
  optimization:
    # 协程池大小
    worker_pool_size: 100
    # 示例: 50-500
    
    # 分组缓冲配置
    buffer:
      # 按设备分组
      group_by_device: true
      
      # 缓冲区大小
      max_size: 10000
      # 示例: 1000-100000
      
      # 超时时间
      timeout: 1000  # ms
      # 示例: 500-5000 ms
      
    # 批量写入阈值
    batch:
      size_threshold: 1000
      time_threshold: 1000  # ms
      
  # 目标数据库
  target: "tdengine"
```

### 5.4 设备物模型配置

```yaml
device_model:
  # 默认物模型模板
  templates:
    - name: "智能电表"
      properties:
        - name: "voltage"
          type: "float"
          unit: "V"
          access: "r"
          
        - name: "current"
          type: "float"
          unit: "A"
          access: "r"
          
        - name: "power"
          type: "float"
          unit: "kW"
          access: "r"
          
      events:
        - name: "overload_alarm"
          type: "alarm"
          params:
            - name: "value"
              type: "float"
              
      services:
        - name: "reset"
          input_data: []
          output_data:
            - name: "result"
              type: "string"
```

### 5.5 边缘 Agent 配置

```yaml
edge_agent:
  # Agent 版本
  version: "v1.0.0"
  
  # 云端通信配置
  cloud:
    # 连接方式
    connection: "mqtt"
    # 示例: mqtt, websocket
    
    # 云端地址
    endpoint: "mqtt.example.com:1883"
    
    # 客户端 ID
    client_id: "edge-${edge_id}"
    
    # 重连配置
    reconnect:
      interval: 5000  # ms
      max_attempts: 10
      
  # 本地配置
  local:
    # 数据缓存目录
    cache_dir: "/var/cgbase/edge/cache"
    
    # 日志目录
    log_dir: "/var/cgbase/edge/logs"
    
    # 最大缓存大小
    max_cache_size: 1073741824  # 1GB
    
  # 容器管理
  container:
    # Docker Socket
    docker_socket: "/var/run/docker.sock"
    
    # 预拉取镜像
    pre_pull_images:
      - "registry.example.com/cgbase/edge-app:v1.0.0"
```

---

## 六、AI 模型配置

### 6.1 GPU 资源配置

```yaml
gpu:
  # GPU 类型
  type: "nvidia"
  # 示例: nvidia, huawei_npu, amd
  
  # GPU 数量
  count: 4
  # 示例: 1-8
  
  # GPU 内存
  memory_per_gpu: 16384  # MB
  # 示例: 8192, 16384, 32768
  
  # Triton 配置
  triton:
    # 服务地址
    endpoint: "triton.example.com:8000"
    
    # 模型仓库
    model_repository: "/var/cgbase/models"
    
    # 并发配置
    max_batch_size: 32
    
    # 动态 batching
    dynamic_batching:
      enabled: true
      max_queue_delay: 100  # ms
```

### 6.2 大模型配置

```yaml
llm:
  # 默认模型
  default_model: "qwen-max"
  
  # 模型配置
  models:
    # Qwen 配置
    qwen:
      api_endpoint: "https://dashscope.aliyuncs.com/api/v1"
      api_key_secret: "qwen-api-key"
      models:
        - name: "qwen-max"
          max_tokens: 8192
          temperature: 0.7
          
        - name: "qwen-plus"
          max_tokens: 4096
          temperature: 0.7
          
    # DeepSeek 配置
    deepseek:
      api_endpoint: "https://api.deepseek.com/v1"
      api_key_secret: "deepseek-api-key"
      models:
        - name: "deepseek-chat"
          max_tokens: 4096
          
    # GLM 配置
    glm:
      api_endpoint: "https://open.bigmodel.cn/api/paas/v3"
      api_key_secret: "glm-api-key"
      models:
        - name: "glm-4"
          max_tokens: 8192
          
    # 本地模型配置
    local:
      enabled: true
      inference_engine: "vllm"
      # 示例: vllm, ollama, triton
      
      models:
        - name: "local-qwen-7b"
          model_path: "/var/cgbase/models/qwen-7b"
          gpu_memory_utilization: 0.8
```

### 6.3 RAG 配置

```yaml
rag:
  # 向量数据库
  vector_db:
    type: "milvus"
    # 示例: milvus, qdrant, pgvector
    
    endpoint: "milvus.example.com:19530"
    
    collection:
      name: "cgbase_docs"
      dimension: 1024
      
  # 知识图谱
  knowledge_graph:
    enabled: true
    neo4j:
      endpoint: "neo4j.example.com:7687"
      username: "neo4j"
      password_secret: "neo4j-password"
      
  # 文档处理
  document:
    # 分块策略
    chunk:
      size: 500
      overlap: 50
      
    # Embedding 模型
    embedding:
      model: "text-embedding-v2"
      dimension: 1024
      
  # 检索配置
  retrieval:
    # 混合检索权重
    weights:
      vector: 0.6
      knowledge_graph: 0.4
      
    # Top K
    top_k: 10
```

### 6.4 遥感模型配置

```yaml
remote_sensing:
  # 变化检测模型
  change_detection:
    model: "swin-transformer"
    model_path: "/var/cgbase/models/swin-change"
    
    # 检测类型
    detection_types:
      - "building"
      - "farmland"
      - "water"
      
    # 置信度阈值
    confidence_threshold: 0.8
    
  # SAM 模型
  sam:
    enabled: true
    model_path: "/var/cgbase/models/sam-vit-h"
    checkpoint: "sam_vit_h_4b8939.pth"
```

### 6.5 碳核算模型配置

```yaml
carbon:
  # 折标煤配置
  standard_coal:
    # 折标系数库
    factors_file: "/var/cgbase/data/coal_factors.yaml"
    
    # 能源类型映射
    energy_types:
      - code: "01"
        name: "原煤"
        factor: 0.7143
        
      - code: "02"
        name: "汽油"
        factor: 1.4714
        
  # 碳排放配置
  emission:
    # 因子库文件
    factors_file: "/var/cgbase/data/emission_factors.yaml"
    
    # 计算标准
    standards:
      - "GB/T_2589"
      - "ISO_14064"
      - "PAS_2050"
```

---

## 七、业务流程配置

### 7.1 流程引擎配置

```yaml
workflow:
  # 流程引擎类型
  engine: "flowable"
  # 示例: flowable, camunda
  
  # 数据库配置
  database:
    type: "postgresql"
    schema: "flowable"
    
  # 流程历史配置
  history:
    level: "full"
    # 示例: none, audit, full
    
    # 历史数据保留
    retention_days: 365
    
  # 流程仿真配置
  simulation:
    enabled: true
    max_steps: 100
```

### 7.2 规则引擎配置

```yaml
rules:
  # Drools 配置
  drools:
    # 规则文件目录
    rules_dir: "/var/cgbase/rules"
    
    # 规则扫描间隔
    scan_interval: 30000  # ms
    
    # 规则版本
    version_enabled: true
    
  # 预置规则集
  rule_sets:
    - name: "carbon_emission"
      file: "carbon_emission.drl"
      description: "碳排放核算规则"
      
    - name: "land_violation"
      file: "land_violation.drl"
      description: "耕地非农化判定规则"
```

### 7.3 自动化触发器配置

```yaml
triggers:
  # Cron 触发器
  cron:
    - name: "daily_report"
      expression: "0 0 8 * * ?"
      action: "generate_daily_report"
      # 示例: 每天 8:00 生成日报
      
    - name: "carbon_calculation"
      expression: "0 0 0 1 * ?"
      action: "monthly_carbon_calc"
      # 示例: 每月 1 日 0:00 碳核算
      
  # Webhook 触发器
  webhook:
    - name: "external_notify"
      endpoint: "/webhook/notify"
      secret: "webhook-secret"
      action: "process_notification"
      
  # CDC 触发器
  cdc:
    enabled: true
    tables:
      - table: "carbon_data"
        events: ["insert", "update"]
        action: "trigger_calculation"
```

### 7.4 权限配置

```yaml
permission:
  # RBAC 配置
  rbac:
    # 预置角色
    roles:
      - name: "admin"
        permissions: ["*"]
        description: "系统管理员"
        
      - name: "operator"
        permissions:
          - "data:read"
          - "data:write"
          - "workflow:execute"
        description: "业务操作员"
        
      - name: "viewer"
        permissions:
          - "data:read"
        description: "数据查看者"
        
  # ABAC 配置
  abac:
    # 环境属性规则
    environment_rules:
      - name: "internal_only"
        condition: "ip.in('192.168.0.0/16')"
        effect: "allow"
        
      - name: "work_hours"
        condition: "time.between('09:00', '18:00')"
        effect: "allow"
        
  # 数据权限配置
  data_permission:
    # 行级权限模板
    row_templates:
      - name: "department_data"
        condition: "department_id = ${user.department_id}"
        
      - name: "region_data"
        condition: "region_code = ${user.region_code}"
```

---

## 八、前端渲染配置

### 8.1 SSR 配置

```yaml
ssr:
  # Next.js 配置
  nextjs:
    # 运行模式
    mode: "production"
    
    # 端口
    port: 3000
    
    # 环境变量
    env:
      NEXT_PUBLIC_API_URL: "https://api.example.com"
      NEXT_PUBLIC_CDN_URL: "https://cdn.example.com"
      
  # 流式渲染配置
  streaming:
    enabled: true
    
    # Suspense 边界超时
    timeout: 10000  # ms
    
    # 骨架屏配置
    skeleton:
      enabled: true
      default_style: "pulse"
```

### 8.2 ISR 配置

```yaml
isr:
  # ISR 启用
  enabled: true
  
  # 静态页面配置
  pages:
    - path: "/guide/*"
      revalidate: 3600  # 秒
      # 示例: 办事指南，1 小时更新
      
    - path: "/policy/*"
      revalidate: 86400  # 秒
      # 示例: 政策法规，1 天更新
      
  # CDN 配置
  cdn:
    enabled: true
    provider: "aliyun"
    # 示例: aliyun, tencent, custom
    
    domain: "cdn.example.com"
```

### 8.3 协同设计器配置

```yaml
collaboration:
  # Yjs 配置
  yjs:
    # WebSocket 服务
    websocket:
      endpoint: "wss://collab.example.com"
      
    # 持久化配置
    persistence:
      enabled: true
      storage: "redis"
      
  # 协同房间配置
  rooms:
    max_users: 20
    # 示例: 单房间最大用户数
    
    persistence_days: 7
    # 示例: 房间数据保留天数
```

### 8.4 适老化配置

```yaml
accessibility:
  # 模式配置
  modes:
    # 大字版
    large_font:
      enabled: true
      font_scale: 1.5
      # 示例: 1.2-2.0
      
    # 语音朗读版
    voice:
      enabled: true
      tts_engine: "azure"
      # 示例: azure, aliyun, local
      
    # 高对比度版
    high_contrast:
      enabled: true
      
  # WCAG 合规级别
  wcag_level: "AA"
  # 示例: A, AA, AAA
```

---

## 九、运维监控配置

### 9.1 监控配置

```yaml
monitoring:
  # Prometheus 配置
  prometheus:
    endpoint: "prometheus.example.com:9090"
    
    # 指标采集间隔
    scrape_interval: 15  # 秒
    
    # 指标保留
    retention: "15d"
    
  # Grafana 配置
  grafana:
    endpoint: "grafana.example.com"
    
    # 预置仪表板
    dashboards:
      - name: "system-overview"
        file: "system-overview.json"
        
      - name: "api-performance"
        file: "api-performance.json"
        
      - name: "ai-model-metrics"
        file: "ai-model-metrics.json"
```

### 9.2 日志配置

```yaml
logging:
  # 日志级别
  level: "info"
  # 示例: debug, info, warn, error
  
  # 日志格式
  format: "json"
  # 示例: json, text
  
  # 日志输出
  outputs:
    - type: "file"
      path: "/var/log/cgbase/app.log"
      max_size: 104857600  # 100MB
      max_backups: 10
      max_age: 30  # 天
      
    - type: "elasticsearch"
      endpoint: "es.example.com:9200"
      index: "cgbase-logs"
      
  # 链式审计日志
  audit:
    enabled: true
    algorithm: "SM3"
    storage: "file"
    file: "/var/log/cgbase/audit.chain"
```

### 9.3 告警配置

```yaml
alerting:
  # Alertmanager 配置
  alertmanager:
    endpoint: "alertmanager.example.com:9093"
    
  # 告警规则
  rules:
    - name: "high_latency"
      condition: "latency > 500ms"
      severity: "warning"
      channels: ["email", "sms"]
      
    - name: "service_down"
      condition: "service_status == down"
      severity: "critical"
      channels: ["email", "sms", "wechat"]
      
  # 告警通道配置
  channels:
    email:
      smtp_host: "smtp.example.com"
      smtp_port: 465
      smtp_user: "alert@example.com"
      smtp_password_secret: "smtp-password"
      
    sms:
      gateway: "aliyun"
      sign_name: "CGBase告警"
      
    wechat:
      corp_id: "wx_corp_id"
      agent_id: "agent_id"
      secret: "wechat-secret"
```

### 9.4 通信配置

```yaml
notification:
  # 政务微信配置
  gov_wechat:
    enabled: true
    corp_id: "wx_corp_id"
    agent_id: "agent_id"
    secret: "wechat-secret"
    
  # 浙政钉配置
  zhezhengding:
    enabled: false
    app_key: "app_key"
    app_secret: "app_secret"
    
  # 粤政易配置
    enabled: false
    app_key: "app_key"
    app_secret: "app_secret"
    
  # 短信配置
  sms:
    enabled: true
    provider: "aliyun"
    # 示例: aliyun, tencent, huawei
    
    access_key_secret: "sms-access-key"
    sign_name: "CGBase"
    template_codes:
      - name: "alert"
        code: "SMS_001"
        
      - name: "notify"
        code: "SMS_002"
```

---

## 十、敏感词过滤配置

```yaml
sensitive_words:
  # 启用状态
  enabled: true
  
  # 过滤规则文件
  rules_file: "/var/cgbase/config/sensitive_words.txt"
  
  # 过滤策略
  strategy: "replace"
  # 示例: replace (替换为*), reject (拒绝), mask (遮盖)
  
  # Rust 过滤接口
  filter_endpoint: "rust-core:9092"
```

---

## 配置任务清单

### 部署前必配项（优先级 ★★★★★）

| 序号 | 配置项 | 配置文件 | 说明 |
|:---:|:---|:---|:---|
| 1 | 集群名称与节点数 | infra.yaml | 确定部署规模 |
| 2 | 数据库连接信息 | storage.yaml | PostgreSQL/信创数据库 |
| 3 | TDengine 连接信息 | storage.yaml | 时序数据库 |
| 4 | MinIO 连接信息 | storage.yaml | 文件存储 |
| 5 | Redis 连接信息 | storage.yaml | 缓存服务 |
| 6 | SM2 签名密钥 | security.yaml | 国密签名 |
| 7 | SM4 加密密钥 | security.yaml | 国密加密 |
| 8 | JWT 配置 | security.yaml | Token 签名 |
| 9 | 镜像仓库地址 | infra.yaml | 容器镜像 |
| 10 | 服务域名 | infra.yaml | 外部访问域名 |

### 部署时配置项（优先级 ★★★★）

| 序号 | 配置项 | 配置文件 | 说明 |
|:---:|:---|:---|:---|
| 11 | API 网关路由 | gateway.yaml | 路径映射 |
| 12 | 限流策略 | gateway.yaml | QPS 控制 |
| 13 | 熔断策略 | gateway.yaml | 服务保护 |
| 14 | MQTT Broker 配置 | iot.yaml | 设备接入 |
| 15 | 物联协议配置 | iot.yaml | Modbus/DL/T 645 等 |
| 16 | GPU 资源配置 | ai.yaml | AI 推理资源 |
| 17 | 大模型 API 配置 | ai.yaml | Qwen/DeepSeek/GLM |
| 18 | RAG 配置 | ai.yaml | 向量库/知识图谱 |
| 19 | 流程引擎配置 | biz.yaml | Flowable/Camunda |
| 20 | 监控告警配置 | ops.yaml | Prometheus/Grafana |

### 业务配置项（优先级 ★★★）

| 序号 | 配置项 | 配置文件 | 说明 |
|:---:|:---|:---|:---|
| 21 | 预置角色权限 | biz.yaml | RBAC 角色 |
| 22 | 行级权限模板 | biz.yaml | 数据过滤规则 |
| 23 | Drools 规则文件 | biz.yaml | 业务规则 |
| 24 | Cron 触发器 | biz.yaml | 定时任务 |
| 25 | ISR 页面配置 | frontend.yaml | 静态页面 |
| 26 | 适老化模式 | frontend.yaml | 无障碍配置 |
| 27 | 遥感模型路径 | ai.yaml | 变化检测模型 |
| 28 | 碳核算因子库 | ai.yaml | 排放因子 |
| 29 | 通信通道配置 | ops.yaml | 短信/邮件/IM |
| 30 | 敏感词规则 | ops.yaml | 内容过滤 |

---

## 配置验证任务

- [ ] **CFG-001** 验证数据库连接
  - 测试 PostgreSQL/信创数据库连接
  - 测试 TDengine 连接
  - 测试 Redis 连接
  - 测试 MinIO 连接

- [ ] **CFG-002** 验证国密算法
  - 测试 SM2 签名/验签
  - 测试 SM3 哈希计算
  - 测试 SM4 加密/解密
  - 测试字段级加密

- [ ] **CFG-003** 验证 JWT 认证
  - 测试 Token 生成
  - 测试 Token 验证
  - 测试 Token 刷新
  - 测试黑名单机制

- [ ] **CFG-004** 验证网关路由
  - 测试 Java 路由
  - 测试 Python 路由
  - 测试 Rust 路由
  - 测试 TS 路由

- [ ] **CFG-005** 验证限流熔断
  - 测试令牌桶限流
  - 测试滑动窗口限流
  - 测试熔断触发
  - 测试熔断恢复

- [ ] **CFG-006** 验证 MQTT 连接
  - 测试 MQTT Broker 连接
  - 测试 Topic 权限
  - 测试消息发布订阅
  - 测试集群同步

- [ ] **CFG-007** 验证物联协议
  - 测试 Modbus TCP/RTU
  - 测试 DL/T 645
  - 测试 Cj/T 188
  - 测试 GB/T 28181

- [ ] **CFG-008** 验证 AI 模型
  - 测试 Triton 服务
  - 测试大模型 API
  - 测试向量检索
  - 测试知识图谱

- [ ] **CFG-009** 验证流程引擎
  - 测试流程启动
  - 测试流程审批
  - 测试流程仿真
  - 测试热升级

- [ ] **CFG-010** 验证监控告警
  - 测试 Prometheus 采集
  - 测试 Grafana 仪表板
  - 测试告警触发
  - 测试告警通道

---

## 配置文件模板目录结构

```
config/
├── infra.yaml              # 基础设施配置
├── storage.yaml            # 数据存储配置
├── security.yaml           # 安全密钥配置
├── gateway.yaml            # 网关路由配置
├── iot.yaml                # 物联网配置
├── ai.yaml                 # AI 模型配置
├── biz.yaml                # 业务流程配置
├── frontend.yaml           # 前端渲染配置
├── ops.yaml                # 运维监控配置
├── sensitive_words.txt     # 敏感词规则
├── rules/
│   ├── carbon_emission.drl # 碳排放规则
│   └── land_violation.drl  # 土地违规规则
├── data/
│   ├── coal_factors.yaml   # 折标系数
│   └ emission_factors.yaml # 排放因子
├── ssl/
│   ├── server.crt          # SSL 证书
│   └ server.key            # SSL 密钥
└── keys/
    ├── sm2_private.key     # SM2 私钥
    ├── sm2_public.key      # SM2 公钥
    └ jwt_signing.key       # JWT 签名密钥
```

---

## 注意事项

1. **密钥安全**：所有密钥类配置建议使用 Kubernetes Secret 存储，不要直接写入配置文件
2. **信创适配**：信创环境需替换 PostgreSQL 为达梦/人大金仓，替换 OpenSSL 为国密算法
3. **GPU 配置**：AI 服务需要 GPU 资源，信创环境需适配华为 NPU 或其他国产 GPU
4. **域名证书**：外部访问域名需要 SSL 证书，建议使用通配符证书
5. **监控告警**：生产环境必须配置完整的监控告警体系
6. **日志审计**：审计日志使用 SM3 链式哈希，需定期归档验证