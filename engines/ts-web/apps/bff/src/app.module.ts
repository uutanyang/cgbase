import { Module } from '@nestjs/common';
import { AggregationModule } from './aggregation/aggregation.module';
import { JavaClientModule } from './clients/java-client.module';
import { PythonClientModule } from './clients/python-client.module';
import { GoClientModule } from './clients/go-client.module';

/**
 * BFF 聚合层根模块
 *
 * <p>并行调用 Java、Python、Go 引擎，后端聚合成统一 JSON 一次返回前端。</p>
 */
@Module({
  imports: [
    AggregationModule,
    JavaClientModule,
    PythonClientModule,
    GoClientModule,
  ],
})
export class AppModule {}
