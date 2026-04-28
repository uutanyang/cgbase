import { useCompletion } from 'ai/react';
import { useCallback, useState } from 'react';

export interface UseStreamingTextOptions {
  /** API 端点 */
  api?: string;
  /** 初始内容 */
  initialContent?: string;
  /** 完成回调 */
  onComplete?: (content: string) => void;
  /** 错误回调 */
  onError?: (error: Error) => void;
}

/**
 * 流式文本 Hook
 *
 * <p>基于 Vercel AI SDK 的 useCompletion 封装。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { useStreamingText } from '@cgbase/ui';
 *
 * const { content, isLoading, handleSend } = useStreamingText({
 *   api: '/api/chat',
 *   onComplete: (content) => console.log('完成:', content)
 * });
 *
 * handleSend('你好');
 * </pre>
 */
export function useStreamingText(options: UseStreamingTextOptions = {}) {
  const {
    api = '/api/chat',
    initialContent = '',
    onComplete,
    onError,
  } = options;

  const [isPaused, setIsPaused] = useState(false);

  const {
    content,
    setInput,
    input,
    handleInputChange,
    handleSubmit,
    isLoading,
    error,
  } = useCompletion({
    api,
    initialContent,
    onFinish: (message) => {
      onComplete?.(message.content);
    },
    onError: (error) => {
      onError?.(error);
    },
  });

  const handleSend = useCallback((message: string) => {
    setInput(message);
    handleSubmit(new Event('submit') as any);
  }, [setInput, handleSubmit]);

  const togglePause = useCallback(() => {
    setIsPaused(prev => !prev);
  }, []);

  return {
    content: content || initialContent,
    input,
    isLoading,
    isPaused,
    error,
    handleInputChange,
    handleSend,
    togglePause,
    setInput,
  };
}
