/**
 * CGBase A11y - 适老化与无障碍 (TS-09)
 *
 * <p>严格遵循 WCAG 2.1 AA 级标准，服务端根据设置直接返回"大字版、语音朗读版"HTML。</p>
 *
 * <h2>功能模块</h2>
 *
 * <table>
 *   <tr><th>模块</th><th>功能</th></tr>
 *   <tr><td>A11yProvider</td><td>无障碍上下文提供者</td></tr>
 *   <tr><td>LargeText</td><td>大字版模式</td></tr>
 *   <tr><td>TextToSpeech</td><td>语音朗读</td></tr>
 *   <tr><td>KeyboardNav</td><td>键盘导航</td></tr>
 * </table>
 *
 * <h2>合规标准</h2>
 *
 * <ul>
 *   <li>WCAG 2.1 AA 级</li>
 *   <li>GB/T 37668-2019 (信息技术 互联网内容无障碍可访问性技术要求)</li>
 * </ul>
 *
 * @author CGBase Team
 * @since 0.1.0
 */

export { A11yProvider, useA11y } from './A11yProvider';
export { LargeText } from './LargeText';
export { TextToSpeech } from './TextToSpeech';
export { KeyboardNav } from './KeyboardNav';
export { withA11y } from './hoc/withA11y';
