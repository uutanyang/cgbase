import { z } from 'zod';
import { ApiResponseSchema, ErrorResponseSchema, PaginationSchema, PageResponseSchema } from './base';
import { DataModelSchema } from './modeler';
import { ProcessInstanceSchema, TaskSchema } from './workflow';
import { PermissionCheckResultSchema } from './permission';

/**
 * API 接口 Schema
 *
 * <p>定义所有 API 接口的请求/响应 Schema。</p>
 */

// ==================== 数据模型 API ====================

export const ListDataModelsResponseSchema = ApiResponseSchema(z.array(DataModelSchema));
export const GetDataModelResponseSchema = ApiResponseSchema(DataModelSchema);
export const CreateDataModelResponseSchema = ApiResponseSchema(z.string());
export const UpdateDataModelResponseSchema = ApiResponseSchema(z.undefined());
export const DeleteDataModelResponseSchema = ApiResponseSchema(z.undefined());
export const ExportDataModelResponseSchema = ApiResponseSchema(z.string());
export const ImportDataModelResponseSchema = ApiResponseSchema(z.string());

// ==================== 流程引擎 API ====================

export const StartProcessRequestSchema = z.object({
  processDefinitionKey: z.string(),
  businessKey: z.string().optional(),
  variables: z.record(z.unknown()).optional(),
});
export type StartProcessRequest = z.infer<typeof StartProcessRequestSchema>;

export const StartProcessResponseSchema = ApiResponseSchema(ProcessInstanceSchema);

export const GetTaskListRequestSchema = PaginationSchema.extend({
  assignee: z.string().optional(),
  candidateUser: z.string().optional(),
  candidateGroup: z.string().optional(),
  status: z.enum(['PENDING', 'IN_PROGRESS', 'COMPLETED']).optional(),
});

export const GetTaskListResponseSchema = ApiResponseSchema(PageResponseSchema(TaskSchema));

export const CompleteTaskRequestSchema = z.object({
  taskId: z.string(),
  variables: z.record(z.unknown()).optional(),
  comment: z.string().optional(),
});
export type CompleteTaskRequest = z.infer<typeof CompleteTaskRequestSchema>;

export const CompleteTaskResponseSchema = ApiResponseSchema(z.undefined());

// ==================== 权限 API ====================

export const CheckPermissionResponseSchema = ApiResponseSchema(PermissionCheckResultSchema);

// ==================== 通用 API ====================

export const HealthCheckResponseSchema = z.object({
  status: z.enum(['UP', 'DOWN']),
  version: z.string(),
  timestamp: z.string(),
});

export const UploadFileRequestSchema = z.instanceof(FormData);
export const UploadFileResponseSchema = ApiResponseSchema(z.object({
  fileId: z.string(),
  fileName: z.string(),
  fileSize: z.number(),
  url: z.string(),
}));

// 导出类型
export type ListDataModelsResponse = z.infer<typeof ListDataModelsResponseSchema>;
export type GetDataModelResponse = z.infer<typeof GetDataModelResponseSchema>;
export type StartProcessResponse = z.infer<typeof StartProcessResponseSchema>;
export type GetTaskListResponse = z.infer<typeof GetTaskListResponseSchema>;
export type CheckPermissionResponse = z.infer<typeof CheckPermissionResponseSchema>;
export type HealthCheckResponse = z.infer<typeof HealthCheckResponseSchema>;
