import * as Y from 'yjs';

export interface DesignerNode {
  id: string;
  type: string;
  x: number;
  y: number;
  width: number;
  height: number;
  config: Record<string, unknown>;
}

export interface DesignerConnection {
  id: string;
  sourceId: string;
  targetId: string;
  config?: Record<string, unknown>;
}

/**
 * 设计器文档结构
 *
 * <p>定义表单/流程设计器的 Y.Doc 结构。</p>
 */
export class DesignerDoc {
  private doc: Y.Doc;

  constructor(doc?: Y.Doc) {
    this.doc = doc || new Y.Doc();
  }

  /**
   * 获取节点数组
   */
  getNodes(): Y.Array<DesignerNode> {
    return this.doc.getArray('nodes');
  }

  /**
   * 获取连线数组
   */
  getConnections(): Y.Array<DesignerConnection> {
    return this.doc.getArray('connections');
  }

  /**
   * 获取画布配置
   */
  getCanvasConfig(): Y.Map<unknown> {
    return this.doc.getMap('canvas');
  }

  /**
   * 添加节点
   */
  addNode(node: DesignerNode) {
    const nodes = this.getNodes();
    nodes.push([node]);
  }

  /**
   * 更新节点
   */
  updateNode(nodeId: string, updates: Partial<DesignerNode>) {
    const nodes = this.getNodes();
    const index = nodes.toArray().findIndex(n => n.id === nodeId);
    if (index >= 0) {
      nodes.delete(index, 1);
      nodes.insert(index, [{ ...nodes.get(index), ...updates }]);
    }
  }

  /**
   * 删除节点
   */
  removeNode(nodeId: string) {
    const nodes = this.getNodes();
    const index = nodes.toArray().findIndex(n => n.id === nodeId);
    if (index >= 0) {
      nodes.delete(index, 1);
    }

    // 同时删除相关连线
    const connections = this.getConnections();
    const toRemove: number[] = [];
    connections.toArray().forEach((conn, idx) => {
      if (conn.sourceId === nodeId || conn.targetId === nodeId) {
        toRemove.push(idx);
      }
    });
    toRemove.reverse().forEach(idx => connections.delete(idx, 1));
  }

  /**
   * 添加连线
   */
  addConnection(connection: DesignerConnection) {
    const connections = this.getConnections();
    connections.push([connection]);
  }

  /**
   * 删除连线
   */
  removeConnection(connectionId: string) {
    const connections = this.getConnections();
    const index = connections.toArray().findIndex(c => c.id === connectionId);
    if (index >= 0) {
      connections.delete(index, 1);
    }
  }

  /**
   * 获取原始 Y.Doc
   */
  getRawDoc(): Y.Doc {
    return this.doc;
  }

  /**
   * 导出 JSON
   */
  exportJson(): { nodes: DesignerNode[]; connections: DesignerConnection[] } {
    return {
      nodes: this.getNodes().toArray(),
      connections: this.getConnections().toArray(),
    };
  }

  /**
   * 导入 JSON
   */
  importJson(data: { nodes: DesignerNode[]; connections: DesignerConnection[] }) {
    this.doc.transact(() => {
      const nodes = this.getNodes();
      const connections = this.getConnections();
      nodes.delete(0, nodes.length);
      connections.delete(0, connections.length);
      nodes.push(data.nodes);
      connections.push(data.connections);
    });
  }
}
