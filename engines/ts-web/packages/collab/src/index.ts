/**
 * CGBase Collab - CRDT 多人协同设计器 (TS-08)
 *
 * <p>基于 Yjs 实现零代码表单/流程设计器协同编辑，
 * 多人同时拖拽修改，基于数学算法自动合并冲突，无需加锁。</p>
 *
 * <h2>功能模块</h2>
 *
 * <table>
 *   <tr><th>模块</th><th>功能</th></tr>
 *   <tr><td>CollabProvider</td><td>协同连接提供者</td></tr>
 *   <tr><td>DesignerDoc</td><td>设计器文档结构</td></tr>
 *   <tr><td>CursorOverlay</td><td>协同光标显示</td></tr>
 * </table>
 *
 * @author CGBase Team
 * @since 0.1.0
 */

export { CollabProvider } from './CollabProvider';
export { DesignerDoc } from './DesignerDoc';
export { CursorOverlay } from './CursorOverlay';
export { useCollaboration } from './hooks/useCollaboration';
