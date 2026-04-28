# CGBase Protobuf 代码生成工具

## 快速使用

```bash
# 生成所有语言
./generate.sh all

# 生成特定语言
./generate.sh rust
./generate.sh python
./generate.sh go
./generate.sh java
./generate.sh ts

# 清理生成的代码
./generate.sh clean
```

## 依赖要求

| 工具 | 安装命令 |
|:---|:---|
| protoc | `brew install protobuf` (macOS) |
| Rust 插件 | `cargo install protobuf-codegen` |
| Python 插件 | `pip install grpcio-tools` |
| Go 插件 | `go install google.golang.org/protobuf/cmd/protoc-gen-go@latest` |
| TS 插件 | `npm install -g ts-proto` |

## 输出目录

生成的代码会输出到 `../proto-gen/{language}/`

## 常见问题

**Q: protoc 未找到**
```bash
# 检查安装
protoc --version

# macOS 安装
brew install protobuf
```

**Q: Go 插件未找到**
```bash
# 安装插件
go install google.golang.org/protobuf/cmd/protoc-gen-go@latest
go install google.golang.org/grpc/cmd/protoc-gen-go-grpc@latest

# 确保 PATH 包含 GOPATH/bin
export PATH=$PATH:$(go env GOPATH)/bin
```

**Q: Python grpc_tools 未找到**
```bash
pip install grpcio-tools
```