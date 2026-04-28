// Package utils 提供通用工具函数
package utils

import (
	"crypto/rand"
	"encoding/hex"
	"fmt"
	"sync/atomic"
	"time"
)

var (
	//机器ID（可配置）
	machineID uint64 = 1
	// 序列号
	sequence uint64
	// 上次时间戳
	lastTimestamp uint64
)

// IDConfig ID生成配置
type IDConfig struct {
	MachineID uint64
}

// InitID 初始化ID生成器
func InitID(cfg IDConfig) {
	if cfg.MachineID > 0 && cfg.MachineID < 1024 {
		machineID = cfg.MachineID
	}
}

// GenerateID 生成唯一ID（类似Snowflake）
// 格式：时间戳(41bit) + 机器ID(10bit) + 序列号(12bit)
func GenerateID() uint64 {
	now := uint64(time.Now().UnixMilli())

	for {
		last := atomic.LoadUint64(&lastTimestamp)
		seq := atomic.LoadUint64(&sequence)

		if now == last {
			// 同一毫秒内，增加序列号
			newSeq := (seq + 1) & 0xFFF // 12bit
			if newSeq == 0 {
				// 序列号溢出，等待下一毫秒
				time.Sleep(time.Millisecond)
				now = uint64(time.Now().UnixMilli())
				continue
			}
			if atomic.CompareAndSwapUint64(&sequence, seq, newSeq) &&
				atomic.CompareAndSwapUint64(&lastTimestamp, last, now) {
				return (now << 22) | (machineID << 12) | newSeq
			}
		} else {
			// 新毫秒，重置序列号
			if atomic.CompareAndSwapUint64(&lastTimestamp, last, now) {
				atomic.StoreUint64(&sequence, 0)
				return (now << 22) | (machineID << 12) | 0
			}
		}
	}
}

// GenerateIDString 生成字符串ID
func GenerateIDString() string {
	return fmt.Sprintf("%d", GenerateID())
}

// GenerateUUID 生成UUID（随机）
func GenerateUUID() string {
	b := make([]byte, 16)
	rand.Read(b)
	return fmt.Sprintf("%08x-%04x-%04x-%04x-%12x",
		b[0:4], b[4:6], b[6:8], b[8:10], b[10:16])
}

// GenerateShortID 生成短ID（16字节随机）
func GenerateShortID() string {
	b := make([]byte, 8)
	rand.Read(b)
	return hex.EncodeToString(b)
}

// GenerateTraceID 生成TraceID（32字节）
func GenerateTraceID() string {
	b := make([]byte, 16)
	rand.Read(b)
	return hex.EncodeToString(b)
}

// GenerateSpanID 生成SpanID（16字节）
func GenerateSpanID() string {
	b := make([]byte, 8)
	rand.Read(b)
	return hex.EncodeToString(b)
}