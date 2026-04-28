import React, { useEffect, useCallback, useRef } from 'react';

export interface KeyboardNavProps {
  /** 快捷键配置 */
  shortcuts?: Record<string, () => void>;
  /** 是否启用 Tab 导航 */
  enableTabNav?: boolean;
  /** 自定义样式 */
  className?: string;
}

/**
 * 键盘导航组件
 *
 * <p>提供键盘导航支持，包括 Tab 顺序优化、快捷键支持。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { KeyboardNav } from '@cgbase/a11y';
 *
 * &lt;KeyboardNav
 *   shortcuts={{
 *     'Alt+1': () => navigateTo('home'),
 *     'Alt+2': () => navigateTo('tasks'),
 *     'Escape': () => closeModal()
 *   }}
 * /&gt;
 * </pre>
 */
export function KeyboardNav({
  shortcuts = {},
  enableTabNav = true,
  className = '',
}: KeyboardNavProps) {
  const shortcutsRef = useRef(shortcuts);

  useEffect(() => {
    shortcutsRef.current = shortcuts;
  }, [shortcuts]);

  const handleKeyDown = useCallback((event: KeyboardEvent) => {
    // 构建快捷键标识
    const keys: string[] = [];
    if (event.altKey) keys.push('Alt');
    if (event.ctrlKey) keys.push('Ctrl');
    if (event.shiftKey) keys.push('Shift');
    if (event.metaKey) keys.push('Meta');
    keys.push(event.key.length === 1 ? event.key.toUpperCase() : event.key);

    const shortcut = keys.join('+');

    // 检查是否匹配快捷键
    const handler = shortcutsRef.current[shortcut];
    if (handler) {
      event.preventDefault();
      handler();
    }
  }, []);

  useEffect(() => {
    document.addEventListener('keydown', handleKeyDown);
    return () => document.removeEventListener('keydown', handleKeyDown);
  }, [handleKeyDown]);

  return (
    <div
      className={`cg-keyboard-nav ${className}`}
      data-tab-nav={enableTabNav}
      role="navigation"
      aria-label="键盘导航"
    >
      {/* 焦点指示器样式 */}
      <style jsx global>{`
        .cg-keyboard-nav [data-tab-nav="true"] *:focus {
          outline: 3px solid #0070f3;
          outline-offset: 2px;
        }
        .cg-keyboard-nav [data-tab-nav="true"] *:focus:not(:focus-visible) {
          outline: none;
        }
        .cg-keyboard-nav [data-tab-nav="true"] *:focus-visible {
          outline: 3px solid #0070f3;
          outline-offset: 2px;
        }
        /* 跳过导航链接 */
        .skip-nav {
          position: absolute;
          top: -40px;
          left: 0;
          background: #0070f3;
          color: white;
          padding: 8px 16px;
          z-index: 10000;
          transition: top 0.3s;
        }
        .skip-nav:focus {
          top: 0;
        }
      `}</style>
    </div>
  );
}
