'use client';

import React, { useEffect, useRef, useState } from 'react';
import ReactECharts from 'echarts-for-react';
import type { EChartsOption } from 'echarts';

export interface DynamicChartProps {
  /** AI 生成的图表配置 */
  option?: EChartsOption;
  /** 图表宽度 */
  width?: string | number;
  /** 图表高度 */
  height?: string | number;
  /** 是否显示加载动画 */
  loading?: boolean;
  /** 主题 */
  theme?: 'light' | 'dark' | 'custom';
  /** 自定义样式 */
  className?: string;
  /** 图表渲染完成回调 */
  onRendered?: () => void;
}

/**
 * 动态 ECharts 图表框
 *
 * <p>AI 生成图表配置，动态渲染 ECharts 图表。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { DynamicChart } from '@cgbase/ui';
 *
 * // AI 生成的配置
 * const option = {
 *   xAxis: { type: 'category', data: ['Mon', 'Tue', 'Wed'] },
 *   yAxis: { type: 'value' },
 *   series: [{ data: [120, 200, 150], type: 'line' }]
 * };
 *
 * &lt;DynamicChart option={option} height={400} /&gt;
 * </pre>
 */
export function DynamicChart({
  option,
  width = '100%',
  height = 400,
  loading = false,
  theme = 'light',
  className = '',
  onRendered,
}: DynamicChartProps) {
  const chartRef = useRef<ReactECharts>(null);
  const [isReady, setIsReady] = useState(false);

  useEffect(() => {
    if (option && !loading) {
      setIsReady(true);
      onRendered?.();
    }
  }, [option, loading]);

  if (loading || !option) {
    return (
      <div className={`cg-dynamic-chart cg-dynamic-chart--loading ${className}`} style={{ height }}>
        <div className="cg-dynamic-chart__skeleton" />
        <style jsx>{`
          .cg-dynamic-chart {
            position: relative;
            border-radius: 8px;
            overflow: hidden;
            background: #f5f5f5;
          }
          .cg-dynamic-chart__skeleton {
            width: 100%;
            height: 100%;
            background: linear-gradient(90deg, #f0f0f0 25%, #e0e0e0 50%, #f0f0f0 75%);
            background-size: 200% 100%;
            animation: shimmer 1.5s infinite;
          }
          @keyframes shimmer {
            0% { background-position: 200% 0; }
            100% { background-position: -200% 0; }
          }
        `}</style>
      </div>
    );
  }

  return (
    <div className={`cg-dynamic-chart ${className}`}>
      <ReactECharts
        ref={chartRef}
        option={option}
        style={{ width, height }}
        theme={theme}
        onChartReady={() => setIsReady(true)}
      />
    </div>
  );
}
