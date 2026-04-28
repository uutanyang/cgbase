import * as Y from 'yjs';
import { WebsocketProvider } from 'y-websocket';

export interface CollabProviderOptions {
  /** WebSocket 服务器地址 */
  wsUrl: string;
  /** 文档 ID */
  docName: string;
  /** 用户信息 */
  user?: {
    id: string;
    name: string;
    color: string;
  };
  /** 连接回调 */
  onConnect?: () => void;
  /** 断开回调 */
  onDisconnect?: () => void;
  /** 状态变化回调 */
  onStatusChange?: (status: 'connected' | 'disconnected' | 'syncing') => void;
}

/**
 * 协同连接提供者
 *
 * <p>基于 Yjs WebSocket Provider 实现多人实时协同。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { CollabProvider } from '@cgbase/collab';
 *
 * const provider = new CollabProvider({
 *   wsUrl: 'ws://localhost:1234',
 *   docName: 'designer-123',
 *   user: { id: 'user1', name: '张三', color: '#0070f3' }
 * });
 *
 * const doc = provider.doc;
 * const nodes = doc.getArray('nodes');
 * nodes.observe((event) => {
 *   console.log('节点变化:', event);
 * });
 * </pre>
 */
export class CollabProvider {
  public doc: Y.Doc;
  public provider: WebsocketProvider;
  public awareness: any;

  private options: CollabProviderOptions;

  constructor(options: CollabProviderOptions) {
    this.options = options;
    this.doc = new Y.Doc();

    // 创建 WebSocket Provider
    this.provider = new WebsocketProvider(options.wsUrl, options.docName, this.doc);

    // 设置用户信息
    if (options.user) {
      this.provider.awareness.setLocalStateField('user', options.user);
    }

    // 监听连接状态
    this.provider.on('status', (event: { status: string }) => {
      const status = event.status as 'connected' | 'disconnected' | 'syncing';
      options.onStatusChange?.(status);
    });

    this.provider.on('sync', (isSynced: boolean) => {
      if (isSynced) {
        options.onConnect?.();
      }
    });

    this.provider.on('disconnect', () => {
      options.onDisconnect?.();
    });
  }

  /**
   * 销毁连接
   */
  destroy() {
    this.provider.destroy();
    this.doc.destroy();
  }

  /**
   * 获取在线用户列表
   */
  getConnectedUsers(): Array<{ id: string; name: string; color: string }> {
    const users: Array<{ id: string; name: string; color: string }> = [];
    this.provider.awareness.getStates().forEach((state: any, clientID: number) => {
      if (state.user) {
        users.push(state.user);
      }
    });
    return users;
  }
}
