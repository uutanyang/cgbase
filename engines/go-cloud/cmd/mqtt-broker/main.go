// Package main MQTT Broker 入口
package main

import (
	"flag"
	"fmt"
	"os"
	"os/signal"
	"syscall"

	"github.com/cgbase/go-cloud/pkg/config"
	"github.com/cgbase/go-cloud/pkg/logger"
)

var (
	Version     = "1.0.0"
	BuildTime   = "unknown"
	GitCommit   = "unknown"
	configPath  = "./config"
	env         = "dev"
	showVersion = false
)

func init() {
	flag.StringVar(&configPath, "config", "./config", "配置文件路径")
	flag.StringVar(&env, "env", "dev", "运行环境")
	flag.BoolVar(&showVersion, "version", false, "显示版本信息")
}

func main() {
	flag.Parse()

	if showVersion {
		fmt.Printf("Go Cloud MQTT Broker\n")
		fmt.Printf("  Version:    %s\n", Version)
		fmt.Printf("  Build Time: %s\n", BuildTime)
		fmt.Printf("  Git Commit: %s\n", GitCommit)
		os.Exit(0)
	}

	// 初始化配置
	if err := config.Init(configPath, env); err != nil {
		fmt.Fprintf(os.Stderr, "初始化配置失败: %v\n", err)
		os.Exit(1)
	}

	// 初始化日志
	logCfg := logger.Config{
		Level:      config.Global.Log.Level,
		Format:     config.Global.Log.Format,
		Output:     config.Global.Log.Output,
		FilePath:   config.Global.Log.FilePath,
		MaxSize:    config.Global.Log.MaxSize,
		MaxBackups: config.Global.Log.MaxBackups,
		MaxAge:     config.Global.Log.MaxAge,
		Compress:   config.Global.Log.Compress,
	}
	logger.Init(logCfg)

	logger.Info("MQTT Broker 启动",
		logger.String("version", Version),
		logger.String("env", env))

	// TODO: 实现 MQTT Broker 核心逻辑
	// 1. 监听 TCP 端口
	// 2. 处理 MQTT 协议
	// 3. 消息路由与持久化
	// 4. 集群通信

	// 等待中断信号
	quit := make(chan os.Signal, 1)
	signal.Notify(quit, syscall.SIGINT, syscall.SIGTERM)
	<-quit

	logger.Info("MQTT Broker 停止...")
	logger.Sync()
}
