#!/bin/bash
# CGBase 开发环境启动脚本

set -e

echo "========================================"
echo "  CGBase Development Environment"
echo "========================================"

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 检查 Docker
check_docker() {
    if ! command -v docker &> /dev/null; then
        echo -e "${RED}Error: Docker is not installed${NC}"
        exit 1
    fi
    
    if ! docker info &> /dev/null; then
        echo -e "${RED}Error: Docker is not running${NC}"
        exit 1
    fi
}

# 检查 Docker Compose
check_docker_compose() {
    if ! command -v docker-compose &> /dev/null && ! docker compose version &> /dev/null; then
        echo -e "${RED}Error: Docker Compose is not installed${NC}"
        exit 1
    fi
}

# 创建环境文件
create_env_file() {
    if [ ! -f .env ]; then
        echo -e "${YELLOW}Creating .env file...${NC}"
        cat > .env << EOF
# CGBase Environment Variables
# Generated on $(date)

# Database
POSTGRES_USER=cgbase
POSTGRES_PASSWORD=cgbase_password
POSTGRES_DB=cgbase

# Redis
REDIS_PASSWORD=redis_password

# Milvus
MINIO_ACCESS_KEY=minioadmin
MINIO_SECRET_KEY=minioadmin

# Neo4j
NEO4J_PASSWORD=neo4j_password

# Grafana
GRAFANA_ADMIN_USER=admin
GRAFANA_ADMIN_PASSWORD=grafana_admin

# AI Services
CGBASE_AI_PORT=8001
NVIDIA_VISIBLE_DEVICES=all
CUDA_VISIBLE_DEVICES=0

# Java
SERVER_PORT=8080

# Go Gateway
GATEWAY_PORT=9000
EOF
        echo -e "${GREEN}.env file created${NC}"
    fi
}

# 启动基础服务
start_basic_services() {
    echo -e "${YELLOW}Starting basic services (database, cache)...${NC}"
    
    # 使用最小化配置启动，避免镜像拉取超时
    docker-compose -f docker-compose.minimal.yml up -d
    
    echo -e "${YELLOW}Waiting for services to be ready...${NC}"
    sleep 5
    
    # 检查 PostgreSQL
    until docker-compose -f docker-compose.minimal.yml exec -T postgres pg_isready -U postgres; do
        echo -e "${YELLOW}Waiting for PostgreSQL...${NC}"
        sleep 2
    done
    echo -e "${GREEN}PostgreSQL is ready${NC}"
    
    # 检查 Redis
    until docker-compose -f docker-compose.minimal.yml exec -T redis redis-cli ping | grep PONG; do
        echo -e "${YELLOW}Waiting for Redis...${NC}"
        sleep 2
    done
    echo -e "${GREEN}Redis is ready${NC}"
}

# 启动向量数据库
start_vector_db() {
    echo -e "${YELLOW}Starting vector database (Milvus)...${NC}"
    
    # Milvus 需要较长时间拉取，先检查镜像是否存在
    if ! docker images | grep -q milvusdb/milvus; then
        echo -e "${YELLOW}Pulling Milvus images (may take a while)...${NC}"
        echo -e "${YELLOW}Tip: Use 'docker pull' manually if timeout${NC}"
    fi
    
    docker-compose up -d \
        milvus-etcd \
        milvus-minio \
        milvus-standalone
    
    sleep 15
    until docker-compose exec -T milvus-standalone curl -s http://localhost:9091/healthz | grep -q OK; do
        echo -e "${YELLOW}Waiting for Milvus...${NC}"
        sleep 3
    done
    echo -e "${GREEN}Milvus is ready${NC}"
}

# 启动图数据库
start_graph_db() {
    echo -e "${YELLOW}Starting graph database (Neo4j)...${NC}"
    
    docker-compose up -d neo4j
    
    sleep 15
    until curl -s http://localhost:7474 | grep -q neo4j; do
        echo -e "${YELLOW}Waiting for Neo4j...${NC}"
        sleep 3
    done
    echo -e "${GREEN}Neo4j is ready${NC}"
}

# 启动监控
start_monitoring() {
    echo -e "${YELLOW}Starting monitoring (Prometheus, Grafana)...${NC}"
    
    docker-compose up -d prometheus grafana
    
    echo -e "${GREEN}Monitoring services started${NC}"
    echo -e "  Prometheus: http://localhost:9090"
    echo -e "  Grafana:    http://localhost:3000 (admin/admin123)"
}

