'use client';

import { StreamingText, DynamicChart, ProgressiveTable, VoiceWaveform } from '@cgbase/ui';
import { useStreamingText } from '@cgbase/ui/hooks/useStreamingText';
import { Suspense } from 'react';

/**
 * 首页 - 流式 SSR 示例
 *
 * <p>采用 Suspense 边界流式渲染：先吐骨架与导航，
 * 数据就绪一个图表流式推送一个。</p>
 */
export default function HomePage() {
  const { content, isLoading, handleSend } = useStreamingText({
    api: '/api/chat',
  });

  return (
    <main className="cg-home">
      <header className="cg-home__header">
        <h1>CGBase 能碳与自然资源一体化平台</h1>
        <p>五语言多模态 AI 原生底座</p>
      </header>

      <section className="cg-home__content">
        {/* AI 对话区域 */}
        <section className="cg-home__chat">
          <h2>AI 智能助手</h2>
          <div className="cg-home__chat-messages">
            <Suspense fallback={<ChatSkeleton />}>
              <StreamingText
                content={content}
                markdown
                typewriter
              />
            </Suspense>
          </div>
          <ChatInput onSend={handleSend} isLoading={isLoading} />
        </section>

        {/* 数据大屏区域 - 流式推送 */}
        <section className="cg-home__dashboard">
          <h2>数据大屏</h2>
          <div className="cg-home__dashboard-grid">
            <Suspense fallback={<ChartSkeleton title="碳排放趋势" />}>
              <DynamicChart
                option={{
                  title: { text: '碳排放趋势', left: 'center' },
                  xAxis: { type: 'category', data: ['1月', '2月', '3月', '4月', '5月', '6月'] },
                  yAxis: { type: 'value' },
                  series: [{
                    data: [120, 200, 150, 80, 70, 110],
                    type: 'line',
                    smooth: true,
                  }],
                }}
                height={300}
              />
            </Suspense>

            <Suspense fallback={<ChartSkeleton title="能耗分布" />}>
              <DynamicChart
                option={{
                  title: { text: '能耗分布', left: 'center' },
                  series: [{
                    type: 'pie',
                    radius: '60%',
                    data: [
                      { value: 1048, name: '电力' },
                      { value: 735, name: '天然气' },
                      { value: 580, name: '煤炭' },
                      { value: 484, name: '其他' },
                    ],
                  }],
                }}
                height={300}
              />
            </Suspense>
          </div>
        </section>

        {/* 数据表格 - 渐进式加载 */}
        <section className="cg-home__table">
          <h2>实时数据</h2>
          <Suspense fallback={<TableSkeleton />}>
            <ProgressiveTable
              columns={[
                { key: 'name', title: '企业名称', sortable: true },
                { key: 'carbon', title: '碳排放量 (吨)', sortable: true },
                { key: 'energy', title: '能耗 (吨标煤)', sortable: true },
                { key: 'status', title: '状态' },
              ]}
              data={[
                { id: 1, name: '企业A', carbon: 1200, energy: 500, status: '正常' },
                { id: 2, name: '企业B', carbon: 800, energy: 350, status: '正常' },
                { id: 3, name: '企业C', carbon: 1500, energy: 620, status: '预警' },
              ]}
            />
          </Suspense>
        </section>
      </section>

      <style jsx>{`
        .cg-home {
          max-width: 1200px;
          margin: 0 auto;
          padding: 24px;
        }
        .cg-home__header {
          text-align: center;
          margin-bottom: 48px;
        }
        .cg-home__header h1 {
          font-size: 28px;
          color: #333;
          margin-bottom: 8px;
        }
        .cg-home__header p {
          color: #666;
          font-size: 16px;
        }
        .cg-home__content {
          display: flex;
          flex-direction: column;
          gap: 32px;
        }
        .cg-home__chat {
          background: white;
          border-radius: 12px;
          padding: 24px;
          box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
        }
        .cg-home__chat h2 {
          font-size: 20px;
          margin-bottom: 16px;
          color: #333;
        }
        .cg-home__chat-messages {
          min-height: 200px;
          padding: 16px;
          background: #f8f9fa;
          border-radius: 8px;
          margin-bottom: 16px;
        }
        .cg-home__dashboard {
          background: white;
          border-radius: 12px;
          padding: 24px;
          box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
        }
        .cg-home__dashboard h2 {
          font-size: 20px;
          margin-bottom: 16px;
          color: #333;
        }
        .cg-home__dashboard-grid {
          display: grid;
          grid-template-columns: repeat(2, 1fr);
          gap: 16px;
        }
        .cg-home__table {
          background: white;
          border-radius: 12px;
          padding: 24px;
          box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
        }
        .cg-home__table h2 {
          font-size: 20px;
          margin-bottom: 16px;
          color: #333;
        }
        @media (max-width: 768px) {
          .cg-home__dashboard-grid {
            grid-template-columns: 1fr;
          }
        }
      `}</style>
    </main>
  );
}

