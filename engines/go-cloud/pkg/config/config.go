// Package config 提供配置管理功能
// 支持 YAML/JSON/TOML 格式，多环境配置，环境变量覆盖
package config

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"strings"

	"github.com/fsnotify/fsnotify"
	"github.com/spf13/viper"
)

// Config 全局配置结构
type Config struct {
	App      AppConfig      `mapstructure:"app"`
	Server   ServerConfig   `mapstructure:"server"`
	Database DatabaseConfig `mapstructure:"database"`
	Redis    RedisConfig    `mapstructure:"redis"`
	MQTT     MQTTConfig     `mapstructure:"mqtt"`
	Log      LogConfig      `mapstructure:"log"`
	Tracing  TracingConfig  `mapstructure:"tracing"`
}

// AppConfig 应用配置
type AppConfig struct {
	Name    string `mapstructure:"name"`
	Version string `mapstructure:"version"`
	Env     string `mapstructure:"env"` // dev, test, prod
}

// ServerConfig 服务配置
type ServerConfig struct {
	Host         string `mapstructure:"host"`
	Port         int    `mapstructure:"port"`
	Mode         string `mapstructure:"mode"`          // debug, release
	ReadTimeout  int    `mapstructure:"read_timeout"`  // 秒
	WriteTimeout int    `mapstructure:"write_timeout"` // 秒
}

// DatabaseConfig 数据库配置
type DatabaseConfig struct {
	Type     string `mapstructure:"type"` // postgres, mysql, tdengine, dameng
	Host     string `mapstructure:"host"`
	Port     int    `mapstructure:"port"`
	User     string `mapstructure:"user"`
	Password string `mapstructure:"password"`
	Database string `mapstructure:"database"`
	SSLMode  string `mapstructure:"ssl_mode"`
	MaxConns int    `mapstructure:"max_conns"`
	MinConns int    `mapstructure:"min_conns"`
}

// RedisConfig Redis配置
type RedisConfig struct {
	Host     string `mapstructure:"host"`
	Port     int    `mapstructure:"port"`
	Password string `mapstructure:"password"`
	DB       int    `mapstructure:"db"`
	PoolSize int    `mapstructure:"pool_size"`
}

// MQTTConfig MQTT配置
type MQTTConfig struct {
	Broker   string `mapstructure:"broker"`
	Port     int    `mapstructure:"port"`
	ClientID string `mapstructure:"client_id"`
	Username string `mapstructure:"username"`
	Password string `mapstructure:"password"`
}

// LogConfig 日志配置
type LogConfig struct {
	Level      string `mapstructure:"level"`  // debug, info, warn, error
	Format     string `mapstructure:"format"` // json, text
	Output     string `mapstructure:"output"` // stdout, file
	FilePath   string `mapstructure:"file_path"`
	MaxSize    int    `mapstructure:"max_size"` // MB
	MaxBackups int    `mapstructure:"max_backups"`
	MaxAge     int    `mapstructure:"max_age"` // 天
	Compress   bool   `mapstructure:"compress"`
}

// TracingConfig 链路追踪配置
type TracingConfig struct {
	Enabled  bool    `mapstructure:"enabled"`
	Service  string  `mapstructure:"service"`
	Endpoint string  `mapstructure:"endpoint"`
	Sampler  float64 `mapstructure:"sampler"` // 采样率 0-1
}

// Loader 配置加载器
type Loader struct {
	v          *viper.Viper
	config     *Config
	env        string
	configPath string
}

// NewLoader 创建配置加载器
func NewLoader(configPath string, env string) *Loader {
	v := viper.New()
	v.SetConfigName("config")
	v.SetConfigType("yaml")
	v.AddConfigPath(configPath)
	v.AddConfigPath("./config")
	v.AddConfigPath("/etc/go-cloud")

	// 环境变量覆盖
	v.SetEnvPrefix("GOCLOUD")
	v.AutomaticEnv()
	v.SetEnvKeyReplacer(strings.NewReplacer(".", "_", "-", "_"))

	return &Loader{
		v:          v,
		env:        env,
		configPath: configPath,
	}
}

// Load 加载配置
func (l *Loader) Load() (*Config, error) {
	// 加载基础配置
	if err := l.v.ReadInConfig(); err != nil {
		if _, ok := err.(viper.ConfigFileNotFoundError); !ok {
			return nil, fmt.Errorf("读取配置文件失败: %w", err)
		}
		// 配置文件不存在时使用默认配置
	}

	// 加载环境特定配置
	if l.env != "" {
		envConfigFile := filepath.Join(l.configPath, l.env+".yaml")
		if _, err := os.Stat(envConfigFile); err == nil {
			l.v.SetConfigName(l.env)
			if err := l.v.MergeInConfig(); err != nil {
				return nil, fmt.Errorf("合并环境配置失败: %w", err)
			}
		}
	}

	// 解析配置
	l.config = &Config{}
	if err := l.v.Unmarshal(l.config); err != nil {
		return nil, fmt.Errorf("解析配置失败: %w", err)
	}

	// 设置默认值
	l.setDefaults()

	return l.config, nil
}

// setDefaults 设置默认值
func (l *Loader) setDefaults() {
	if l.config.App.Name == "" {
		l.config.App.Name = "go-cloud"
	}
	if l.config.App.Version == "" {
		l.config.App.Version = "1.0.0"
	}
	if l.config.App.Env == "" {
		l.config.App.Env = l.env
		if l.config.App.Env == "" {
			l.config.App.Env = "dev"
		}
	}
	if l.config.Server.Host == "" {
		l.config.Server.Host = "0.0.0.0"
	}
	if l.config.Server.Port == 0 {
		l.config.Server.Port = 8080
	}
	if l.config.Server.Mode == "" {
		l.config.Server.Mode = "release"
	}
	if l.config.Log.Level == "" {
		l.config.Log.Level = "info"
	}
	if l.config.Log.Format == "" {
		l.config.Log.Format = "json"
	}
}

// Get 获取配置
func (l *Loader) Get() *Config {
	return l.config
}

// GetRaw 获取原始 viper 实例
func (l *Loader) GetRaw() *viper.Viper {
	return l.v
}

// Watch 监听配置变更
func (l *Loader) Watch(onChange func(*Config)) {
	l.v.OnConfigChange(func(e fsnotify.Event) {
		newConfig, err := l.Load()
		if err == nil {
			onChange(newConfig)
		}
	})
	l.v.WatchConfig()
}

// ToJSON 转换为JSON字符串
func (c *Config) ToJSON() string {
	data, _ := json.MarshalIndent(c, "", "  ")
	return string(data)
}

// Global 全局配置实例
var Global *Config

// Init 初始化全局配置
func Init(configPath string, env string) error {
	loader := NewLoader(configPath, env)
	config, err := loader.Load()
	if err != nil {
		return err
	}
	Global = config
	return nil
}

// GetEnv 获取当前环境
func GetEnv() string {
	if Global == nil {
		return "dev"
	}
	return Global.App.Env
}

// IsDev 是否开发环境
func IsDev() bool {
	return GetEnv() == "dev"
}

// IsProd 是否生产环境
func IsProd() bool {
	return GetEnv() == "prod"
}
