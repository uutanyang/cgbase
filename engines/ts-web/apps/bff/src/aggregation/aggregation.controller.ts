import { Controller, Get, Query } from '@nestjs/common';
import { AggregationService } from './aggregation.service';

/**
 * BFF 聚合控制器
 *
 * <p>提供聚合接口，供前端调用。</p>
 *
 * <h2>API 列表</h2>
 *
 * <table>
 *   <tr><th>方法</th><th>路径</th><th>说明</th></tr>
 *   <tr><td>GET</td><td>/aggregate/dashboard</td><td>首页数据聚合</td></tr>
 *   <tr><td>GET</td><td>/aggregate/tasks</td><td>待办聚合</td></tr>
 *   <tr><td>GET</td><td>/aggregate/carbon</td><td>碳排放数据聚合</td></tr>
 * </table>
 */
@Controller('aggregate')
export class AggregationController {
  constructor(private readonly aggregationService: AggregationService) {}

  /**
   * 首页数据聚合
   *
   * <p>同时获取待办(Java)、碳排值(Python)、地图(Go)数据。</p>
   */
  @Get('dashboard')
  async getDashboardData(@Query('userId') userId: string) {
    return this.aggregationService.aggregateDashboardData(userId);
  }

  /**
   * 待办聚合
   *
   * <p>聚合 Java 待办 + Python 分析结果。</p>
   */
  @Get('tasks')
  async getTasks(@Query('userId') userId: string) {
    return this.aggregationService.aggregateTasks(userId);
  }

  /**
   * 碳排放数据聚合
   *
   * <p>聚合 Java 业务数据 + Python 碳核算结果 + Go 物联数据。</p>
   */
  @Get('carbon')
  async getCarbonData(@Query('orgId') orgId: string) {
    return this.aggregationService.aggregateCarbonData(orgId);
  }
}
