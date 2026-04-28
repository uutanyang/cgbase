.PHONY: help dev build test clean docker-up docker-down lint fmt

# 默认目标
help:
	@echo "CGBase 能碳与自然资源一体化平台"
	@echo ""
	@echo "使用方式: make [target]"
	@echo ""
	@echo "目标:"
	@echo "  dev         启动开发环境"
	@echo "  build       构建所有引擎"
	@echo "  test        运行所有测试"
	@echo "  clean       清理构建产物"
	@echo "  lint        代码检查"
	@echo "  fmt         格式化代码"
	@echo "  docker-up   启动 Docker 容器"
	@echo "  docker-down 停止 Docker 容器"
	@echo ""
	@echo "引擎子命令:"
	@echo "  rust-build  构建 Rust 引擎"
	@echo "  rust-test   测试 Rust 引擎"
	@echo "  java-build  构建 Java 引擎"
	@echo "  java-test   测试 Java 引擎"
	@echo "  go-build    构建 Go 引擎"
	@echo "  go-test     测试 Go 引擎"
	@echo "  py-build    构建 Python 引擎"
	@echo "  py-test     测试 Python 引擎"
	@echo "  ts-build    构建 TypeScript 引擎"
	@echo "  ts-test     测试 TypeScript 引擎"
	@echo "  agents-test 测试 Agents 模块"

# 开发环境
dev:
	@echo "启动开发环境..."
	docker-compose -f docker-compose.yml up -d

# 构建所有引擎
build: rust-build java-build go-build py-build ts-build
	@echo "所有引擎构建完成"

# 运行所有测试
test: rust-test java-test go-test py-test ts-test agents-test
	@echo "所有测试完成"

# 清理构建产物
clean:
	@echo "清理构建产物..."
	cd engines/rust-core && cargo clean
	cd engines/java-biz && mvn clean
	cd engines/go-cloud && go clean -cache
	cd engines/ts-web && rm -rf node_modules dist .next
	find . -type d -name "__pycache__" -exec rm -rf {} + 2>/dev/null || true
	find . -type d -name "*.egg-info" -exec rm -rf {} + 2>/dev/null || true

# 代码检查
lint: rust-lint java-lint go-lint py-lint ts-lint
	@echo "代码检查完成"

# 格式化代码
fmt: rust-fmt java-fmt go-fmt py-fmt ts-fmt
	@echo "代码格式化完成"

# Docker 操作
docker-up:
	docker-compose -f docker-compose.yml up -d

docker-down:
	docker-compose -f docker-compose.yml down

# ========== Rust 引擎 ==========

rust-build:
	cd engines/rust-core && cargo build --release

rust-test:
	cd engines/rust-core && cargo test --all-features

rust-bench:
	cd engines/rust-core && cargo bench

rust-lint:
	cd engines/rust-core && cargo clippy --all-features -- -D warnings

rust-fmt:
	cd engines/rust-core && cargo fmt

# ========== Java 引擎 ==========

java-build:
	cd engines/java-biz && mvn clean package -DskipTests

java-test:
	cd engines/java-biz && mvn test

java-lint:
	cd engines/java-biz && mvn checkstyle:check

java-fmt:
	cd engines/java-biz && mvn spotless:apply

# ========== Go 引擎 ==========

go-build:
	cd engines/go-cloud && go build ./cmd/...

go-test:
	cd engines/go-cloud && go test -v ./...

go-lint:
	cd engines/go-cloud && golangci-lint run

go-fmt:
	cd engines/go-cloud && go fmt ./...

# ========== Python AI 引擎 ==========

py-build:
	cd engines/python-ai && pip install -e .

py-test:
	cd engines/python-ai && pytest tests/ -v

py-lint:
	cd engines/python-ai && ruff check src/

py-fmt:
	cd engines/python-ai && ruff format src/

# ========== TypeScript 引擎 ==========

ts-build:
	cd engines/ts-web && pnpm install && pnpm build

ts-test:
	cd engines/ts-web && pnpm test

ts-lint:
	cd engines/ts-web && pnpm lint

ts-fmt:
	cd engines/ts-web && pnpm format

# ========== Agents 模块 ==========

agents-test:
	cd agents && pytest tests/ -v

agents-build:
	cd agents && pip install -e .

agents-lint:
	cd agents && ruff check src/

agents-fmt:
	cd agents && ruff format src/