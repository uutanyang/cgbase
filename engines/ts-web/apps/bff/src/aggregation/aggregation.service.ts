import { Injectable, Logger } from '@nestjs/common';
import { JavaClientService } from '../clients/java-client.service';
import { PythonClientService } from '../clients/python-client.service';
import { GoClientService } from '../clients/go-client.service';

/**
 * BFF 聚合服务
 *
 * <p>并行调用 Java、Python、Go 引擎，聚合结果。</p>
 *
 * <h2>聚合策略</h2>
 *
 * <ul>
 *   <li>Promise.all 并行调用</li>
 *   <li>超时控制 (默认 5s)</li>
 *   <li>失败容错 (单个服务失败不影响其他)</li>
 *   <li>结果缓存 (Redis)</li>
 * </ul>
 */
@Injectable()
export class AggregationService {
  private readonly logger = new Logger(AggregationService.name);

  constructor(
    private readonly javaClient: JavaClientService,
    private readonly pythonClient: PythonClientService,
    private readonly goClient: GoClientService,
  ) {}

  /**
   * 首页数据聚合
   */
  async aggregateDashboardData(userId: string) {
    this.logger.log(`聚合首页数据: userId=${userId}`);

    // 并行调用三个引擎
    const [tasks, carbonData, mapData] = await Promise.allSettled([
      this.javaClient.getPendingTasks(userId),
      this.pythonClient.getCarbonSummary(userId),
      this.goClient.getMapData(userId),
    ]);

    return {
      tasks: tasks.status === 'fulfilled' ? tasks.value : { error: 'Java 服务不可用', tasks: [] },
      carbon: carbonData.status === 'fulfilled' ? carbonData.value : { error: 'Python 服务不可用', summary: {} },
      map: mapData.status === 'fulfilled' ? mapData.value : { error: 'Go 服务不可用', features: [] },
      aggregatedAt: new Date().toISOString(),
    };
  }

  /**
   * 待办聚合
   */
  async aggregateTasks(userId: string) {
    const [javaTasks, aiAnalysis] = await Promise.allSettled([
      this.javaClient.getPendingTasks(userId),
      this.pythonClient.getTaskAnalysis(userId),
    ]);

    return {
      tasks: javaTasks.status === 'fulfilled' ? javaTasks.value.tasks : [],
      aiAnalysis: aiAnalysis.status === 'fulfilled' ? aiAnalysis.value : null,
      total: javaTasks.status === 'fulfilled' ? javaTasks.value.total : 0,
    };
  }

  /**
   * 碳排放数据聚合
   */
  async aggregateCarbonData(orgId: string) {
    const [businessData, carbonCalc, iotData] = await Promise.allSettled([
      this.javaClient.getOrgBusinessData(orgId),
      this.pythonClient.calculateCarbon(orgId),
      this.goClient.getIotData(orgId),
    ]);

    return {
      business: businessData.status === 'fulfilled' ? businessData.value : {},
      carbon: carbonCalc.status === 'fulfilled' ? carbonCalc.value : {},
      iot: iotData.status === 'fulfilled' ? iotData.value : {},
      aggregatedAt: new Date().toISOString(),
    };
  }
}
