import { z } from 'zod';

/**
 * 基础类型 Schema
 *
 * <p>定义通用基础类型，供业务 Schema 复用。</p>
 */

// ID 类型 (雪花算法)
export const IdSchema = z.string().regex(/^\d{1,19}$/).describe('雪花算法 ID');

// 分页参数
export const PaginationSchema = z.object({
  page: z.number().int().min(1).default(1),
  size: z.number().int().min(1).max(100).default(20),
});

// 分页响应
export const PageResponseSchema = <T extends z.ZodTypeAny>(itemSchema: T) =>
  z.object({
    records: z.array(itemSchema),
    total: z.number(),
    page: z.number(),
    size: z.number(),
    pages: z.number(),
  });

// 时间戳
export const TimestampSchema = z.string().datetime().describe('ISO 8601 时间戳');

// 排序参数
export const SortSchema = z.object({
  field: z.string(),
  order: z.enum(['asc', 'desc']).default('asc'),
});

// 过滤条件
export const FilterSchema = z.object({
  field: z.string(),
  operator: z.enum(['eq', 'ne', 'gt', 'gte', 'lt', 'lte', 'like', 'in']),
  value: z.unknown(),
});

// 通用响应
export const ApiResponseSchema = <T extends z.ZodTypeAny>(dataSchema: T) =>
  z.object({
    code: z.number(),
    message: z.string(),
    data: dataSchema.optional(),
    traceId: z.string().optional(),
    timestamp: TimestampSchema,
  });

// 错误响应
export const ErrorResponseSchema = z.object({
  code: z.number(),
  message: z.string(),
  detail: z.string().optional(),
  timestamp: TimestampSchema,
});

// 导出类型推导
export type Pagination = z.infer<typeof PaginationSchema>;
export type Sort = z.infer<typeof SortSchema>;
export type Filter = z.infer<typeof FilterSchema>;
