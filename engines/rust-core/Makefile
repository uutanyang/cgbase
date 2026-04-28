# CGBase Rust Core Engine Makefile

.PHONY: all build test bench clean run dev check fmt lint help

# 默认目标
all: build

# 构建
build:
	@echo "构建 Rust Core Engine..."
	cargo build --release --features full

# 开发构建
dev:
	@echo "开发模式构建..."
	cargo build --features crypto,storage

# 运行
run:
	@echo "启动服务..."
	cargo run --release --features full

# 测试
test:
	@echo "运行测试..."
	cargo test --all-features

# 性能基准测试
bench:
	@echo "运行性能基准测试..."
	cargo bench --features crypto

# 清理
clean:
	@echo "清理构建产物..."
	cargo clean

# 代码检查
check:
	@echo "代码检查..."
	cargo check --all-features

# 格式化
fmt:
	@echo "格式化代码..."
	cargo fmt --all

# Lint
lint:
	@echo "运行 lint..."
	cargo clippy --all-features -- -D warnings

# 安全审计
audit:
	@echo "安全审计..."
	cargo audit

# 文档生成
doc:
	@echo "生成文档..."
	cargo doc --no-deps --open

# 信创架构编译
build-kunpeng:
	@echo "构建鲲鹏架构..."
	cargo build --release --target aarch64-unknown-linux-gnu --features full

build-ft2000:
	@echo "构建飞腾架构..."
	cargo build --release --target aarch64-unknown-linux-gnu --features full

# 帮助
help:
	@echo "CGBase Rust Core Engine 构建命令:"
	@echo ""
	@echo "  make build       - 构建发布版本"
	@echo "  make dev         - 开发模式构建"
	@echo "  make run         - 启动服务"
	@echo "  make test        - 运行测试"
	@echo "  make bench       - 性能基准测试"
	@echo "  make clean       - 清理构建产物"
	@echo "  make check       - 代码检查"
	@echo "  make fmt         - 格式化代码"
	@echo "  make lint        - 运行 lint"
	@echo "  make audit       - 安全审计"
	@echo "  make doc         - 生成文档"
	@echo "  make help        - 显示帮助"
	@echo ""
	@echo "信创架构编译:"
	@echo "  make build-kunpeng - 鲲鹏架构"
	@echo "  make build-ft2000  - 飞腾架构"