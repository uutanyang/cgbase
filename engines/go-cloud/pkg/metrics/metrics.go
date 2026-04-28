// Package metrics 提供 Prometheus 指标采集功能
package metrics

import (
	"github.com/prometheus/client_golang/prometheus"
	"github.com/prometheus/client_golang/prometheus/promauto"
)

// MetricsRegistry 全局指标注册器
type MetricsRegistry struct {
	namespace string
	subsystem string
}

// NewRegistry 创建指标注册器
func NewRegistry(namespace, subsystem string) *MetricsRegistry {
	return &MetricsRegistry{
		namespace: namespace,
		subsystem: subsystem,
	}
}

// Global 全局注册器
var Global = NewRegistry("cgbase", "go_cloud")

// NewCounter 创建计数器
func (r *MetricsRegistry) NewCounter(name string, help string, labels ...string) prometheus.Counter {
	return promauto.NewCounterVec(prometheus.CounterOpts{
		Namespace: r.namespace,
		Subsystem: r.subsystem,
		Name:      name,
		Help:      help,
	}, labels).WithLabelValues()
}

// NewCounterVec 创建计数器向量
func (r *MetricsRegistry) NewCounterVec(name string, help string, labels ...string) *prometheus.CounterVec {
	return promauto.NewCounterVec(prometheus.CounterOpts{
		Namespace: r.namespace,
		Subsystem: r.subsystem,
		Name:      name,
		Help:      help,
	}, labels)
}

// NewGauge 创建仪表
func (r *MetricsRegistry) NewGauge(name string, help string, labels ...string) prometheus.Gauge {
	return promauto.NewGaugeVec(prometheus.GaugeOpts{
		Namespace: r.namespace,
		Subsystem: r.subsystem,
		Name:      name,
		Help:      help,
	}, labels).WithLabelValues()
}

// NewGaugeVec 创建仪表向量
func (r *MetricsRegistry) NewGaugeVec(name string, help string, labels ...string) *prometheus.GaugeVec {
	return promauto.NewGaugeVec(prometheus.GaugeOpts{
		Namespace: r.namespace,
		Subsystem: r.subsystem,
		Name:      name,
		Help:      help,
	}, labels)
}

// NewHistogram 创建直方图（无标签）
func (r *MetricsRegistry) NewHistogram(name string, help string, buckets []float64) prometheus.Histogram {
	return promauto.NewHistogram(prometheus.HistogramOpts{
		Namespace: r.namespace,
		Subsystem: r.subsystem,
		Name:      name,
		Help:      help,
		Buckets:   buckets,
	})
}

// NewHistogramVec 创建直方图向量
func (r *MetricsRegistry) NewHistogramVec(name string, help string, buckets []float64, labels ...string) *prometheus.HistogramVec {
	return promauto.NewHistogramVec(prometheus.HistogramOpts{
		Namespace: r.namespace,
		Subsystem: r.subsystem,
		Name:      name,
		Help:      help,
		Buckets:   buckets,
	}, labels)
}

// 默认直方图桶配置
var (
	DefaultDurationBuckets = []float64{.005, .01, .025, .05, .1, .25, .5, 1, 2.5, 5, 10}
	DefaultSizeBuckets     = []float64{10, 100, 1000, 10000, 100000, 1e6}
)

// 预定义常用指标
var (
	// HTTP 请求计数
	HTTPRequestsTotal = Global.NewCounterVec(
		"http_requests_total",
		"HTTP请求总数",
		"method", "path", "status")

	// HTTP 请求延迟
	HTTPRequestDuration = Global.NewHistogramVec(
		"http_request_duration_seconds",
		"HTTP请求延迟",
		DefaultDurationBuckets,
		"method", "path")

	// HTTP 响应大小
	HTTPResponseSize = Global.NewHistogramVec(
		"http_response_size_bytes",
		"HTTP响应大小",
		DefaultSizeBuckets,
		"method", "path")

	// 活跃连接数
	ActiveConnections = Global.NewGaugeVec(
		"active_connections",
		"活跃连接数",
		"type")

	// MQTT 连接数
	MQTTConnections = Global.NewGauge(
		"mqtt_connections",
		"MQTT连接数")

	// MQTT 消息计数
	MQTTMessagesTotal = Global.NewCounterVec(
		"mqtt_messages_total",
		"MQTT消息总数",
		"direction", "topic")

	// 时序写入计数
	TimeseriesWritesTotal = Global.NewCounterVec(
		"timeseries_writes_total",
		"时序数据写入总数",
		"database", "table")

	// 时序写入延迟
	TimeseriesWriteDuration = Global.NewHistogramVec(
		"timeseries_write_duration_seconds",
		"时序数据写入延迟",
		DefaultDurationBuckets,
		"database")

	// 缓冲队列大小
	BufferQueueSize = Global.NewGaugeVec(
		"buffer_queue_size",
		"缓冲队列大小",
		"name")

	// 协程池指标
	GoroutinePoolRunning = Global.NewGaugeVec(
		"goroutine_pool_running",
		"协程池运行任务数",
		"name")

	GoroutinePoolQueued = Global.NewGaugeVec(
		"goroutine_pool_queued",
		"协程池排队任务数",
		"name")

	// 限流计数
	RateLimitTotal = Global.NewCounterVec(
		"rate_limit_total",
		"限流计数",
		"dimension", "key", "action")

	// 熔断器状态
	CircuitBreakerState = Global.NewGaugeVec(
		"circuit_breaker_state",
		"熔断器状态(0关闭/1打开/2半开)",
		"name")

	// 熔断器计数
	CircuitBreakerTotal = Global.NewCounterVec(
		"circuit_breaker_total",
		"熔断器事件计数",
		"name", "event")
)

// RecordHTTPRequest 记录HTTP请求
func RecordHTTPRequest(method, path, status string, duration float64, size float64) {
	HTTPRequestsTotal.WithLabelValues(method, path, status).Inc()
	HTTPRequestDuration.WithLabelValues(method, path).Observe(duration)
	HTTPResponseSize.WithLabelValues(method, path).Observe(size)
}

// RecordMQTTMessage 记录MQTT消息
func RecordMQTTMessage(direction, topic string) {
	MQTTMessagesTotal.WithLabelValues(direction, topic).Inc()
}

// RecordTimeseriesWrite 记录时序写入
func RecordTimeseriesWrite(database, table string, duration float64, count int) {
	TimeseriesWritesTotal.WithLabelValues(database, table).Add(float64(count))
	TimeseriesWriteDuration.WithLabelValues(database).Observe(duration)
}

// IncCounter 增加计数器
func IncCounter(counter prometheus.Counter) {
	counter.Inc()
}

// AddCounter 增加计数器值
func AddCounter(counter prometheus.Counter, value float64) {
	counter.Add(value)
}

// SetGauge 设置仪表值
func SetGauge(gauge prometheus.Gauge, value float64) {
	gauge.Set(value)
}

// IncGauge 增加仪表值
func IncGauge(gauge prometheus.Gauge) {
	gauge.Inc()
}

// DecGauge 减少仪表值
func DecGauge(gauge prometheus.Gauge) {
	gauge.Dec()
}

// ObserveHistogram 观察直方图值
func ObserveHistogram(hist prometheus.Histogram, value float64) {
	hist.Observe(value)
}
