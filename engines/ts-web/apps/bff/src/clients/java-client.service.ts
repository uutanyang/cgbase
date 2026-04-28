import { Injectable, Logger } from '@nestjs/common';
import { ConfigService } from '@nestjs/config';

/**
 * Java 引擎客户端服务
 *
 * <p>调用 Java 企业业务中枢引擎的 API。</p>
 *
 * <h2>支持功能</h2>
 *
 * <ul>
 *   <li>数据模型 CRUD</li>
 *   <li>流程引擎操作</li>
 *   <li>权限检查</li>
 *   <li>规则执行</li>
 * </ul>
 */
@Injectable()
export class JavaClientService {
  private readonly baseUrl: string;
  private readonly logger = new Logger(JavaClientService.name);

  constructor(private readonly configService: ConfigService) {
    this.baseUrl = this.configService.get<string>('JAVA_API_URL', 'http://localhost:8080/api');
  }

  /**
   * 获取待办任务列表
   */
  async getPendingTasks(userId: string) {
    try {
      const url = `${this.baseUrl}/workflow/tasks?assignee=${userId}&status=PENDING`;
      const response = await fetch(url, {
        signal: AbortSignal.timeout(5000),
      });

      if (!response.ok) {
        throw new Error(`HTTP ${response.status}: ${response.statusText}`);
      }

      return response.json();
    } catch (error) {
      this.logger.error(`获取待办失败: ${error.message}`);
      throw error;
    }
  }

  /**
   * 获取组织业务数据
   */
  async getOrgBusinessData(orgId: string) {
    try {
      const url = `${this.baseUrl}/business/orgs/${orgId}`;
      const response = await fetch(url, {
        signal: AbortSignal.timeout(5000),
      });

      if (!response.ok) {
        throw new Error(`HTTP ${response.status}: ${response.statusText}`);
      }

      return response.json();
    } catch (error) {
      this.logger.error(`获取组织数据失败: ${error.message}`);
      throw error;
    }
  }

  /**
   * 检查权限
   */
  async checkPermission(userId: string, resourceType: string, action: string) {
    try {
      const url = `${this.baseUrl}/permission/check`;
      const response = await fetch(url, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ userId, resourceType, action }),
        signal: AbortSignal.timeout(3000),
      });

      if (!response.ok) {
        throw new Error(`HTTP ${response.status}: ${response.statusText}`);
      }

      return response.json();
    } catch (error) {
      this.logger.error(`权限检查失败: ${error.message}`);
      throw error;
    }
  }
}