/**
 * 聊天输入组件
 */
function ChatInput({ onSend, isLoading }: { onSend: (msg: string) => void; isLoading: boolean }) {
  const [input, setInput] = useState('');

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (input.trim() && !isLoading) {
      onSend(input);
      setInput('');
    }
  };

  return (
    <form onSubmit={handleSubmit} className="cg-chat-input">
      <input
        type="text"
        value={input}
        onChange={(e) => setInput(e.target.value)}
        placeholder="输入您的问题..."
        disabled={isLoading}
      />
      <button type="submit" disabled={isLoading}>
        {isLoading ? '发送中...' : '发送'}
      </button>
      <style jsx>{`
        .cg-chat-input {
          display: flex;
          gap: 8px;
        }
        input {
          flex: 1;
          padding: 12px 16px;
          border: 1px solid #e8e8e8;
          border-radius: 8px;
          font-size: 14px;
          outline: none;
        }
        input:focus {
          border-color: #0070f3;
        }
        button {
          padding: 12px 24px;
          background: #0070f3;
          color: white;
          border: none;
          border-radius: 8px;
          cursor: pointer;
          font-size: 14px;
        }
        button:hover:not(:disabled) {
          background: #0051a8;
        }
        button:disabled {
          opacity: 0.5;
          cursor: not-allowed;
        }
      `}</style>
    </form>
  );
}

/**
 * 骨架屏组件
 */
function ChatSkeleton() {
  return (
    <div className="chat-skeleton">
      <div className="skeleton-line" style={{ width: '80%' }} />
      <div className="skeleton-line" style={{ width: '60%' }} />
      <div className="skeleton-line" style={{ width: '90%' }} />
      <style jsx>{`
        .chat-skeleton {
          padding: 16px;
        }
        .skeleton-line {
          height: 16px;
          background: linear-gradient(90deg, #f0f0f0 25%, #e0e0e0 50%, #f0f0f0 75%);
          background-size: 200% 100%;
          animation: shimmer 1.5s infinite;
          border-radius: 4px;
          margin-bottom: 8px;
        }
        @keyframes shimmer {
          0% { background-position: 200% 0; }
          100% { background-position: -200% 0; }
        }
      `}</style>
    </div>
  );
}

function ChartSkeleton({ title }: { title: string }) {
  return (
    <div className="chart-skeleton">
      <div className="skeleton-title">{title}</div>
      <div className="skeleton-chart" />
      <style jsx>{`
        .chart-skeleton {
          background: #f8f9fa;
          border-radius: 8px;
          padding: 16px;
          height: 300px;
          display: flex;
          flex-direction: column;
        }
        .skeleton-title {
          height: 20px;
          width: 100px;
          background: linear-gradient(90deg, #f0f0f0 25%, #e0e0e0 50%, #f0f0f0 75%);
          background-size: 200% 100%;
          animation: shimmer 1.5s infinite;
          border-radius: 4px;
          margin-bottom: 16px;
        }
        .skeleton-chart {
          flex: 1;
          background: linear-gradient(90deg, #f0f0f0 25%, #e0e0e0 50%, #f0f0f0 75%);
          background-size: 200% 100%;
          animation: shimmer 1.5s infinite;
          border-radius: 4px;
        }
        @keyframes shimmer {
          0% { background-position: 200% 0; }
          100% { background-position: -200% 0; }
        }
      `}</style>
    </div>
  );
}

function TableSkeleton() {
  return (
    <div className="table-skeleton">
      {Array.from({ length: 5 }).map((_, i) => (
        <div key={i} className="skeleton-row">
          <div className="skeleton-cell" style={{ width: '30%' }} />
          <div className="skeleton-cell" style={{ width: '20%' }} />
          <div className="skeleton-cell" style={{ width: '20%' }} />
          <div className="skeleton-cell" style={{ width: '15%' }} />
        </div>
      ))}
      <style jsx>{`
        .table-skeleton {
          padding: 16px;
        }
        .skeleton-row {
          display: flex;
          gap: 16px;
          margin-bottom: 12px;
        }
        .skeleton-cell {
          height: 20px;
          background: linear-gradient(90deg, #f0f0f0 25%, #e0e0e0 50%, #f0f0f0 75%);
          background-size: 200% 100%;
          animation: shimmer 1.5s infinite;
          border-radius: 4px;
        }
        @keyframes shimmer {
          0% { background-position: 200% 0; }
          100% { background-position: -200% 0; }
        }
      `}</style>
    </div>
  );
}
