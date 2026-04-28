// Package utils 提供通用工具函数
package utils

import (
	"context"
	"fmt"
	"time"
)

// 时间格式常量
const (
	FormatDateTime     = "2006-01-02 15:04:05"
	FormatDate         = "2006-01-02"
	FormatTime         = "15:04:05"
	FormatDateTimeNano = "2006-01-02 15:04:05.999999999"
	FormatISO8601      = "2006-01-02T15:04:05Z07:00"
)

// FormatNow 格式化当前时间
func FormatNow(format string) string {
	return time.Now().Format(format)
}

// FormatDateTimeNow 格式化当前时间为标准格式
func FormatDateTimeNow() string {
	return time.Now().Format(FormatDateTime)
}

// ParseTime 解析时间字符串
func ParseTime(s string, format string) (time.Time, error) {
	return time.Parse(format, s)
}

// ParseDateTime 解析标准日期时间
func ParseDateTime(s string) (time.Time, error) {
	return time.Parse(FormatDateTime, s)
}

// ParseISO8601 解析ISO8601格式
func ParseISO8601(s string) (time.Time, error) {
	return time.Parse(time.RFC3339, s)
}

// TimeWindow 时间窗口
type TimeWindow struct {
	Start time.Time
	End   time.Time
}

// NewTimeWindow 创建时间窗口
func NewTimeWindow(start, end time.Time) *TimeWindow {
	return &TimeWindow{
		Start: start,
		End:   end,
	}
}

// NewTimeWindowFromDuration 从持续时间创建时间窗口
func NewTimeWindowFromDuration(end time.Time, d time.Duration) *TimeWindow {
	return &TimeWindow{
		Start: end.Add(-d),
		End:   end,
	}
}

// Contains 判断时间是否在窗口内
func (w *TimeWindow) Contains(t time.Time) bool {
	return t.After(w.Start) && t.Before(w.End) || t.Equal(w.Start) || t.Equal(w.End)
}

// Duration 获取窗口持续时间
func (w *TimeWindow) Duration() time.Duration {
	return w.End.Sub(w.Start)
}

// Split 将窗口分割成多个子窗口
func (w *TimeWindow) Split(interval time.Duration) []TimeWindow {
	var windows []TimeWindow
	start := w.Start

	for start.Before(w.End) {
		end := start.Add(interval)
		if end.After(w.End) {
			end = w.End
		}
		windows = append(windows, TimeWindow{
			Start: start,
			End:   end,
		})
		start = end
	}

	return windows
}

// String 格式化时间窗口
func (w *TimeWindow) String() string {
	return fmt.Sprintf("[%s, %s]",
		w.Start.Format(FormatDateTime),
		w.End.Format(FormatDateTime))
}

// SlidingWindow 滑动窗口
type SlidingWindow struct {
	size       time.Duration
	interval   time.Duration
	windows    []TimeWindow
	lastUpdate time.Time
}

// NewSlidingWindow 创建滑动窗口
func NewSlidingWindow(size, interval time.Duration) *SlidingWindow {
	now := time.Now()
	w := &SlidingWindow{
		size:       size,
		interval:   interval,
		lastUpdate: now,
	}

	// 初始化窗口
	numWindows := int(size / interval)
	w.windows = make([]TimeWindow, numWindows)
	for i := 0; i < numWindows; i++ {
		w.windows[i] = TimeWindow{
			Start: now.Add(-size + time.Duration(i)*interval),
			End:   now.Add(-size + time.Duration(i+1)*interval),
		}
	}

	return w
}

// Update 更新滑动窗口
func (w *SlidingWindow) Update() {
	now := time.Now()
	if now.Sub(w.lastUpdate) < w.interval {
		return
	}

	// 滑动窗口
	for i := 0; i < len(w.windows)-1; i++ {
		w.windows[i] = w.windows[i+1]
	}

	// 添加新窗口
	w.windows[len(w.windows)-1] = TimeWindow{
		Start: now.Add(-w.interval),
		End:   now,
	}
	w.lastUpdate = now
}

// Current 获取当前窗口
func (w *SlidingWindow) Current() *TimeWindow {
	w.Update()
	return &w.windows[len(w.windows)-1]
}

// All 获取所有窗口
func (w *SlidingWindow) All() []TimeWindow {
	w.Update()
	return w.windows
}

// InSameWindow 判断两个时间是否在同一窗口
func (w *SlidingWindow) InSameWindow(t1, t2 time.Time) bool {
	w.Update()
	for _, window := range w.windows {
		if window.Contains(t1) && window.Contains(t2) {
			return true
		}
	}
	return false
}

// NowUnixMilli 获取当前毫秒时间戳
func NowUnixMilli() int64 {
	return time.Now().UnixMilli()
}

// NowUnix 获取当前秒时间戳
func NowUnix() int64 {
	return time.Now().Unix()
}

// MillisToTime 毫秒时间戳转时间
func MillisToTime(millis int64) time.Time {
	return time.UnixMilli(millis)
}

// TimeToMillis 时间转毫秒时间戳
func TimeToMillis(t time.Time) int64 {
	return t.UnixMilli()
}

// SleepWithContext 带上下文的睡眠
func SleepWithContext(ctx context.Context, d time.Duration) error {
	select {
	case <-time.After(d):
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}