# 启动 Triton (GPU)
start_triton() {
    if docker info | grep -q "Runtimes: nvidia"; then
        echo -e "${YELLOW}Starting Triton Inference Server (GPU)...${NC}"
        docker-compose --profile gpu up -d triton
        echo -e "${GREEN}Triton started${NC}"
    else
        echo -e "${YELLOW}NVIDIA runtime not available, skipping Triton${NC}"
    fi
}

# 启动应用服务
start_app_services() {
    echo -e "${YELLOW}Starting application services...${NC}"
    
    docker-compose -f docker-compose.minimal.yml up -d python-ai
    
    sleep 10
    until curl -s http://localhost:8001/health | grep -q healthy; do
        echo -e "${YELLOW}Waiting for Python AI Engine...${NC}"
        sleep 3
    done
    echo -e "${GREEN}Python AI Engine is ready${NC}"
    
    echo -e "${GREEN}API Documentation:${NC}"
    echo -e "  Swagger: http://localhost:8001/docs"
    echo -e "  ReDoc:   http://localhost:8001/redoc"
}

# 启动完整服务
start_full_services() {
    echo -e "${YELLOW}Starting full stack services...${NC}"
    echo -e "${YELLOW}Note: Some images may timeout, pull manually if needed${NC}"
    
    # 先启动核心服务
    docker-compose -f docker-compose.minimal.yml up -d
    
    # 等待核心服务就绪
    sleep 10
    
    # 尝试启动额外服务
    docker-compose --profile full up -d \
        neo4j \
        prometheus \
        grafana || echo -e "${YELLOW}Some services may have failed to start${NC}"
    
    echo -e "${GREEN}Full services started (check status for availability)${NC}"
}

# 显示状态
show_status() {
    echo ""
    echo "========================================"
    echo -e "${GREEN}  CGBase Services Status${NC}"
    echo "========================================"
    
    docker-compose -f docker-compose.minimal.yml ps
    
    echo ""
    echo "========================================"
    echo -e "${GREEN}  Service URLs${NC}"
    echo "========================================"
    echo -e "  Python AI:    http://localhost:8001"
    echo -e "  PostgreSQL:   localhost:5432"
    echo -e "  Redis:        localhost:6379"
    echo -e "  Grafana:      http://localhost:3000 (if started)"
    echo "========================================"
}

# 停止服务
stop_services() {
    echo -e "${YELLOW}Stopping all services...${NC}"
    docker-compose -f docker-compose.minimal.yml down
    docker-compose --profile gpu --profile full --profile timeseries down
    echo -e "${GREEN}All services stopped${NC}"
}

# 清理数据
clean_data() {
    echo -e "${RED}Warning: This will remove all data volumes!${NC}"
    read -p "Are you sure? (y/N) " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        docker-compose -f docker-compose.minimal.yml down -v
        docker-compose --profile gpu --profile full --profile timeseries down -v
        echo -e "${GREEN}All data cleaned${NC}"
    else
        echo -e "${YELLOW}Cancelled${NC}"
    fi
}

# 查看日志
view_logs() {
    SERVICE=$1
    if [ -z "$SERVICE" ]; then
        docker-compose -f docker-compose.minimal.yml logs -f
    else
        docker-compose -f docker-compose.minimal.yml logs -f $SERVICE
    fi
}

# 主函数
main() {
    COMMAND=$1
    
    check_docker
    check_docker_compose
    create_env_file
    
    case $COMMAND in
        start)
            start_basic_services
            start_vector_db
            start_graph_db
            start_monitoring
            start_triton
            start_app_services
            show_status
            ;;
        start-full)
            start_basic_services
            start_vector_db
            start_graph_db
            start_monitoring
            start_triton
            start_app_services
            start_full_services
            show_status
            ;;
        stop)
            stop_services
            ;;
        restart)
            stop_services
            $0 start
            ;;
        clean)
            clean_data
            ;;
        logs)
            view_logs $2
            ;;
        status)
            show_status
            ;;
        *)
            echo "Usage: $0 {start|start-full|stop|restart|clean|logs [service]|status}"
            echo ""
            echo "Commands:"
            echo "  start       - Start basic services (database, cache, AI)"
            echo "  start-full  - Start all services including Java, Go, Rust, TS"
            echo "  stop        - Stop all services"
            echo "  restart     - Restart all services"
            echo "  clean       - Remove all data volumes"
            echo "  logs        - View logs (optional: specify service name)"
            echo "  status      - Show service status"
            exit 1
            ;;
    esac
}

main $@