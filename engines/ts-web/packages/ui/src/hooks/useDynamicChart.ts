import { useState, useCallback } from 'react';
import type { EChartsOption } from 'echarts';

export interface UseDynamicChartOptions {
  /** 初始配置 */
  initialOption?: EChartsOption;
  /** AI 生成配置回调 */
  generateOption?: (prompt: string) => Promise<EChartsOption>;
}

/**
 * 动态图表 Hook
 *
 * <p>AI 生成图表配置，动态渲染。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { useDynamicChart } from '@cgbase/ui';
 *
 * const { option, isLoading, generateChart } = useDynamicChart({
 *   generateOption: async (prompt) => {
 *     const res = await fetch('/api/chart/generate', {
 *       method: 'POST',
 *       body: JSON.stringify({ prompt })
 *     });
 *     return res.json();
 *   }
 * });
 *
 * generateChart('展示本月销售趋势');
 * </pre>
 */
export function useDynamicChart(options: UseDynamicChartOptions = {}) {
  const {
    initialOption,
    generateOption,
  } = options;

  const [option, setOption] = useState<EChartsOption | undefined>(initialOption);
  const [isLoading, setIsLoading] = useState(false);
  const [error, setError] = useState<Error | null>(null);

  const generateChart = useCallback(async (prompt: string) => {
    if (!generateOption) {
      console.warn('generateOption callback is required');
      return;
    }

    setIsLoading(true);
    setError(null);

    try {
      const chartOption = await generateOption(prompt);
      setOption(chartOption);
    } catch (err) {
      setError(err as Error);
    } finally {
      setIsLoading(false);
    }
  }, [generateOption]);

  const updateOption = useCallback((newOption: EChartsOption) => {
    setOption(newOption);
  }, []);

  return {
    option,
    isLoading,
    error,
    generateChart,
    updateOption,
    setOption,
  };
}
