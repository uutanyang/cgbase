'use client';

import React, { useEffect, useRef, useState } from 'react';
import ReactMarkdown from 'react-markdown';

export interface StreamingTextProps {
  /** 流式文本内容 */
  content?: string;
  /** 是否显示打字机效果 */
  typewriter?: boolean;
  /** 打字速度 (字符/秒) */
  speed?: number;
  /** 是否支持 Markdown */
  markdown?: boolean;
  /** 是否显示光标 */
  cursor?: boolean;
  /** 自定义样式 */
  className?: string;
  /** 完成回调 */
  onComplete?: () => void;
  /** 是否暂停 */
  isPaused?: boolean;
}

/**
 * 流式打字机文本框
 *
 * <p>支持流式文本渲染、打字机效果、Markdown 解析。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { StreamingText } from '@cgbase/ui';
 *
 * // 基础用法
 * &lt;StreamingText content="Hello, World!" /&gt;
 *
 * // 流式文本 + Markdown
 * &lt;StreamingText content={markdownContent} markdown typewriter /&gt;
 *
 * // 配合 Vercel AI SDK
 * const { content } = useCompletion();
 * &lt;StreamingText content={content} markdown /&gt;
 * </pre>
 */
export function StreamingText({
  content = '',
  typewriter = true,
  speed = 30,
  markdown = true,
  cursor = true,
  className = '',
  onComplete,
  isPaused = false,
}: StreamingTextProps) {
  const [displayedContent, setDisplayedContent] = useState('');
  const [isComplete, setIsComplete] = useState(false);
  const indexRef = useRef(0);
  const timerRef = useRef<NodeJS.Timeout | null>(null);

  useEffect(() => {
    if (!typewriter || !content) {
      setDisplayedContent(content);
      setIsComplete(true);
      onComplete?.();
      return;
    }

    setDisplayedContent('');
    setIsComplete(false);
    indexRef.current = 0;

    const typeNextChar = () => {
      if (isPaused) {
        timerRef.current = setTimeout(typeNextChar, 100);
        return;
      }

      if (indexRef.current < content.length) {
        const nextIndex = indexRef.current + 1;
        setDisplayedContent(content.slice(0, nextIndex));
        indexRef.current = nextIndex;
        timerRef.current = setTimeout(typeNextChar, 1000 / speed);
      } else {
        setIsComplete(true);
        onComplete?.();
      }
    };

    timerRef.current = setTimeout(typeNextChar, 1000 / speed);

    return () => {
      if (timerRef.current) {
        clearTimeout(timerRef.current);
      }
    };
  }, [content, typewriter, speed, isPaused]);

  const showCursor = cursor && !isComplete;

  return (
    <div className={`cg-streaming-text ${className}`}>
      {markdown ? (
        <ReactMarkdown>{displayedContent}</ReactMarkdown>
      ) : (
        <span>{displayedContent}</span>
      )}
      {showCursor && <span className="cg-streaming-text__cursor">|</span>}
      <style jsx>{`
        .cg-streaming-text {
          line-height: 1.6;
          word-break: break-word;
        }
        .cg-streaming-text__cursor {
          animation: blink 1s step-end infinite;
          color: #0070f3;
          font-weight: bold;
        }
        @keyframes blink {
          0%, 100% { opacity: 1; }
          50% { opacity: 0; }
        }
      `}</style>
    </div>
  );
}
