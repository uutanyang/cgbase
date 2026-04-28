'use client';

import React, { useState, useCallback } from 'react';

export interface Column {
  key: string;
  title: string;
  width?: number;
  sortable?: boolean;
  render?: (value: unknown, record: Record<string, unknown>) => React.ReactNode;
}

export interface ProgressiveTableProps {
  /** 列定义 */
  columns: Column[];
  /** 流式数据 */
  data?: Record<string, unknown>[];
  /** 是否正在加载 */
  loading?: boolean;
  /** 是否支持分页 */
  pagination?: {
    pageSize: number;
    total: number;
    onChange: (page: number) => void;
  };
  /** 行键 */
  rowKey?: string;
  /** 自定义样式 */
  className?: string;
}

/**
 * 渐进式加载表格
 *
 * <p>支持流式数据接收、渐进式渲染、分页、排序。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { ProgressiveTable } from '@cgbase/ui';
 *
 * const columns = [
 *   { key: 'name', title: '名称', sortable: true },
 *   { key: 'value', title: '数值' }
 * ];
 *
 * &lt;ProgressiveTable columns={columns} data={data} loading={isLoading} /&gt;
 * </pre>
 */
export function ProgressiveTable({
  columns,
  data = [],
  loading = false,
  pagination,
  rowKey = 'id',
  className = '',
}: ProgressiveTableProps) {
  const [sortField, setSortField] = useState<string>();
  const [sortOrder, setSortOrder] = useState<'asc' | 'desc'>();

  const handleSort = useCallback((field: string) => {
    const newOrder = sortField === field && sortOrder === 'asc' ? 'desc' : 'asc';
    setSortField(field);
    setSortOrder(newOrder);
  }, [sortField, sortOrder]);

  return (
    <div className={`cg-progressive-table ${className}`}>
      <table>
        <thead>
          <tr>
            {columns.map(col => (
              <th
                key={col.key}
                style={{ width: col.width }}
                onClick={() => col.sortable && handleSort(col.key)}
                className={col.sortable ? 'cg-progressive-table__th--sortable' : ''}
              >
                {col.title}
                {sortField === col.key && (
                  <span className="cg-progressive-table__sort-icon">
                    {sortOrder === 'asc' ? '↑' : '↓'}
                  </span>
                )}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {data.map((row, index) => (
            <tr key={String(row[rowKey]) || index} className={loading && index === data.length - 1 ? 'cg-progressive-table__row--loading' : ''}>
              {columns.map(col => (
                <td key={col.key}>
                  {col.render
                    ? col.render(row[col.key], row)
                    : String(row[col.key] ?? '')}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
      {loading && (
        <div className="cg-progressive-table__loading">
          <div className="cg-progressive-table__spinner" />
          <span>加载中...</span>
        </div>
      )}
      {pagination && (
        <div className="cg-progressive-table__pagination">
          <span>共 {pagination.total} 条</span>
          <button onClick={() => pagination.onChange(1)} disabled={true}>
            首页
          </button>
          <button onClick={() => pagination.onChange((pagination.total / pagination.pageSize) - 1)}>
            末页
          </button>
        </div>
      )}
      <style jsx>{`
        .cg-progressive-table {
          width: 100%;
          overflow-x: auto;
          border: 1px solid #e8e8e8;
          border-radius: 8px;
        }
        table {
          width: 100%;
          border-collapse: collapse;
        }
        th, td {
          padding: 12px 16px;
          text-align: left;
          border-bottom: 1px solid #e8e8e8;
        }
        th {
          background: #fafafa;
          font-weight: 600;
          position: sticky;
          top: 0;
          z-index: 1;
        }
        .cg-progressive-table__th--sortable {
          cursor: pointer;
          user-select: none;
        }
        .cg-progressive-table__th--sortable:hover {
          background: #f0f0f0;
        }
        .cg-progressive-table__sort-icon {
          margin-left: 4px;
          color: #0070f3;
        }
        .cg-progressive-table__row--loading {
          opacity: 0.5;
          animation: fadeIn 0.3s ease-in forwards;
        }
        @keyframes fadeIn {
          from { opacity: 0; }
          to { opacity: 1; }
        }
        .cg-progressive-table__loading {
          display: flex;
          align-items: center;
          justify-content: center;
          padding: 16px;
          color: #666;
        }
        .cg-progressive-table__spinner {
          width: 20px;
          height: 20px;
          border: 2px solid #e8e8e8;
          border-top-color: #0070f3;
          border-radius: 50%;
          animation: spin 0.8s linear infinite;
          margin-right: 8px;
        }
        @keyframes spin {
          to { transform: rotate(360deg); }
        }
        .cg-progressive-table__pagination {
          display: flex;
          align-items: center;
          justify-content: flex-end;
          padding: 12px 16px;
          gap: 8px;
          border-top: 1px solid #e8e8e8;
        }
        button {
          padding: 4px 12px;
          border: 1px solid #d9d9d9;
          border-radius: 4px;
          background: white;
          cursor: pointer;
        }
        button:hover:not(:disabled) {
          border-color: #0070f3;
          color: #0070f3;
        }
        button:disabled {
          opacity: 0.5;
          cursor: not-allowed;
        }
      `}</style>
    </div>
  );
}
