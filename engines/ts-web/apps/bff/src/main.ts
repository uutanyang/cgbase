import { NestFactory } from '@nestjs/core';
import { AppModule } from './app.module';

async function bootstrap() {
  const app = await NestFactory.create(AppModule);

  // 全局前缀
  app.setGlobalPrefix('api');

  // CORS
  app.enableCors({
    origin: process.env.WEB_URL || 'http://localhost:3000',
    credentials: true,
  });

  const port = process.env.BFF_PORT || 3001;
  await app.listen(port);

  console.log(`
    ╔══════════════════════════════════════════════════╗
    ║        CGBase NestJS BFF 聚合层                   ║
    ║        Version: 0.1.0                             ║
    ║        Port: ${port}                                ║
    ╚══════════════════════════════════════════════════╝
  `);
}

bootstrap();
