# CGBase TypeScript Web Engine Dockerfile
# Node.js 20 + pnpm 多阶段构建

# ==================== 构建阶段 ====================
FROM node:20-alpine AS builder

WORKDIR /build

# 安装 pnpm
RUN corepack enable && corepack prepare pnpm@9.0.0 --activate

# 复制 package 文件
COPY engines/ts-web/package.json engines/ts-web/pnpm-workspace.yaml engines/ts-web/pnpm-lock.yaml ./
COPY engines/ts-web/apps ./apps
COPY engines/ts-web/packages ./packages

# 安装依赖
RUN pnpm install --frozen-lockfile

# 复制源码
COPY engines/ts-web ./

# 构建
RUN pnpm build

# ==================== Web 运行镜像 ====================
FROM node:20-alpine AS web-runtime

WORKDIR /app

# 安装 pnpm
RUN corepack enable && corepack prepare pnpm@9.0.0 --activate

# 安装必要工具
RUN apk add --no-cache curl tzdata && \
    cp /usr/share/zoneinfo/Asia/Shanghai /etc/localtime

# 创建用户
RUN addgroup -S cgbase && adduser -S cgbase -G cgbase

# 从构建阶段复制
COPY --from=builder /build/apps/web/.next/standalone /app/
COPY --from=builder /build/apps/web/.next/static /app/.next/static
COPY --from=builder /build/apps/web/public /app/public

# 设置权限
RUN chown -R cgbase:cgbase /app

USER cgbase

# 环境变量
ENV NODE_ENV=production \
    PORT=3000 \
    TZ=Asia/Shanghai

# 健康检查
HEALTHCHECK --interval=30s --timeout=10s --retries=3 \
    CMD curl -f http://localhost:3000/api/health || exit 1

EXPOSE 3000

CMD ["node", "server.js"]

# ==================== BFF 运行镜像 ====================
FROM node:20-alpine AS bff-runtime

WORKDIR /app

RUN corepack enable && corepack prepare pnpm@9.0.0 --activate

RUN apk add --no-cache curl tzdata && \
    addgroup -S cgbase && adduser -S cgbase -G cgbase

COPY --from=builder /build/apps/bff/dist /app/
COPY --from=builder /build/apps/bff/package.json /app/

RUN chown -R cgbase:cgbase /app

USER cgbase

ENV NODE_ENV=production \
    PORT=4000 \
    TZ=Asia/Shanghai

HEALTHCHECK --interval=30s --timeout=10s --retries=3 \
    CMD curl -f http://localhost:4000/health || exit 1

EXPOSE 4000

CMD ["node", "main.js"]

# ==================== 开发镜像 ====================
FROM node:20-alpine AS development

WORKDIR /app

RUN corepack enable && corepack prepare pnpm@9.0.0 --activate

RUN apk add --no-cache curl git

COPY engines/ts-web ./

ENV NODE_ENV=development \
    TZ=Asia/Shanghai

EXPOSE 3000 4000

CMD ["pnpm", "dev"]

# ==================== Admin 运行镜像 ====================
FROM node:20-alpine AS admin-runtime

WORKDIR /app

RUN corepack enable && corepack prepare pnpm@9.0.0 --activate

RUN apk add --no-cache curl tzdata && \
    addgroup -S cgbase && adduser -S cgbase -G cgbase

COPY --from=builder /build/apps/admin/.next/standalone /app/
COPY --from=builder /build/apps/admin/.next/static /app/.next/static
COPY --from=builder /build/apps/admin/public /app/public

RUN chown -R cgbase:cgbase /app

USER cgbase

ENV NODE_ENV=production \
    PORT=3001 \
    TZ=Asia/Shanghai

EXPOSE 3001

CMD ["node", "server.js"]