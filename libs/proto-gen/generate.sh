#!/bin/bash
# CGBase Protobuf 代码生成脚本
# 自动生成各语言的 Protobuf 代码

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$(dirname "$SCRIPT_DIR")")"
PROTO_DIR="$PROJECT_ROOT/proto"
OUTPUT_DIR="$PROJECT_ROOT/libs/proto-gen"

echo "========================================"
echo "  CGBase Protobuf Code Generator"
echo "========================================"

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m'

# 检查 protoc
check_protoc() {
    if ! command -v protoc &> /dev/null; then
        echo -e "${RED}Error: protoc is not installed${NC}"
        echo "Install protoc:"
        echo "  macOS: brew install protobuf"
        echo "  Linux: apt install protobuf-compiler"
        exit 1
    fi
    
    echo -e "${GREEN}protoc version: $(protoc --version)${NC}"
}

# 检查语言插件
check_plugins() {
    # Rust
    if ! command -v protoc-gen-rust &> /dev/null; then
        echo -e "${YELLOW}Installing protoc-gen-rust...${NC}"
        cargo install protobuf-codegen || true
    fi
    
    # Python
    if ! python3 -c "import grpc_tools.protoc" 2>/dev/null; then
        echo -e "${YELLOW}Installing Python grpcio-tools...${NC}"
        pip install grpcio-tools
    fi
    
    # Go
    if ! command -v protoc-gen-go &> /dev/null; then
        echo -e "${YELLOW}Installing protoc-gen-go...${NC}"
        go install google.golang.org/protobuf/cmd/protoc-gen-go@latest
        go install google.golang.org/grpc/cmd/protoc-gen-go-grpc@latest
    fi
    
    # Java - 使用 gradle 提供的插件
    echo -e "${GREEN}Java plugin available via gradle${NC}"
}

# 创建输出目录
create_output_dirs() {
    mkdir -p "$OUTPUT_DIR/rust"
    mkdir -p "$OUTPUT_DIR/python"
    mkdir -p "$OUTPUT_DIR/go"
    mkdir -p "$OUTPUT_DIR/java"
    mkdir -p "$OUTPUT_DIR/ts"
}

# 生成 Rust 代码
generate_rust() {
    echo -e "${YELLOW}Generating Rust protobuf code...${NC}"
    
    for proto_file in "$PROTO_DIR"/rust-java/*.proto "$PROTO_DIR"/rust-python/*.proto "$PROTO_DIR"/rust-ts/*.proto; do
        if [ -f "$proto_file" ]; then
            protoc \
                --rust_out="$OUTPUT_DIR/rust" \
                --grpc_out="$OUTPUT_DIR/rust" \
                -I"$PROTO_DIR" \
                "$proto_file"
            echo -e "${GREEN}Generated: $(basename $proto_file)${NC}"
        fi
    done
}

# 生成 Python 代码
generate_python() {
    echo -e "${YELLOW}Generating Python protobuf code...${NC}"
    
    for proto_file in "$PROTO_DIR"/rust-python/*.proto "$PROTO_DIR"/go-python/*.proto; do
        if [ -f "$proto_file" ]; then
            python3 -m grpc_tools.protoc \
                -I"$PROTO_DIR" \
                --python_out="$OUTPUT_DIR/python" \
                --grpc_python_out="$OUTPUT_DIR/python" \
                "$proto_file"
            echo -e "${GREEN}Generated: $(basename $proto_file)${NC}"
        fi
    done
    
    # 创建 __init__.py
    touch "$OUTPUT_DIR/python/__init__.py"
}

# 生成 Go 代码
generate_go() {
    echo -e "${YELLOW}Generating Go protobuf code...${NC}"
    
    for proto_file in "$PROTO_DIR"/go-java/*.proto "$PROTO_DIR"/go-python/*.proto; do
        if [ -f "$proto_file" ]; then
            protoc \
                --go_out="$OUTPUT_DIR/go" \
                --go_opt=paths=source_relative \
                --go-grpc_out="$OUTPUT_DIR/go" \
                --go-grpc_opt=paths=source_relative \
                -I"$PROTO_DIR" \
                "$proto_file"
            echo -e "${GREEN}Generated: $(basename $proto_file)${NC}"
        fi
    done
}

# 生成 Java 代码
generate_java() {
    echo -e "${YELLOW}Generating Java protobuf code...${NC}"
    
    for proto_file in "$PROTO_DIR"/rust-java/*.proto "$PROTO_DIR"/go-java/*.proto; do
        if [ -f "$proto_file" ]; then
            protoc \
                --java_out="$OUTPUT_DIR/java" \
                --grpc_java_out="$OUTPUT_DIR/java" \
                -I"$PROTO_DIR" \
                "$proto_file"
            echo -e "${GREEN}Generated: $(basename $proto_file)${NC}"
        fi
    done
}

# 生成 TypeScript 代码
generate_ts() {
    echo -e "${YELLOW}Generating TypeScript protobuf code...${NC}"
    
    # 检查 ts-proto 插件
    if ! command -v protoc-gen-ts &> /dev/null; then
        echo -e "${YELLOW}Installing protoc-gen-ts...${NC}"
        npm install -g ts-proto
    fi
    
    for proto_file in "$PROTO_DIR"/rust-ts/*.proto; do
        if [ -f "$proto_file" ]; then
            protoc \
                --plugin=protoc-gen-ts \
                --ts_out="$OUTPUT_DIR/ts" \
                -I"$PROTO_DIR" \
                "$proto_file"
            echo -e "${GREEN}Generated: $(basename $proto_file)${NC}"
        fi
    done
}

# 生成所有
generate_all() {
    create_output_dirs
    generate_rust
    generate_python
    generate_go
    generate_java
    generate_ts
    
    echo ""
    echo "========================================"
    echo -e "${GREEN}All protobuf code generated successfully${NC}"
    echo "========================================"
    echo "Output directory: $OUTPUT_DIR"
}

# 主函数
main() {
    COMMAND=$1
    
    check_protoc
    
    case $COMMAND in
        all)
            check_plugins
            generate_all
            ;;
        rust)
            generate_rust
            ;;
        python)
            generate_python
            ;;
        go)
            generate_go
            ;;
        java)
            generate_java
            ;;
        ts)
            generate_ts
            ;;
        clean)
            rm -rf "$OUTPUT_DIR"
            echo -e "${GREEN}Output directory cleaned${NC}"
            ;;
        *)
            echo "Usage: $0 {all|rust|python|go|java|ts|clean}"
            echo ""
            echo "Commands:"
            echo "  all     - Generate all language bindings"
            echo "  rust    - Generate Rust code"
            echo "  python  - Generate Python code"
            echo "  go      - Generate Go code"
            echo "  java    - Generate Java code"
            echo "  ts      - Generate TypeScript code"
            echo "  clean   - Clean output directory"
            exit 1
            ;;
    esac
}

main $@