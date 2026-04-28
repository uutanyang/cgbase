import { createRef, useRef, useEffect, useState, useCallback } from 'react';
import { CollabProvider } from '../CollabProvider';
import { DesignerDoc } from '../DesignerDoc';
import type * as Y from 'yjs';

export interface UseCollaborationOptions {
  /** WebSocket 服务器地址 */
  wsUrl: string;
  /** 文档 ID */
  docName: string;
  /** 用户信息 */
  user: {
    id: string;
    name: string;
    color: string;
  };
}

/**
 * 协同编辑 Hook
 *
 * <p>为 React 组件提供协同编辑能力。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { useCollaboration } from '@cgbase/collab';
 *
 * function Designer() {
 *   const { doc, nodes, connections, addNode, isConnected } = useCollaboration({
 *     wsUrl: 'ws://localhost:1234',
 *     docName: 'designer-123',
 *     user: { id: 'user1', name: '张三', color: '#0070f3' }
 *   });
 *
 *   return (
 *     <div>
 *       <p>连接状态: {isConnected ? '已连接' : '未连接'}</p>
 *       <button onClick={() => addNode({ id: '1', type: 'start', x: 100, y: 100, width: 80, height: 40, config: {} })}>
 *         添加节点
 *       </button>
 *     </div>
 *   );
 * }
 * </pre>
 */
export function useCollaboration(options: UseCollaborationOptions) {
  const [isConnected, setIsConnected] = useState(false);
  const [nodes, setNodes] = useState<Y.Array<any>>([]);
  const [connections, setConnections] = useState<Y.Array<any>>([]);
  const [onlineUsers, setOnlineUsers] = useState<Array<{ id: string; name: string; color: string }>>([]);

  const providerRef = useRef<CollabProvider | null>(null);
  const designerDocRef = useRef<DesignerDoc | null>(null);

  // 初始化协同连接
  useEffect(() => {
    const provider = new CollabProvider({
      ...options,
      onConnect: () => setIsConnected(true),
      onDisconnect: () => setIsConnected(false),
      onStatusChange: (status) => {
        setIsConnected(status === 'connected');
      },
    });

    const designerDoc = new DesignerDoc(provider.doc);

    providerRef.current = provider;
    designerDocRef.current = designerDoc;

    // 监听节点变化
    const nodesArray = designerDoc.getNodes();
    const handleNodesChange = () => {
      setNodes(nodesArray.toArray());
    };
    nodesArray.observeDeep(handleNodesChange);

    // 监听连线变化
    const connectionsArray = designerDoc.getConnections();
    const handleConnectionsChange = () => {
      setConnections(connectionsArray.toArray());
    };
    connectionsArray.observeDeep(handleConnectionsChange);

    // 监听在线用户
    const handleUsersChange = () => {
      setOnlineUsers(provider.getConnectedUsers());
    };
    provider.provider.awareness.on('change', handleUsersChange);

    // 初始加载
    handleNodesChange();
    handleConnectionsChange();
    handleUsersChange();

    return () => {
      nodesArray.unobserveDeep(handleNodesChange);
      connectionsArray.unobserveDeep(handleConnectionsChange);
      provider.provider.awareness.off('change', handleUsersChange);
      provider.destroy();
    };
  }, [options.wsUrl, options.docName]);

  // 添加节点
  const addNode = useCallback((node: any) => {
    designerDocRef.current?.addNode(node);
  }, []);

  // 更新节点
  const updateNode = useCallback((nodeId: string, updates: Partial<any>) => {
    designerDocRef.current?.updateNode(nodeId, updates);
  }, []);

  // 删除节点
  const removeNode = useCallback((nodeId: string) => {
    designerDocRef.current?.removeNode(nodeId);
  }, []);

  // 添加连线
  const addConnection = useCallback((connection: any) => {
    designerDocRef.current?.addConnection(connection);
  }, []);

  // 删除连线
  const removeConnection = useCallback((connectionId: string) => {
    designerDocRef.current?.removeConnection(connectionId);
  }, []);

  return {
    doc: designerDocRef.current,
    nodes,
    connections,
    onlineUsers,
    isConnected,
    addNode,
    updateNode,
    removeNode,
    addConnection,
    removeConnection,
  };
}
