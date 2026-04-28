package com.cgbase.base.config;

import io.grpc.ManagedChannel;
import io.grpc.ManagedChannelBuilder;
import lombok.extern.slf4j.Slf4j;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;

/**
 * gRPC 客户端配置
 *
 * <p>配置与 Rust、Go、Python 引擎的 gRPC 通信通道。</p>
 *
 * <h2>通信架构</h2>
 * <pre>
 * Java (gRPC Client) ──→ Rust (gRPC Server)
 * Java (gRPC Client) ──→ Go (gRPC Server)
 * Java (gRPC Client) ──→ Python (gRPC Server)
 * </pre>
 *
 * @author CGBase Team
 * @since 0.1.0
 */
@Slf4j
@Configuration
public class GrpcClientConfig {

    @Value("${grpc.rust.host:localhost}")
    private String rustHost;

    @Value("${grpc.rust.port:9091}")
    private int rustPort;

    @Value("${grpc.go.host:localhost}")
    private String goHost;

    @Value("${grpc.go.port:9092}")
    private int goPort;

    @Value("${grpc.python.host:localhost}")
    private String pythonHost;

    @Value("${grpc.python.port:9093}")
    private int pythonPort;

    /**
     * Rust 核心底座引擎通道 (RS-02 元数据、RS-04 SQL沙箱、RS-05/06 国密、RS-09 空间算子)
     */
    @Bean
    public ManagedChannel rustChannel() {
        log.info("创建 Rust gRPC 通道: {}:{}", rustHost, rustPort);
        return ManagedChannelBuilder
                .forAddress(rustHost, rustPort)
                .usePlaintext()
                .maxInboundMessageSize(16 * 1024 * 1024) // 16MB
                .build();
    }

    /**
     * Go 云原生引擎通道 (GO-01 网关、GO-09 CEP、GO-10 通知)
     */
    @Bean
    public ManagedChannel goChannel() {
        log.info("创建 Go gRPC 通道: {}:{}", goHost, goPort);
        return ManagedChannelBuilder
                .forAddress(goHost, goPort)
                .usePlaintext()
                .maxInboundMessageSize(16 * 1024 * 1024)
                .build();
    }

    /**
     * Python AI 引擎通道 (PY-01 算法、PY-03 公式、PY-04 碳核算)
     */
    @Bean
    public ManagedChannel pythonChannel() {
        log.info("创建 Python gRPC 通道: {}:{}", pythonHost, pythonPort);
        return ManagedChannelBuilder
                .forAddress(pythonHost, pythonPort)
                .usePlaintext()
                .maxInboundMessageSize(32 * 1024 * 1024) // 32MB (AI 模型可能较大)
                .build();
    }

    /**
     * 销毁通道
     */
    @Bean(destroyMethod = "shutdown")
    public GrpcChannelManager grpcChannelManager(
            ManagedChannel rustChannel,
            ManagedChannel goChannel,
            ManagedChannel pythonChannel) {
        return new GrpcChannelManager(rustChannel, goChannel, pythonChannel);
    }

    /**
     * gRPC 通道管理器
     */
    public record GrpcChannelManager(
            ManagedChannel rustChannel,
            ManagedChannel goChannel,
            ManagedChannel pythonChannel) {

        public void shutdown() {
            rustChannel.shutdown();
            goChannel.shutdown();
            pythonChannel.shutdown();
            log.info("gRPC 通道已关闭");
        }
    }
}
