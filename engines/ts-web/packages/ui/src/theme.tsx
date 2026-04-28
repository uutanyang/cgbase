import React, { createContext, useContext, useState, useCallback, type ReactNode } from 'react';

export interface ThemeConfig {
  /** 主色调 */
  primaryColor: string;
  /** 背景色 */
  backgroundColor: string;
  /** 文本色 */
  textColor: string;
  /** 暗色模式 */
  darkMode: boolean;
  /** 字体大小 */
  fontSize: 'small' | 'medium' | 'large';
}

export const defaultTheme: ThemeConfig = {
  primaryColor: '#0070f3',
  backgroundColor: '#ffffff',
  textColor: '#333333',
  darkMode: false,
  fontSize: 'medium',
};

export const darkTheme: ThemeConfig = {
  primaryColor: '#0a84ff',
  backgroundColor: '#1a1a1a',
  textColor: '#e8e8e8',
  darkMode: true,
  fontSize: 'medium',
};

const ThemeContext = createContext<{
  theme: ThemeConfig;
  setTheme: (theme: Partial<ThemeConfig>) => void;
  toggleDarkMode: () => void;
}>({
  theme: defaultTheme,
  setTheme: () => {},
  toggleDarkMode: () => {},
});

export interface ThemeProviderProps {
  children: ReactNode;
  defaultTheme?: ThemeConfig;
}

/**
 * 主题提供者
 */
export function ThemeProvider({ children, defaultTheme: initialTheme = defaultTheme }: ThemeProviderProps) {
  const [theme, setThemeState] = useState<ThemeConfig>(initialTheme);

  const setTheme = useCallback((partialTheme: Partial<ThemeConfig>) => {
    setThemeState(prev => ({ ...prev, ...partialTheme }));
  }, []);

  const toggleDarkMode = useCallback(() => {
    setThemeState(prev => ({
      ...prev,
      darkMode: !prev.darkMode,
      ...(prev.darkMode ? defaultTheme : darkTheme),
    }));
  }, []);

  return (
    <ThemeContext.Provider value={{ theme, setTheme, toggleDarkMode }}>
      <div className="cg-theme-provider" data-theme={theme.darkMode ? 'dark' : 'light'}>
        {children}
      </div>
    </ThemeContext.Provider>
  );
}

/**
 * 使用主题 Hook
 */
export function useTheme() {
  const context = useContext(ThemeContext);
  if (!context) {
    throw new Error('useTheme must be used within ThemeProvider');
  }
  return context;
}
