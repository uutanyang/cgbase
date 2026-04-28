# CGBase Go Cloud Engine Dockerfile
# Go 1.21 多阶段构建，最小化镜像

# ==================== 构建阶段 ====================
FROM golang:1.21-alpine AS builder

WORKDIR /build

# 安装构建依赖
RUN apk add --no-cache git make gcc musl-dev

# 复制 go.mod 和 go.sum (利用缓存)
COPY engines/go-cloud/go.mod engines/go-cloud/go.sum ./

# 下载依赖
RUN go mod download

# 复制源码
COPY engines/go-cloud ./

# 构建
RUN CGO_ENABLED=0 GOOS=linux go build -ldflags="-w -s" -o /gateway ./cmd/gateway && \
    CGO_ENABLED=0 GOOS=linux go build -ldflags="-w -s" -o /mqtt-broker ./cmd/mqtt-broker && \
    CGO_ENABLED=0 GOOS=linux go build -ldflags="-w -s" -o /edge-agent ./cmd/edge-agent

# ==================== Gateway 运行镜像 ====================
FROM alpine:3.19 AS gateway

WORKDIR /app

# 安装必要工具
RUN apk add --no-cache curl ca-certificates tzdata && \
    cp /usr/share/zoneinfo/Asia/Shanghai /etc/localtime

# 创建用户
RUN addgroup -S cgbase && adduser -S cgbase -G cgbase

# 复制二进制
COPY --from=builder /gateway /app/

# 设置权限
RUN chown -R cgbase:cgbase /app

USER cgbase

# 环境变量
ENV GATEWAY_PORT=9000 \
    GATEWAY_ADMIN_PORT=9001 \
    TZ=Asia/Shanghai

# 健康检查
HEALTHCHECK --interval=30s --timeout=10s --retries=3 \
    CMD curl -f http://localhost:9000/health || exit 1

EXPOSE 9000 9001

CMD ["/app/gateway"]

# ==================== MQTT Broker 运行镜像 ====================
FROM alpine:3.19 AS mqtt-broker

WORKDIR /app

RUN apk add --no-cache curl ca-certificates tzdata && \
    addgroup -S cgbase && adduser -S cgbase -G cgbase

COPY --from=builder /mqtt-broker /app/
RUN chown -R cgbase:cgbase /app

USER cgbase

ENV MQTT_PORT=1883 \
    MQTT_WS_PORT=8083 \
    MQTT_ADMIN_PORT=8084 \
    TZ=Asia/Shanghai

EXPOSE 1883 8083 8084

CMD ["/app/mqtt-broker"]

# ==================== Edge Agent 运行镜像 ====================
FROM alpine:3.19 AS edge-agent

WORKDIR /app

RUN apk add --no-cache curl ca-certificates tzdata && \
    addgroup -S cgbase && adduser -S cgbase -G cgbase

COPY --from=builder /edge-agent /app/
RUN chown -R cgbase:cgbase /app

USER cgbase

ENV EDGE_PORT=9100 \
    TZ=Asia/Shanghai

EXPOSE 9100

CMD ["/app/edge-agent"]

# ==================== 开发镜像 ====================
FROM golang:1.21-alpine AS development

WORKDIR /app

RUN apk add --no-cache git make gcc musl-dev curl

COPY engines/go-cloud ./

ENV GO_ENV=development \
    TZ=Asia/Shanghai

EXPOSE 9000 1883

CMD ["go", "run", "./cmd/gateway"]