'use client';

import React, { useRef, useEffect, useState } from 'react';

export interface VoiceWaveformProps {
  /** 是否正在录音 */
  isRecording?: boolean;
  /** 音频流 */
  stream?: MediaStream;
  /** 波形颜色 */
  color?: string;
  /** 波形高度 */
  height?: number;
  /** 自定义样式 */
  className?: string;
  /** 录音开始回调 */
  onRecordingStart?: () => void;
  /** 录音结束回调 */
  onRecordingEnd?: (audioBlob: Blob) => void;
}

/**
 * 语音输入波动图
 *
 * <p>音频采集、波形可视化、语音识别集成。</p>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { VoiceWaveform } from '@cgbase/ui';
 *
 * &lt;VoiceWaveform
 *   isRecording={isRecording}
 *   stream={stream}
 *   onRecordingEnd={(blob) => handleAudio(blob)}
 * /&gt;
 * </pre>
 */
export function VoiceWaveform({
  isRecording = false,
  stream,
  color = '#0070f3',
  height = 60,
  className = '',
  onRecordingStart,
  onRecordingEnd,
}: VoiceWaveformProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const animationRef = useRef<number>();
  const analyserRef = useRef<AnalyserNode>();

  useEffect(() => {
    if (!isRecording || !stream || !canvasRef.current) return;

    const canvas = canvasRef.current;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;

    const audioContext = new AudioContext();
    const source = audioContext.createMediaStreamSource(stream);
    const analyser = audioContext.createAnalyser();
    analyser.fftSize = 256;
    source.connect(analyser);
    analyserRef.current = analyser;

    const bufferLength = analyser.frequencyBinCount;
    const dataArray = new Uint8Array(bufferLength);

    const draw = () => {
      animationRef.current = requestAnimationFrame(draw);
      analyser.getByteFrequencyData(dataArray);

      ctx.clearRect(0, 0, canvas.width, canvas.height);

      const barWidth = (canvas.width / bufferLength) * 2.5;
      let x = 0;

      for (let i = 0; i < bufferLength; i++) {
        const barHeight = (dataArray[i] / 255) * canvas.height;

        const gradient = ctx.createLinearGradient(0, canvas.height, 0, canvas.height - barHeight);
        gradient.addColorStop(0, color + '40');
        gradient.addColorStop(1, color);

        ctx.fillStyle = gradient;
        ctx.fillRect(x, canvas.height - barHeight, barWidth, barHeight);

        x += barWidth + 1;
      }
    };

    canvas.width = canvas.offsetWidth * 2;
    canvas.height = canvas.offsetHeight * 2;

    draw();
    onRecordingStart?.();

    return () => {
      if (animationRef.current) {
        cancelAnimationFrame(animationRef.current);
      }
      audioContext.close();
    };
  }, [isRecording, stream, color]);

  return (
    <div className={`cg-voice-waveform ${className}`} style={{ height }}>
      <canvas
        ref={canvasRef}
        className="cg-voice-waveform__canvas"
      />
      {!isRecording && (
        <div className="cg-voice-waveform__placeholder">
          <span>点击麦克风开始录音</span>
        </div>
      )}
      <style jsx>{`
        .cg-voice-waveform {
          position: relative;
          width: 100%;
          border-radius: 8px;
          overflow: hidden;
          background: #fafafa;
          border: 1px solid #e8e8e8;
        }
        .cg-voice-waveform__canvas {
          width: 100%;
          height: 100%;
        }
        .cg-voice-waveform__placeholder {
          position: absolute;
          top: 0;
          left: 0;
          right: 0;
          bottom: 0;
          display: flex;
          align-items: center;
          justify-content: center;
          color: #999;
          font-size: 14px;
        }
      `}</style>
    </div>
  );
}
