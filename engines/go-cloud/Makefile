.PHONY: all build clean test lint fmt run help

# 变量定义
APP_NAME := go-cloud
VERSION := 1.0.0
BUILD_TIME := $(shell date -u '+%Y-%m-%d_%H:%M:%S')
GIT_COMMIT := $(shell git rev-parse --short HEAD 2>/dev/null || echo "unknown")
GO_VERSION := $(shell go version | awk '{print $$3}')

# 构建目录
BUILD_DIR := ./bin
CMD_DIR := ./cmd

# 编译参数
LDFLAGS := -ldflags "-s -w -X main.Version=$(VERSION) -X main.BuildTime=$(BUILD_TIME) -X main.GitCommit=$(GIT_COMMIT)"

# 默认目标
all: lint test build

## build: 构建所有二进制文件
build:
	@echo ">>> 构建所有服务..."
	@mkdir -p $(BUILD_DIR)
	@cd $(CMD_DIR)/gateway && go build $(LDFLAGS) -o $(BUILD_DIR)/gateway .
	@cd $(CMD_DIR)/mqtt-broker && go build $(LDFLAGS) -o $(BUILD_DIR)/mqtt-broker .
	@cd $(CMD_DIR)/edge-agent && go build $(LDFLAGS) -o $(BUILD_DIR)/edge-agent .
	@echo ">>> 构建完成: $(BUILD_DIR)"

## build-gateway: 构建网关服务
build-gateway:
	@echo ">>> 构建网关..."
	@mkdir -p $(BUILD_DIR)
	@cd $(CMD_DIR)/gateway && go build $(LDFLAGS) -o $(BUILD_DIR)/gateway .
	@echo ">>> 网关构建完成: $(BUILD_DIR)/gateway"

## build-mqtt: 构建MQTT Broker
build-mqtt:
	@echo ">>> 构建 MQTT Broker..."
	@mkdir -p $(BUILD_DIR)
	@cd $(CMD_DIR)/mqtt-broker && go build $(LDFLAGS) -o $(BUILD_DIR)/mqtt-broker .
	@echo ">>> MQTT Broker 构建完成: $(BUILD_DIR)/mqtt-broker"

## build-edge: 构建边缘Agent（轻量化）
build-edge:
	@echo ">>> 构建边缘 Agent..."
	@mkdir -p $(BUILD_DIR)
	@cd $(CMD_DIR)/edge-agent && go build $(LDFLAGS) -o $(BUILD_DIR)/edge-agent .
	@ls -lh $(BUILD_DIR)/edge-agent
	@echo ">>> 边缘 Agent 构建完成"

## build-edge-arm: 构建ARM架构边缘Agent
build-edge-arm:
	@echo ">>> 构建 ARM 边缘 Agent..."
	@mkdir -p $(BUILD_DIR)
	@cd $(CMD_DIR)/edge-agent && GOOS=linux GOARCH=arm64 go build $(LDFLAGS) -o $(BUILD_DIR)/edge-agent-arm64 .
	@ls -lh $(BUILD_DIR)/edge-agent-arm64
	@echo ">>> ARM 边缘 Agent 构建完成"

## clean: 清理构建产物
clean:
	@echo ">>> 清理构建产物..."
	@rm -rf $(BUILD_DIR)
	@rm -f coverage.txt coverage.html
	@echo ">>> 清理完成"

## test: 运行单元测试
test:
	@echo ">>> 运行单元测试..."
	@go test -v -race -coverprofile=coverage.txt -covermode=atomic ./...
	@go tool cover -html=coverage.txt -o coverage.html
	@echo ">>> 测试完成，覆盖率报告: coverage.html"

## test-short: 运行简短测试
test-short:
	@echo ">>> 运行简短测试..."
	@go test -v -short ./...

## bench: 运行性能测试
bench:
	@echo ">>> 运行性能测试..."
	@go test -bench=. -benchmem -run=^$$ ./...

## lint: 运行代码检查
lint:
	@echo ">>> 运行 golangci-lint..."
	@golangci-lint run --timeout=5m ./...

## lint-fix: 自动修复代码问题
lint-fix:
	@echo ">>> 自动修复代码问题..."
	@golangci-lint run --fix ./...

## fmt: 格式化代码
fmt:
	@echo ">>> 格式化代码..."
	@go fmt ./...
	@goimports -w ./pkg ./internal ./cmd
	@echo ">>> 格式化完成"

## fmt-check: 检查代码格式
fmt-check:
	@echo ">>> 检查代码格式..."
	@if [ -n "$(shell gofmt -l ./)" ]; then \
		echo "以下文件需要格式化:"; \
		gofmt -l ./; \
		exit 1; \
	fi
	@echo ">>> 格式检查通过"

## tidy: 整理依赖
tidy:
	@echo ">>> 整理依赖..."
	@go mod tidy
	@go mod verify
	@echo ">>> 依赖整理完成"

## deps: 安装依赖
deps:
	@echo ">>> 安装依赖..."
	@go mod download
	@echo ">>> 依赖安装完成"

## deps-update: 更新依赖
deps-update:
	@echo ">>> 更新依赖..."
	@go get -u ./...
	@go mod tidy
	@echo ">>> 依赖更新完成"

## run-gateway: 运行网关服务
run-gateway:
	@echo ">>> 运行网关..."
	@go run $(CMD_DIR)/gateway/main.go

## run-mqtt: 运行MQTT Broker
run-mqtt:
	@echo ">>> 运行 MQTT Broker..."
	@go run $(CMD_DIR)/mqtt-broker/main.go

## docker-build: 构建Docker镜像
docker-build:
	@echo ">>> 构建 Docker 镜像..."
	@docker build -t $(APP_NAME):$(VERSION) -f Dockerfile .
	@echo ">>> Docker 镜像构建完成: $(APP_NAME):$(VERSION)"

## docker-build-gateway: 构建网关Docker镜像
docker-build-gateway:
	@echo ">>> 构建网关 Docker 镜像..."
	@docker build -t $(APP_NAME)-gateway:$(VERSION) -f docker/Dockerfile.gateway .
	@echo ">>> 网关 Docker 镜像构建完成"

## help: 显示帮助信息
help:
	@echo ""
	@echo "CGBase Go Cloud Engine - 构建命令"
	@echo ""
	@echo "使用方法: make [target]"
	@echo ""
	@echo "构建命令:"
	@echo "  build            构建所有服务"
	@echo "  build-gateway    构建网关服务"
	@echo "  build-mqtt       构建MQTT Broker"
	@echo "  build-edge       构建边缘Agent"
	@echo "  build-edge-arm   构建ARM边缘Agent"
	@echo "  clean            清理构建产物"
	@echo ""
	@echo "测试命令:"
	@echo "  test             运行单元测试并生成覆盖率报告"
	@echo "  test-short       运行简短测试"
	@echo "  bench            运行性能测试"
	@echo ""
	@echo "代码质量:"
	@echo "  lint             运行 golangci-lint"
	@echo "  lint-fix         自动修复代码问题"
	@echo "  fmt              格式化代码"
	@echo "  fmt-check        检查代码格式"
	@echo ""
	@echo "依赖管理:"
	@echo "  tidy             整理依赖"
	@echo "  deps             安装依赖"
	@echo "  deps-update      更新依赖"
	@echo ""
	@echo "运行命令:"
	@echo "  run-gateway      运行网关服务"
	@echo "  run-mqtt         运行MQTT Broker"
	@echo ""
	@echo "Docker命令:"
	@echo "  docker-build         构建Docker镜像"
	@echo "  docker-build-gateway 构建网关Docker镜像"
	@echo ""