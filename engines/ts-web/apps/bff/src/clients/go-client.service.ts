import { Injectable, Logger } from '@nestjs/common';
import { ConfigService } from '@nestjs/config';

/**
 * Go 云原生引擎客户端服务
 *
 * <p>调用 Go 云原生神经引擎的 API。</p>
 *
 * <h2>支持功能</h2>
 *
 * <ul>
 *   <li>地图数据获取</li>
 *   <li>物联数据查询</li>
 *   <li>时序数据聚合</li>
 * </ul>
 */
@Injectable()
export class GoClientService {
  private readonly baseUrl: string;
  private readonly logger = new Logger(GoClientService.name);

  constructor(private readonly configService: ConfigService) {
    this.baseUrl = this.configService.get<string>('GO_API_URL', 'http://localhost:8081/api');
  }

  /**
   * 获取地图数据
   */
  async getMapData(userId: string) {
    try {
      const url = `${this.baseUrl}/map/features?userId=${userId}`;
      const response = await fetch(url, {
        signal: AbortSignal.timeout(5000),
      });

      if (!response.ok) {
        throw new Error(`HTTP ${response.status}: ${response.statusText}`);
      }

      return response.json();
    } catch (error) {
      this.logger.error(`获取地图数据失败: ${error.message}`);
      throw error;
    }
  }

  /**
   * 获取物联数据
   */
  async getIotData(orgId: string) {
    try {
      const url = `${this.baseUrl}/iot/devices?orgId=${orgId}`;
      const response = await fetch(url, {
        signal: AbortSignal.timeout(5000),
      });

      if (!response.ok) {
        throw new Error(`HTTP ${response.status}: ${response.statusText}`);
      }

      return response.json();
    } catch (error) {
      this.logger.error(`获取物联数据失败: ${error.message}`);
      throw error;
    }
  }
}
