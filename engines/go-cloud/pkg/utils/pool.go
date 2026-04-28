// Package utils 提供通用工具函数
// 包括协程池、并发控制、ID生成、时间处理等
package utils

import (
	"context"
	"sync"
	"sync/atomic"
)

// GoroutinePool 协程池
type GoroutinePool struct {
	workers    int
	taskQueue  chan func()
	wg         sync.WaitGroup
	ctx        context.Context
	cancel     context.CancelFunc
	running    atomic.Int32
	maxQueue   int
}

// PoolConfig 协程池配置
type PoolConfig struct {
	Workers   int // 工作协程数
	MaxQueue  int // 最大队列长度
}

// NewGoroutinePool 创建协程池
func NewGoroutinePool(cfg PoolConfig) *GoroutinePool {
	ctx, cancel := context.WithCancel(context.Background())

	if cfg.Workers <= 0 {
		cfg.Workers = 10
	}
	if cfg.MaxQueue <= 0 {
		cfg.MaxQueue = 1000
	}

	p := &GoroutinePool{
		workers:   cfg.Workers,
		taskQueue: make(chan func(), cfg.MaxQueue),
		ctx:       ctx,
		cancel:    cancel,
		maxQueue:  cfg.MaxQueue,
	}

	// 启动工作协程
	for i := 0; i < cfg.Workers; i++ {
		go p.worker()
	}

	return p
}

// worker 工作协程
func (p *GoroutinePool) worker() {
	for {
		select {
		case <-p.ctx.Done():
			return
		case task, ok := <-p.taskQueue:
			if !ok {
				return
			}
			p.running.Add(1)
			p.wg.Add(1)
			func() {
				defer p.wg.Done()
				defer p.running.Add(-1)
				task()
			}()
		}
	}
}

// Submit 提交任务
func (p *GoroutinePool) Submit(task func()) error {
	select {
	case p.taskQueue <- task:
		return nil
	case <-p.ctx.Done():
		return context.Canceled
	default:
		// 队列满，阻塞等待
		p.taskQueue <- task
		return nil
	}
}

// SubmitWithContext 带上下文提交任务
func (p *GoroutinePool) SubmitWithContext(ctx context.Context, task func()) error {
	select {
	case p.taskQueue <- task:
		return nil
	case <-ctx.Done():
		return ctx.Err()
	case <-p.ctx.Done():
		return context.Canceled
	}
}

// Running 获取正在运行的任务数
func (p *GoroutinePool) Running() int {
	return int(p.running.Load())
}

// Queued 获取队列中的任务数
func (p *GoroutinePool) Queued() int {
	return len(p.taskQueue)
}

// Wait 等待所有任务完成
func (p *GoroutinePool) Wait() {
	p.wg.Wait()
}

// Stop 停止协程池
func (p *GoroutinePool) Stop() {
	p.cancel()
	close(p.taskQueue)
	p.wg.Wait()
}

// GracefulStop 优雅停止
func (p *GoroutinePool) GracefulStop(ctx context.Context) error {
	p.cancel()
	close(p.taskQueue)

	done := make(chan struct{})
	go func() {
		p.wg.Wait()
		close(done)
	}()

	select {
	case <-done:
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}

// Semaphore 并发信号量
type Semaphore struct {
	sem chan struct{}
}

// NewSemaphore 创建信号量
func NewSemaphore(n int) *Semaphore {
	return &Semaphore{
		sem: make(chan struct{}, n),
	}
}

// Acquire 获取信号量
func (s *Semaphore) Acquire(ctx context.Context) error {
	select {
	case s.sem <- struct{}{}:
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}

// Release 释放信号量
func (s *Semaphore) Release() {
	select {
	case <-s.sem:
	default:
	}
}

// TryAcquire 尝试获取信号量（不阻塞）
func (s *Semaphore) TryAcquire() bool {
	select {
	case s.sem <- struct{}{}:
		return true
	default:
		return false
	}
}

// Available 获取可用信号量数
func (s *Semaphore) Available() int {
	return cap(s.sem) - len(s.sem)
}