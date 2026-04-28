import { Injectable, Logger } from '@nestjs/common';
import { ConfigService } from '@nestjs/config';

/**
 * Python AI 引擎客户端服务
 *
 * <p>调用 Python AI 与算法引擎的 API。</p>
 *
 * <h2>支持功能</h2>
 *
 * <ul>
 *   <li>碳核算计算</li>
 *   <li>AI 分析</li>
 *   <li>公式计算</li>
 * </ul>
 */
@Injectable()
export class PythonClientService {
  private readonly baseUrl: string;
  private readonly logger = new Logger(PythonClientService.name);

  constructor(private readonly configService: ConfigService) {
    this.baseUrl = this.configService.get<string>('PYTHON_API_URL', 'http://localhost:8000/api');
  }

  /**
   * 获取碳排放汇总
   */
  async getCarbonSummary(userId: string) {
    try {
      const url = `${this.baseUrl}/carbon/summary?userId=${userId}`;
      const response = await fetch(url, {
        signal: AbortSignal.timeout(5000),
      });

      if (!response.ok) {
        throw new Error(`HTTP ${response.status}: ${response.statusText}`);
      }

      return response.json();
    } catch (error) {
      this.logger.error(`获取碳排汇总失败: ${error.message}`);
      throw error;
    }
  }

  /**
   * 计算碳排放
   */
  async calculateCarbon(orgId: string) {
    try {
      const url = `${this.baseUrl}/carbon/calculate`;
      const response = await fetch(url, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ orgId }),
        signal: AbortSignal.timeout(10000),
      });

      if (!response.ok) {
        throw new Error(`HTTP ${response.status}: ${response.statusText}`);
      }

      return response.json();
    } catch (error) {
      this.logger.error(`碳核算失败: ${error.message}`);
      throw error;
    }
  }

  /**
   * 获取任务 AI 分析
   */
  async getTaskAnalysis(userId: string) {
    try {
      const url = `${this.baseUrl}/ai/task-analysis?userId=${userId}`;
      const response = await fetch(url, {
        signal: AbortSignal.timeout(5000),
      });

      if (!response.ok) {
        throw new Error(`HTTP ${response.status}: ${response.statusText}`);
      }

      return response.json();
    } catch (error) {
      this.logger.error(`AI 分析失败: ${error.message}`);
      throw error;
    }
  }
}
