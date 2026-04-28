import React, { createContext, useContext, useState, useCallback, type ReactNode } from 'react';

export interface A11yConfig {
  /** 大字版模式 */
  largeText: boolean;
  /** 语音朗读模式 */
  textToSpeech: boolean;
  /** 高对比度模式 */
  highContrast: boolean;
  /** 色盲友好模式 */
  colorBlindFriendly: boolean;
  /** 减少动画 */
  reducedMotion: boolean;
  /** 字体大小缩放比例 */
  fontSizeScale: number;
}

export const defaultA11yConfig: A11yConfig = {
  largeText: false,
  textToSpeech: false,
  highContrast: false,
  colorBlindFriendly: false,
  reducedMotion: false,
  fontSizeScale: 1.0,
};

const A11yContext = createContext<{
  config: A11yConfig;
  setConfig: (config: Partial<A11yConfig>) => void;
  toggleLargeText: () => void;
  toggleTextToSpeech: () => void;
  toggleHighContrast: () => void;
}>({
  config: defaultA11yConfig,
  setConfig: () => {},
  toggleLargeText: () => {},
  toggleTextToSpeech: () => {},
  toggleHighContrast: () => {},
});

export interface A11yProviderProps {
  children: ReactNode;
  defaultConfig?: Partial<A11yConfig>;
}

/**
 * 无障碍上下文提供者
 *
 * <p>提供无障碍模式配置，支持服务端渲染。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { A11yProvider } from '@cgbase/a11y';
 *
 * &lt;A11yProvider defaultConfig={{ largeText: true }}&gt;
 *   &lt;App /&gt;
 * &lt;/A11yProvider&gt;
 * </pre>
 */
export function A11yProvider({ children, defaultConfig = {} }: A11yProviderProps) {
  const [config, setConfigState] = useState<A11yConfig>({
    ...defaultA11yConfig,
    ...defaultConfig,
  });

  const setConfig = useCallback((partialConfig: Partial<A11yConfig>) => {
    setConfigState(prev => ({ ...prev, ...partialConfig }));
  }, []);

  const toggleLargeText = useCallback(() => {
    setConfigState(prev => ({
      ...prev,
      largeText: !prev.largeText,
      fontSizeScale: prev.largeText ? 1.0 : 1.25,
    }));
  }, []);

  const toggleTextToSpeech = useCallback(() => {
    setConfigState(prev => ({
      ...prev,
      textToSpeech: !prev.textToSpeech,
    }));
  }, []);

  const toggleHighContrast = useCallback(() => {
    setConfigState(prev => ({
      ...prev,
      highContrast: !prev.highContrast,
    }));
  }, []);

  return (
    <A11yContext.Provider value={{ config, setConfig, toggleLargeText, toggleTextToSpeech, toggleHighContrast }}>
      <div
        className="cg-a11y-provider"
        data-large-text={config.largeText}
        data-high-contrast={config.highContrast}
        data-reduced-motion={config.reducedMotion}
      >
        {children}
      </div>
    </A11yContext.Provider>
  );
}

/**
 * 使用无障碍配置 Hook
 */
export function useA11y() {
  const context = useContext(A11yContext);
  if (!context) {
    throw new Error('useA11y must be used within A11yProvider');
  }
  return context;
}
