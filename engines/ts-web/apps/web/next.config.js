/** @type {import('next').NextConfig} */
const nextConfig = {
  reactStrictMode: true,
  experimental: {
    appDir: true,
    serverActions: true,
  },
  // ISR 配置
  rewrites: async () => [
    {
      source: '/api/:path*',
      destination: `${process.env.BFF_URL || 'http://localhost:3001'}/api/:path*`,
    },
  ],
  // 静态资源优化
  images: {
    formats: ['image/avif', 'image/webp'],
  },
};

export default nextConfig;
