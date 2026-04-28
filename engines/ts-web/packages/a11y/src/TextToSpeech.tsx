import React, { useRef, useCallback, useState } from 'react';
import { useA11y } from './A11yProvider';

export interface TextToSpeechProps {
  /** 要朗读的文本 */
  text: string;
  /** 语言 */
  lang?: string;
  /** 语速 (0.1 - 10) */
  rate?: number;
  /** 音调 (0 - 2) */
  pitch?: number;
  /** 音量 (0 - 1) */
  volume?: number;
  /** 自定义样式 */
  className?: string;
  /** 朗读开始回调 */
  onStart?: () => void;
  /** 朗读结束回调 */
  onEnd?: () => void;
}

/**
 * 语音朗读组件
 *
 * <p>基于 Web Speech API 实现文本语音朗读。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { TextToSpeech } from '@cgbase/a11y';
 *
 * &lt;TextToSpeech text="你好，欢迎使用 CGBase 平台" /&gt;
 * </pre>
 */
export function TextToSpeech({
  text,
  lang = 'zh-CN',
  rate = 1,
  pitch = 1,
  volume = 1,
  className = '',
  onStart,
  onEnd,
}: TextToSpeechProps) {
  const { config } = useA11y();
  const utteranceRef = useRef<SpeechSynthesisUtterance | null>(null);
  const [isSpeaking, setIsSpeaking] = useState(false);

  const handleSpeak = useCallback(() => {
    if (!config.textToSpeech) return;

    window.speechSynthesis.cancel();

    const utterance = new SpeechSynthesisUtterance(text);
    utterance.lang = lang;
    utterance.rate = rate;
    utterance.pitch = pitch;
    utterance.volume = volume;

    utterance.onstart = () => {
      setIsSpeaking(true);
      onStart?.();
    };

    utterance.onend = () => {
      setIsSpeaking(false);
      onEnd?.();
    };

    utteranceRef.current = utterance;
    window.speechSynthesis.speak(utterance);
  }, [text, lang, rate, pitch, volume, config.textToSpeech]);

  const handleStop = useCallback(() => {
    window.speechSynthesis.cancel();
    setIsSpeaking(false);
  }, []);

  if (!config.textToSpeech) {
    return null;
  }

  return (
    <button
      className={`cg-tts ${className}`}
      onClick={isSpeaking ? handleStop : handleSpeak}
      aria-label={isSpeaking ? '停止朗读' : '开始朗读'}
    >
      {isSpeaking ? '⏹ 停止' : '🔊 朗读'}
      <style jsx>{`
        .cg-tts {
          display: inline-flex;
          align-items: center;
          gap: 4px;
          padding: 8px 16px;
          background: #0070f3;
          color: white;
          border: none;
          border-radius: 6px;
          cursor: pointer;
          font-size: 14px;
        }
        .cg-tts:hover {
          background: #0051a8;
        }
      `}</style>
    </button>
  );
}
