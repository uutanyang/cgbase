#!/bin/bash
# CGBase 完整构建脚本

set -e

VERSION=${1:-"0.1.0"}
REGISTRY=${2:-"registry.cgbase.com"}

echo "========================================"
echo "  CGBase Build Script"
echo "  Version: $VERSION"
echo "  Registry: $REGISTRY"
echo "========================================"

# 构建所有镜像
build_all() {
    echo "Building all images..."
    
    # Rust Core
    echo "Building Rust Core..."
    docker build \
        -f infra/docker/Dockerfile.rust \
        -t $REGISTRY/cgbase-rust:$VERSION \
        -t $REGISTRY/cgbase-rust:latest \
        --target runtime \
        .
    
    # Python AI
    echo "Building Python AI..."
    docker build \
        -f infra/docker/Dockerfile.python \
        -t $REGISTRY/cgbase-python-ai:$VERSION \
        -t $REGISTRY/cgbase-python-ai:latest \
        --target runtime-cpu \
        .
    
    # Python AI GPU
    echo "Building Python AI (GPU)..."
    docker build \
        -f infra/docker/Dockerfile.python \
        -t $REGISTRY/cgbase-python-ai:$VERSION-gpu \
        -t $REGISTRY/cgbase-python-ai:latest-gpu \
        --target runtime-gpu \
        .
    
    # Java Biz
    echo "Building Java Biz..."
    docker build \
        -f infra/docker/Dockerfile.java \
        -t $REGISTRY/cgbase-java-biz:$VERSION \
        -t $REGISTRY/cgbase-java-biz:latest \
        --target runtime \
        .
    
    # Java Biz (信创)
    echo "Building Java Biz (Xinchuang)..."
    docker build \
        -f infra/docker/Dockerfile.java \
        -t $REGISTRY/cgbase-java-biz:$VERSION-xinchuang \
        --target runtime-xinchuang \
        .
    
    # Go Gateway
    echo "Building Go Gateway..."
    docker build \
        -f infra/docker/Dockerfile.go \
        -t $REGISTRY/cgbase-go-gateway:$VERSION \
        -t $REGISTRY/cgbase-go-gateway:latest \
        --target gateway \
        .
    
    # Go MQTT Broker
    echo "Building Go MQTT Broker..."
    docker build \
        -f infra/docker/Dockerfile.go \
        -t $REGISTRY/cgbase-mqtt-broker:$VERSION \
        --target mqtt-broker \
        .
    
    # TS Web
    echo "Building TypeScript Web..."
    docker build \
        -f infra/docker/Dockerfile.ts \
        -t $REGISTRY/cgbase-ts-web:$VERSION \
        -t $REGISTRY/cgbase-ts-web:latest \
        --target web-runtime \
        .
    
    # Triton
    echo "Building Triton..."
    docker build \
        -f infra/docker/Dockerfile.triton \
        -t $REGISTRY/cgbase-triton:$VERSION \
        .
    
    echo "All images built successfully"
}

# 推送镜像
push_all() {
    echo "Pushing all images to registry..."
    
    docker push $REGISTRY/cgbase-rust:$VERSION
    docker push $REGISTRY/cgbase-rust:latest
    
    docker push $REGISTRY/cgbase-python-ai:$VERSION
    docker push $REGISTRY/cgbase-python-ai:latest
    docker push $REGISTRY/cgbase-python-ai:$VERSION-gpu
    docker push $REGISTRY/cgbase-python-ai:latest-gpu
    
    docker push $REGISTRY/cgbase-java-biz:$VERSION
    docker push $REGISTRY/cgbase-java-biz:latest
    docker push $REGISTRY/cgbase-java-biz:$VERSION-xinchuang
    
    docker push $REGISTRY/cgbase-go-gateway:$VERSION
    docker push $REGISTRY/cgbase-go-gateway:latest
    docker push $REGISTRY/cgbase-mqtt-broker:$VERSION
    
    docker push $REGISTRY/cgbase-ts-web:$VERSION
    docker push $REGISTRY/cgbase-ts-web:latest
    
    docker push $REGISTRY/cgbase-triton:$VERSION
    
    echo "All images pushed successfully"
}

# 构建特定服务
build_service() {
    SERVICE=$1
    
    case $SERVICE in
        rust)
            docker build -f infra/docker/Dockerfile.rust -t $REGISTRY/cgbase-rust:$VERSION .
            ;;
        python)
            docker build -f infra/docker/Dockerfile.python -t $REGISTRY/cgbase-python-ai:$VERSION .
            ;;
        python-gpu)
            docker build -f infra/docker/Dockerfile.python --target runtime-gpu -t $REGISTRY/cgbase-python-ai:$VERSION-gpu .
            ;;
        java)
            docker build -f infra/docker/Dockerfile.java -t $REGISTRY/cgbase-java-biz:$VERSION .
            ;;
        go)
            docker build -f infra/docker/Dockerfile.go -t $REGISTRY/cgbase-go-gateway:$VERSION .
            ;;
        ts)
            docker build -f infra/docker/Dockerfile.ts -t $REGISTRY/cgbase-ts-web:$VERSION .
            ;;
        triton)
            docker build -f infra/docker/Dockerfile.triton -t $REGISTRY/cgbase-triton:$VERSION .
            ;;
        *)
            echo "Unknown service: $SERVICE"
            echo "Available: rust, python, python-gpu, java, go, ts, triton"
            exit 1
            ;;
    esac
}

# 清理旧镜像
clean_old() {
    echo "Cleaning old images..."
    docker image prune -f --filter "until=24h"
    echo "Old images cleaned"
}

# 主函数
main() {
    COMMAND=$1
    
    case $COMMAND in
        all)
            build_all
            ;;
        push)
            push_all
            ;;
        build)
            build_all
            push_all
            ;;
        service)
            build_service $2
            ;;
        clean)
            clean_old
            ;;
        *)
            echo "Usage: $0 {all|push|build|service <name>|clean}"
            echo ""
            echo "Commands:"
            echo "  all          - Build all images"
            echo "  push         - Push all images to registry"
            echo "  build        - Build and push all images"
            echo "  service      - Build specific service"
            echo "  clean        - Clean old images"
            exit 1
            ;;
    esac
}

main $@