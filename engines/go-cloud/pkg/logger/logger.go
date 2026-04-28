// Package logger 提供结构化日志功能
// 基于 zap 实现，支持 JSON 格式输出和日志轮转
package logger

import (
	"os"
	"sync"

	"go.uber.org/zap"
	"go.uber.org/zap/zapcore"
	"gopkg.in/natefinch/lumberjack.v2"
)

var (
	globalLogger *zap.Logger
	globalSugar  *zap.SugaredLogger
	once         sync.Once
)

// Config 日志配置
type Config struct {
	Level      string // debug, info, warn, error
	Format     string // json, text
	Output     string // stdout, file, both
	FilePath   string
	MaxSize    int // MB
	MaxBackups int
	MaxAge     int // 天
	Compress   bool
}

// DefaultConfig 默认配置
var DefaultConfig = Config{
	Level:      "info",
	Format:     "json",
	Output:     "stdout",
	MaxSize:    100,
	MaxBackups: 3,
	MaxAge:     7,
	Compress:   true,
}

// Init 初始化日志
func Init(cfg Config) error {
	once.Do(func() {
		globalLogger = createLogger(cfg)
		globalSugar = globalLogger.Sugar()
	})
	return nil
}

// createLogger 创建日志实例
func createLogger(cfg Config) *zap.Logger {
	// 解析日志级别
	level := parseLevel(cfg.Level)

	// 编码器配置
	encoderConfig := zapcore.EncoderConfig{
		TimeKey:        "ts",
		LevelKey:       "level",
		NameKey:        "logger",
		CallerKey:      "caller",
		FunctionKey:    zapcore.OmitKey,
		MessageKey:     "msg",
		StacktraceKey:  "stacktrace",
		LineEnding:     zapcore.DefaultLineEnding,
		EncodeLevel:    zapcore.CapitalLevelEncoder,
		EncodeTime:     zapcore.ISO8601TimeEncoder,
		EncodeDuration: zapcore.SecondsDurationEncoder,
		EncodeCaller:   zapcore.ShortCallerEncoder,
	}

	// 选择编码器
	var encoder zapcore.Encoder
	if cfg.Format == "json" {
		encoder = zapcore.NewJSONEncoder(encoderConfig)
	} else {
		encoderConfig.EncodeLevel = zapcore.CapitalColorLevelEncoder
		encoder = zapcore.NewConsoleEncoder(encoderConfig)
	}

	// 创建输出
	var cores []zapcore.Core

	if cfg.Output == "stdout" || cfg.Output == "both" {
		consoleWriter := zapcore.AddSync(os.Stdout)
		cores = append(cores, zapcore.NewCore(encoder, consoleWriter, level))
	}

	if cfg.Output == "file" || cfg.Output == "both" {
		fileWriter := zapcore.AddSync(&lumberjack.Logger{
			Filename:   cfg.FilePath,
			MaxSize:    cfg.MaxSize,
			MaxBackups: cfg.MaxBackups,
			MaxAge:     cfg.MaxAge,
			Compress:   cfg.Compress,
			LocalTime:  true,
		})
		cores = append(cores, zapcore.NewCore(encoder, fileWriter, level))
	}

	// 合并多个输出
	core := zapcore.NewTee(cores...)

	// 创建 logger
	logger := zap.New(core, zap.AddCaller(), zap.AddCallerSkip(1))

	return logger
}

// parseLevel 解析日志级别
func parseLevel(level string) zapcore.Level {
	switch level {
	case "debug":
		return zapcore.DebugLevel
	case "info":
		return zapcore.InfoLevel
	case "warn":
		return zapcore.WarnLevel
	case "error":
		return zapcore.ErrorLevel
	default:
		return zapcore.InfoLevel
	}
}

// L 获取全局 Logger
func L() *zap.Logger {
	if globalLogger == nil {
		Init(DefaultConfig)
	}
	return globalLogger
}

// S 获取全局 SugaredLogger
func S() *zap.SugaredLogger {
	if globalSugar == nil {
		Init(DefaultConfig)
	}
	return globalSugar
}

// Debug 调试日志
func Debug(msg string, fields ...zap.Field) {
	L().Debug(msg, fields...)
}

// Info 信息日志
func Info(msg string, fields ...zap.Field) {
	L().Info(msg, fields...)
}

// Warn 警告日志
func Warn(msg string, fields ...zap.Field) {
	L().Warn(msg, fields...)
}

// Error 错误日志
func Error(msg string, fields ...zap.Field) {
	L().Error(msg, fields...)
}

// Fatal 致命错误日志（会退出程序）
func Fatal(msg string, fields ...zap.Field) {
	L().Fatal(msg, fields...)
}

// Panic 恐慌日志（会触发 panic）
func Panic(msg string, fields ...zap.Field) {
	L().Panic(msg, fields...)
}

// With 创建带有预设字段的 logger
func With(fields ...zap.Field) *zap.Logger {
	return L().With(fields...)
}

// Sync 刷新日志缓冲
func Sync() error {
	if globalLogger != nil {
		return globalLogger.Sync()
	}
	return nil
}

// Field 函数别名（兼容zap.Field）
var (
	String     = zap.String
	Int        = zap.Int
	Int64      = zap.Int64
	Float64    = zap.Float64
	Bool       = zap.Bool
	NamedError = zap.NamedError
	Any        = zap.Any
	Duration   = zap.Duration
	Time       = zap.Time
	Object     = zap.Object
	Stringer   = zap.Stringer
	Binary     = zap.Binary
	ByteString = zap.ByteString
	Uint       = zap.Uint
	Uint64     = zap.Uint64
	Complex128 = zap.Complex128
	Reflect    = zap.Reflect
	Namespace  = zap.Namespace
	Stack      = zap.Stack
)

// Err 创建错误字段
func Err(err error) zap.Field {
	return zap.NamedError("error", err)
}
