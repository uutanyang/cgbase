#!/bin/bash
# CGBase 生产环境启动脚本

set -e

echo "========================================"
echo "  CGBase Production Environment"
echo "========================================"

# 检查环境变量文件
check_env() {
    if [ ! -f .env.prod ]; then
        echo "Error: .env.prod file not found"
        echo "Please create .env.prod with production secrets"
        exit 1
    fi
    
    # 加载环境变量
    export $(cat .env.prod | grep -v '^#' | xargs)
}

# 检查 GPU
check_gpu() {
    if ! docker info | grep -q "Runtimes: nvidia"; then
        echo "Warning: NVIDIA runtime not detected"
        echo "GPU services may not work correctly"
    fi
}

# 验证服务健康
verify_health() {
    SERVICE=$1
    URL=$2
    MAX_RETRIES=${3:-30}
    
    echo "Verifying $SERVICE..."
    RETRIES=0
    
    while [ $RETRIES -lt $MAX_RETRIES ]; do
        if curl -sf $URL > /dev/null 2>&1; then
            echo "$SERVICE is healthy"
            return 0
        fi
        RETRIES=$((RETRIES + 1))
        sleep 5
    done
    
    echo "Error: $SERVICE failed health check after $MAX_RETRIES retries"
    return 1
}

# 启动生产服务
start_production() {
    echo "Starting production services..."
    
    # 数据库集群
    echo "Starting database cluster..."
    docker-compose -f docker-compose.prod.yml up -d \
        postgres-primary \
        redis-master \
        tdengine \
        zookeeper \
        kafka
    
    sleep 20
    verify_health "postgres-primary" "http://localhost:5432" 30
    
    # 向量数据库
    echo "Starting vector database..."
    docker-compose -f docker-compose.prod.yml up -d \
        milvus-etcd \
        milvus-minio \
        milvus
    
    sleep 30
    verify_health "milvus" "http://localhost:9091/healthz" 20
    
    # 知识图谱
    echo "Starting Neo4j..."
    docker-compose -f docker-compose.prod.yml up -d neo4j
    
    sleep 30
    verify_health "neo4j" "http://localhost:7474" 20
    
    # Triton GPU
    echo "Starting Triton..."
    docker-compose -f docker-compose.prod.yml up -d triton
    
    sleep 30
    verify_health "triton" "http://localhost:8000/v2/health/live" 20
    
    # 应用服务
    echo "Starting application services..."
    docker-compose -f docker-compose.prod.yml up -d \
        python-ai \
        java-biz \
        go-gateway \
        rust-core \
        ts-web
    
    sleep 30
    verify_health "python-ai" "http://localhost:8001/health" 20
    verify_health "java-biz" "http://localhost:8080/actuator/health" 20
    verify_health "go-gateway" "http://localhost:9000/health" 20
    
    # 监控
    echo "Starting monitoring..."
    docker-compose -f docker-compose.prod.yml up -d \
        prometheus \
        grafana \
        loki \
        promtail
    
    echo "========================================"
    echo "Production environment is ready"
    echo "========================================"
}

# 停止生产服务
stop_production() {
    echo "Stopping production services..."
    docker-compose -f docker-compose.prod.yml down
    echo "Production services stopped"
}

# 扩缩容
scale_service() {
    SERVICE=$1
    REPLICAS=$2
    
    if [ -z "$SERVICE" ] || [ -z "$REPLICAS" ]; then
        echo "Usage: $0 scale <service> <replicas>"
        exit 1
    fi
    
    echo "Scaling $SERVICE to $REPLICAS replicas..."
    docker-compose -f docker-compose.prod.yml up -d --scale $SERVICE=$REPLICAS $SERVICE
}

# 更新服务 (零停机)
update_service() {
    SERVICE=$1
    
    if [ -z "$SERVICE" ]; then
        echo "Usage: $0 update <service>"
        exit 1
    fi
    
    echo "Updating $SERVICE (zero downtime)..."
    
    # 构建新镜像
    docker-compose -f docker-compose.prod.yml build $SERVICE
    
    # 滚动更新
    docker-compose -f docker-compose.prod.yml up -d --no-deps --build $SERVICE
    
    # 验证健康
    sleep 10
    verify_health $SERVICE "http://localhost:${SERVICE_PORT}/health" 20
    
    echo "$SERVICE updated successfully"
}

# 主函数
main() {
    COMMAND=$1
    
    case $COMMAND in
        start)
            check_env
            check_gpu
            start_production
            ;;
        stop)
            stop_production
            ;;
        restart)
            stop_production
            $0 start
            ;;
        scale)
            check_env
            scale_service $2 $3
            ;;
        update)
            check_env
            update_service $2
            ;;
        status)
            docker-compose -f docker-compose.prod.yml ps
            ;;
        logs)
            docker-compose -f docker-compose.prod.yml logs -f $2
            ;;
        *)
            echo "Usage: $0 {start|stop|restart|scale|update|status|logs}"
            exit 1
            ;;
    esac
}

main $@