import React, { type ComponentType } from 'react';
import { A11yProvider, type A11yConfig } from '../A11yProvider';

export interface WithA11yOptions {
  /** 默认无障碍配置 */
  defaultConfig?: Partial<A11yConfig>;
}

/**
 * 无障碍高阶组件
 *
 * <p>为组件包裹无障碍提供者。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { withA11y } from '@cgbase/a11y';
 *
 * const MyPage = withA11y({ defaultConfig: { largeText: true } })(MyComponent);
 * </pre>
 */
export function withA11y(options: WithA11yOptions = {}) {
  return function <P extends object>(WrappedComponent: ComponentType<P>) {
    const { defaultConfig = {} } = options;

    function WithA11y(props: P) {
      return (
        <A11yProvider defaultConfig={defaultConfig}>
          <WrappedComponent {...props} />
        </A11yProvider>
      );
    }

    WithA11y.displayName = `WithA11y(${WrappedComponent.displayName || WrappedComponent.name || 'Component'})`;

    return WithA11y;
  };
}
