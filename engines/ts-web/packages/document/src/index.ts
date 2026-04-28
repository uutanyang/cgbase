/**
 * CGBase Document - 国标公文与现代文档引擎 (TS-07)
 *
 * <p>基于 PDFKit/Puppeteer 替代 PHP。纯代码实现《GB/T 9704》红头文件排版
 * （版头/版记/骑缝章精准定位），支持 HTML 邮件内嵌排版。</p>
 *
 * <h2>功能模块</h2>
 *
 * <table>
 *   <tr><th>模块</th><th>功能</th></tr>
 *   <tr><td>RedHeaderDoc</td><td>GB/T 9704 红头文件</td></tr>
 *   <tr><td>SealRenderer</td><td>骑缝章渲染</td></tr>
 *   <tr><td>HtmlEmail</td><td>HTML 邮件排版</td></tr>
 * </table>
 *
 * @author CGBase Team
 * @since 0.1.0
 */

export { RedHeaderDoc } from './RedHeaderDoc';
export { SealRenderer } from './SealRenderer';
export { HtmlEmailRenderer } from './HtmlEmailRenderer';
