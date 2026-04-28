// Package tracing 提供 OpenTelemetry 链路追踪功能
package tracing

import (
	"context"
	"fmt"

	"go.opentelemetry.io/otel"
	"go.opentelemetry.io/otel/attribute"
	"go.opentelemetry.io/otel/codes"
	"go.opentelemetry.io/otel/exporters/otlp/otlptrace/otlptracegrpc"
	"go.opentelemetry.io/otel/propagation"
	"go.opentelemetry.io/otel/sdk/resource"
	sdktrace "go.opentelemetry.io/otel/sdk/trace"
	semconv "go.opentelemetry.io/otel/semconv/v1.24.0"
	"go.opentelemetry.io/otel/trace"
)

// Config 追踪配置
type Config struct {
	Enabled  bool
	Service  string
	Endpoint string
	Sampler  float64 // 采样率 0-1
}

// Tracer 全局追踪器
type Tracer struct {
	tracer   trace.Tracer
	provider *sdktrace.TracerProvider
	enabled  bool
	service  string
}

var (
	globalTracer *Tracer
)

// Init 初始化追踪器
func Init(cfg Config) error {
	if !cfg.Enabled {
		globalTracer = &Tracer{enabled: false}
		return nil
	}

	// 创建 exporter
	exporter, err := otlptracegrpc.New(context.Background(),
		otlptracegrpc.WithEndpoint(cfg.Endpoint),
		otlptracegrpc.WithInsecure())
	if err != nil {
		return fmt.Errorf("创建trace exporter失败: %w", err)
	}

	// 创建资源
	res, err := resource.Merge(
		resource.Default(),
		resource.NewWithAttributes(
			semconv.SchemaURL,
			semconv.ServiceName(cfg.Service),
		))
	if err != nil {
		return fmt.Errorf("创建resource失败: %w", err)
	}

	// 创建采样器
	sampler := sdktrace.ParentBased(
		sdktrace.TraceIDRatioBased(cfg.Sampler))

	// 创建 TracerProvider
	provider := sdktrace.NewTracerProvider(
		sdktrace.WithBatcher(exporter),
		sdktrace.WithResource(res),
		sdktrace.WithSampler(sampler),
	)

	// 设置全局 TracerProvider
	otel.SetTracerProvider(provider)

	// 设置 propagator
	otel.SetTextMapPropagator(propagation.NewCompositeTextMapPropagator(
		propagation.TraceContext{},
		propagation.Baggage{},
	))

	globalTracer = &Tracer{
		tracer:   provider.Tracer(cfg.Service),
		provider: provider,
		enabled:  true,
		service:  cfg.Service,
	}

	return nil
}

// T 获取全局追踪器
func T() *Tracer {
	if globalTracer == nil {
		return &Tracer{enabled: false}
	}
	return globalTracer
}

// StartSpan 开始一个Span
func (t *Tracer) StartSpan(ctx context.Context, name string, opts ...trace.SpanStartOption) (context.Context, trace.Span) {
	if !t.enabled {
		return ctx, trace.SpanFromContext(ctx)
	}
	return t.tracer.Start(ctx, name, opts...)
}

// StartSpanFromContext 从上下文开始Span
func StartSpan(ctx context.Context, name string) (context.Context, trace.Span) {
	return T().StartSpan(ctx, name)
}

// SpanFromContext 从上下文获取Span
func SpanFromContext(ctx context.Context) trace.Span {
	return trace.SpanFromContext(ctx)
}

// SpanContextFromContext 从上下文获取SpanContext
func SpanContextFromContext(ctx context.Context) trace.SpanContext {
	return trace.SpanContextFromContext(ctx)
}

// IsSampled 判断是否被采样
func IsSampled(ctx context.Context) bool {
	return SpanContextFromContext(ctx).IsSampled()
}

// TraceID 获取TraceID
func TraceID(ctx context.Context) string {
	sc := SpanContextFromContext(ctx)
	if !sc.IsValid() {
		return ""
	}
	return sc.TraceID().String()
}

// SpanID 获取SpanID
func SpanID(ctx context.Context) string {
	sc := SpanContextFromContext(ctx)
	if !sc.IsValid() {
		return ""
	}
	return sc.SpanID().String()
}

// SetAttribute 设置Span属性
func SetAttribute(ctx context.Context, key string, value interface{}) {
	span := SpanFromContext(ctx)
	if span.IsRecording() {
		span.SetAttributes(attr(key, value))
	}
}

// SetAttributes 设置多个Span属性
func SetAttributes(ctx context.Context, attrs map[string]interface{}) {
	span := SpanFromContext(ctx)
	if span.IsRecording() {
		for k, v := range attrs {
			span.SetAttributes(attr(k, v))
		}
	}
}

// AddEvent 添加事件
func AddEvent(ctx context.Context, name string, attrs map[string]interface{}) {
	span := SpanFromContext(ctx)
	if span.IsRecording() {
		var spanAttrs []trace.EventOption
		for k, v := range attrs {
			spanAttrs = append(spanAttrs, trace.WithAttributes(attr(k, v)))
		}
		span.AddEvent(name, spanAttrs...)
	}
}

// RecordError 记录错误
func RecordError(ctx context.Context, err error) {
	span := SpanFromContext(ctx)
	if span.IsRecording() && err != nil {
		span.RecordError(err)
		span.SetStatus(codes.Error, err.Error())
	}
}

// SetStatus 设置状态
func SetStatus(ctx context.Context, code codes.Code, desc string) {
	span := SpanFromContext(ctx)
	if span.IsRecording() {
		span.SetStatus(code, desc)
	}
}

// EndSpan 结束Span
func EndSpan(span trace.Span) {
	if span != nil {
		span.End()
	}
}

// Propagate 传播追踪上下文（HTTP Header）
func Propagate(ctx context.Context, carrier propagation.TextMapCarrier) {
	otel.GetTextMapPropagator().Inject(ctx, carrier)
}

// Extract 提取追踪上下文（HTTP Header）
func Extract(ctx context.Context, carrier propagation.TextMapCarrier) context.Context {
	return otel.GetTextMapPropagator().Extract(ctx, carrier)
}

// Shutdown 关闭追踪器
func Shutdown(ctx context.Context) error {
	if globalTracer != nil && globalTracer.provider != nil {
		return globalTracer.provider.Shutdown(ctx)
	}
	return nil
}

// attribute 创建属性
func attr(key string, value interface{}) attribute.KeyValue {
	switch v := value.(type) {
	case string:
		return attribute.String(key, v)
	case int:
		return attribute.Int64(key, int64(v))
	case int64:
		return attribute.Int64(key, v)
	case float64:
		return attribute.Float64(key, v)
	case bool:
		return attribute.Bool(key, v)
	default:
		return attribute.String(key, fmt.Sprintf("%v", v))
	}
}

// HTTPHeaderCarrier HTTP Header carrier
type HTTPHeaderCarrier map[string]string

// Get 获取值
func (c HTTPHeaderCarrier) Get(key string) string {
	return c[key]
}

// Set 设置值
func (c HTTPHeaderCarrier) Set(key string, value string) {
	c[key] = value
}

// Keys 获取所有键
func (c HTTPHeaderCarrier) Keys() []string {
	keys := make([]string, 0, len(c))
	for k := range c {
		keys = append(keys, k)
	}
	return keys
}
