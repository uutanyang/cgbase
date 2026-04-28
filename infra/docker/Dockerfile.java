# CGBase Java Business Engine Dockerfile
# Spring Boot 3.2 + JDK 17 多阶段构建

# ==================== 构建阶段 ====================
FROM eclipse-temurin:17-jdk-alpine AS builder

WORKDIR /build

# 安装 Maven
RUN apk add --no-cache maven

# 复制 pom 文件
COPY engines/java-biz/pom.xml ./
COPY engines/java-biz/libs ./libs
COPY engines/java-biz/modules ./modules

# 下载依赖 (利用缓存)
RUN mvn dependency:go-offline -B

# 复制源码
COPY engines/java-biz ./ 

# 构建应用
RUN mvn clean package -DskipTests -B

# ==================== 运行镜像 ====================
FROM eclipse-temurin:17-jre-alpine AS runtime

WORKDIR /app

# 安装必要工具
RUN apk add --no-cache curl tzdata && \
    cp /usr/share/zoneinfo/Asia/Shanghai /etc/localtime && \
    echo "Asia/Shanghai" > /etc/timezone

# 创建非 root 用户
RUN addgroup -S cgbase && adduser -S cgbase -G cgbase

# 从构建阶段复制 JAR
COPY --from=builder /build/modules/cg-base/target/*.jar app.jar
COPY --from=builder /build/libs ./libs

# 设置权限
RUN chown -R cgbase:cgbase /app

USER cgbase

# 环境变量
ENV SERVER_PORT=8080 \
    SPRING_PROFILES_ACTIVE=prod \
    JAVA_OPTS="-Xms512m -Xmx1024m -XX:+UseG1GC" \
    TZ=Asia/Shanghai

# 健康检查
HEALTHCHECK --interval=30s --timeout=10s --start-period=30s --retries=3 \
    CMD curl -f http://localhost:8080/actuator/health || exit 1

# 暴露端口
EXPOSE 8080

# 启动命令
ENTRYPOINT ["sh", "-c", "java $JAVA_OPTS -jar app.jar"]

# ==================== 开发镜像 ====================
FROM eclipse-temurin:17-jdk-alpine AS development

WORKDIR /app

RUN apk add --no-cache maven curl tzdata

COPY engines/java-biz ./

ENV SPRING_PROFILES_ACTIVE=dev \
    TZ=Asia/Shanghai

EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=10s --retries=3 \
    CMD curl -f http://localhost:8080/actuator/health || exit 1

CMD ["mvn", "spring-boot:run", "-Dspring-boot.run.profiles=dev"]

# ==================== 信创镜像 (达梦数据库) ====================
FROM eclipse-temurin:17-jre-alpine AS runtime-xinchuang

WORKDIR /app

# 复制达梦 JDBC 驱动
COPY libs/dameng/DmJdbcDriver18.jar /app/lib/

# 复制人大金仓 JDBC 驱动
COPY libs/kingbase/kingbase8.jar /app/lib/

RUN apk add --no-cache curl tzdata && \
    addgroup -S cgbase && adduser -S cgbase -G cgbase

COPY --from=builder /build/modules/cg-base/target/*.jar app.jar
RUN chown -R cgbase:cgbase /app

USER cgbase

ENV SERVER_PORT=8080 \
    SPRING_PROFILES_ACTIVE=xinchuang \
    JAVA_OPTS="-Xms512m -Xmx2048m"

EXPOSE 8080

ENTRYPOINT ["sh", "-c", "java $JAVA_OPTS -jar app.jar"]