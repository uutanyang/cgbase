// Package main 边缘容器 Agent 入口
// 编译为单一静态二进制（≤15MB），部署在ARM边缘网关
package main

import (
	"context"
	"flag"
	"fmt"
	"os"
	"os/signal"
	"syscall"
	"time"

	"github.com/cgbase/go-cloud/pkg/config"
	"github.com/cgbase/go-cloud/pkg/logger"
)

var (
	Version    = "1.0.0"
	BuildTime  = "unknown"
	GitCommit  = "unknown"
	configPath = "./config"
	showVersion = false
)

func init() {
	flag.StringVar(&configPath, "config", "./config", "配置文件路径")
	flag.BoolVar(&showVersion, "version", false, "显示版本信息")
}

func main() {
	flag.Parse()

	if showVersion {
		fmt.Printf("Go Cloud Edge Agent\n")
		fmt.Printf("  Version:    %s\n", Version)
		fmt.Printf("  Build Time: %s\n", BuildTime)
		fmt.Printf("  Git Commit: %s\n", GitCommit)
		os.Exit(0)
	}

	// 边缘环境默认配置
	env := "edge"

	// 初始化配置（使用简化的配置）
	cfg := &config.Config{
		App: config.AppConfig{
			Name:    "edge-agent",
			Version: Version,
			Env:     env,
		},
		Server: config.ServerConfig{
			Host: "0.0.0.0",
			Port: 9000,
		},
		Log: config.LogConfig{
			Level:  "info",
			Format: "text",
			Output: "stdout",
		},
	}
	config.Global = cfg

	// 初始化日志
	logger.Init(logger.Config{
		Level:  cfg.Log.Level,
		Format: cfg.Log.Format,
		Output: cfg.Log.Output,
	})

	logger.Info("边缘 Agent 启动",
		logger.String("version", Version))

	// TODO: 实现边缘 Agent 核心逻辑
	// 1. 与云端建立连接（WebSocket/MQTT）
	// 2. 接收并执行容器管理指令
	// 3. 本地容器生命周期管理
	// 4. 状态上报与心跳
	// 5. 离线自治（本地缓存）

	// 模拟运行
	ctx, cancel := context.WithCancel(context.Background())
	go runAgent(ctx)

	// 等待中断信号
	quit := make(chan os.Signal, 1)
	signal.Notify(quit, syscall.SIGINT, syscall.SIGTERM)
	<-quit

	logger.Info("边缘 Agent 停止...")
	cancel()
	time.Sleep(2 * time.Second) // 等待清理完成
	logger.Sync()
}

func runAgent(ctx context.Context) {
	ticker := time.NewTicker(30 * time.Second)
	defer ticker.Stop()

	for {
		select {
		case <-ctx.Done():
			return
		case <-ticker.C:
			logger.Info("边缘 Agent 心跳")
			// TODO: 上报状态到云端
		}
	}
}