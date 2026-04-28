import React from 'react';
import { useA11y } from './A11yProvider';

export interface LargeTextProps {
  children: React.ReactNode;
  className?: string;
}

/**
 * 大字版组件
 *
 * <p>根据无障碍配置自动放大字体。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { LargeText } from '@cgbase/a11y';
 *
 * &lt;LargeText&gt;
 *   &lt;p&gt;这是一段大字版文本&lt;/p&gt;
 * &lt;/LargeText&gt;
 * </pre>
 */
export function LargeText({ children, className = '' }: LargeTextProps) {
  const { config } = useA11y();

  if (!config.largeText) {
    return <>{children}</>;
  }

  return (
    <div className={`cg-large-text ${className}`} style={{ fontSize: `${config.fontSizeScale}em` }}>
      {children}
      <style jsx>{`
        .cg-large-text {
          line-height: 1.8;
          letter-spacing: 0.05em;
        }
        .cg-large-text :global(p),
        .cg-large-text :global(span),
        .cg-large-text :global(div) {
          font-size: inherit;
        }
        .cg-large-text :global(h1) {
          font-size: 2em;
        }
        .cg-large-text :global(h2) {
          font-size: 1.75em;
        }
        .cg-large-text :global(h3) {
          font-size: 1.5em;
        }
        .cg-large-text :global(button),
        .cg-large-text :global(input),
        .cg-large-text :global(select) {
          font-size: 1.2em;
          padding: 12px 16px;
        }
      `}</style>
    </div>
  );
}
