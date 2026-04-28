import type { Metadata } from 'next';

export const metadata: Metadata = {
  title: 'CGBase - 能碳与自然资源一体化平台',
  description: '五语言多模态 AI 原生底座',
};

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="zh-CN">
      <body>{children}</body>
    </html>
  );
}
