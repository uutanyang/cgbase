/**
 * CGBase UI - Streaming AI UI 组件库 (TS-04)
 *
 * <p>基于 Vercel AI SDK 封装：流式打字机文本框、动态生成的 ECharts 图表框、
 * 渐进式加载表格、语音输入波动图。</p>
 *
 * <h2>组件列表</h2>
 *
 * <table>
 *   <tr><th>组件</th><th>功能</th></tr>
 *   <tr><td>StreamingText</td><td>流式打字机文本框</td></tr>
 *   <tr><td>DynamicChart</td><td>动态 ECharts 图表框</td></tr>
 *   <tr><td>ProgressiveTable</td><td>渐进式加载表格</td></tr>
 *   <tr><td>VoiceWaveform</td><td>语音输入波动图</td></tr>
 * </table>
 *
 * <h2>性能指标</h2>
 *
 * <table>
 *   <tr><th>指标</th><th>目标</th></tr>
 *   <tr><td>AI TTFT (首字输出延迟)</td><td>≤ 800ms</td></tr>
 *   <tr><td>流式渲染帧率</td><td>≥ 60fps</td></tr>
 * </table>
 *
 * @author CGBase Team
 * @since 0.1.0
 */

export { StreamingText } from './StreamingText';
export { DynamicChart } from './DynamicChart';
export { ProgressiveTable } from './ProgressiveTable';
export { VoiceWaveform } from './VoiceWaveform';
export { useStreamingText } from './hooks/useStreamingText';
export { useDynamicChart } from './hooks/useDynamicChart';
export { ThemeProvider, useTheme } from './theme';
