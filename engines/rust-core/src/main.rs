//! CGBase Rust Core Engine 服务入口
//!
//! 提供 gRPC 服务供其他语言引擎调用。

use cgbase_core::{init, config::Config, error::Result};
use tracing::{info, error};

/// 主函数
#[tokio::main]
async fn main() -> Result<()> {
    // 初始化日志
    init()?;
    
    // 加载配置
    let config = Config::from_env()
        .map_err(|e| {
            error!("配置加载失败: {}", e);
            e
        })?;
    
    info!("CGBase Rust Core Engine 启动");
    info!("监听地址: {}:{}", config.service.listen_addr, config.service.listen_port);
    info!("版本: {}", cgbase_core::VERSION);
    
    // 启动 gRPC 服务（占位）
    // 实际实现需要 tonic gRPC 服务端
    
    // 模块状态报告
    #[cfg(feature = "crypto")]
    info!("✓ 国密模块 (RS-05) 已加载");
    
    #[cfg(feature = "storage")]
    info!("✓ 存储路由模块 (RS-01) 已加载");
    
    #[cfg(feature = "sql-sandbox")]
    info!("✓ SQL沙箱模块 (RS-04) 已加载");
    
    #[cfg(feature = "metadata")]
    info!("✓ 元数据编译模块 (RS-02) 已加载");
    
    #[cfg(feature = "ddl")]
    info!("✓ 无锁DDL模块 (RS-03) 已加载");
    
    #[cfg(feature = "tde")]
    info!("✓ 透明加密模块 (RS-06) 已加载");
    
    #[cfg(feature = "key-rotation")]
    info!("✓ 密钥轮换模块 (RS-07) 已加载");
    
    #[cfg(feature = "wasm-sandbox")]
    info!("✓ WASM沙箱模块 (RS-08) 已加载");
    
    #[cfg(feature = "spatial")]
    info!("✓ 空间算子模块 (RS-09) 已加载");
    
    #[cfg(feature = "timeseries")]
    info!("✓ 时序聚合模块 (RS-10) 已加载");
    
    #[cfg(feature = "audit")]
    info!("✓ 链式审计模块 (RS-11) 已加载");
    
    // 等待信号
    tokio::signal::ctrl_c()
        .await
        .map_err(|e| cgbase_core::error::Error::Internal(e.to_string()))?;
    
    info!("CGBase Rust Core Engine 停止");
    
    Ok(())
}