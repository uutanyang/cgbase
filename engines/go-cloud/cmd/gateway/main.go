// Package main Go Cloud Gateway 入口
package main

import (
	"context"
	"flag"
	"fmt"
	"net/http"
	"os"
	"os/signal"
	"syscall"
	"time"

	"github.com/gin-gonic/gin"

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
	flag.StringVar(&env, "env", "dev", "运行环境 (dev/test/prod)")
	flag.BoolVar(&showVersion, "version", false, "显示版本信息")
}

func main() {
	flag.Parse()

	if showVersion {
		fmt.Printf("Go Cloud Gateway\n")
		fmt.Printf("  Version:    %s\n", Version)
		fmt.Printf("  Build Time: %s\n", BuildTime)
		fmt.Printf("  Git Commit: %s\n", GitCommit)
		fmt.Printf("  Go Version: %s\n", runtimeVersion())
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
	if err := logger.Init(logCfg); err != nil {
		fmt.Fprintf(os.Stderr, "初始化日志失败: %v\n", err)
		os.Exit(1)
	}

	logger.Info("Go Cloud Gateway 启动",
		logger.String("version", Version),
		logger.String("env", env),
		logger.String("config", configPath))

	// 创建 Gin引擎
	if config.Global.Server.Mode == "release" {
		gin.SetMode(gin.ReleaseMode)
	}

	router := gin.New()
	router.Use(gin.Recovery())

	// 健康检查
	router.GET("/health", func(c *gin.Context) {
		c.JSON(http.StatusOK, gin.H{
			"status":  "ok",
			"version": Version,
			"env":     env,
		})
	})

	// 就绪检查
	router.GET("/ready", func(c *gin.Context) {
		c.JSON(http.StatusOK, gin.H{
			"status": "ready",
		})
	})

	// API路由组
	api := router.Group("/api/v1")
	{
		api.GET("/ping", func(c *gin.Context) {
			c.JSON(http.StatusOK, gin.H{
				"message": "pong",
				"time":    time.Now().Format(time.RFC3339),
			})
		})
	}

	// 创建HTTP服务器
	addr := fmt.Sprintf("%s:%d", config.Global.Server.Host, config.Global.Server.Port)
	server := &http.Server{
		Addr:         addr,
		Handler:      router,
		ReadTimeout:  time.Duration(config.Global.Server.ReadTimeout) * time.Second,
		WriteTimeout: time.Duration(config.Global.Server.WriteTimeout) * time.Second,
	}

	// 启动服务器（非阻塞）
	go func() {
		logger.Info("HTTP服务器启动", logger.String("addr", addr))
		if err := server.ListenAndServe(); err != nil && err != http.ErrServerClosed {
			logger.Fatal("HTTP服务器启动失败", logger.Err(err))
		}
	}()

	// 等待中断信号
	quit := make(chan os.Signal, 1)
	signal.Notify(quit, syscall.SIGINT, syscall.SIGTERM)
	<-quit

	logger.Info("收到停止信号，开始优雅关闭...")

	// 优雅关闭
	ctx, cancel := context.WithTimeout(context.Background(), 30*time.Second)
	defer cancel()

	if err := server.Shutdown(ctx); err != nil {
		logger.Error("服务器关闭失败", logger.Err(err))
	}

	logger.Info("服务器已关闭")
	logger.Sync()
}

func runtimeVersion() string {
	return "go1.22"
}
