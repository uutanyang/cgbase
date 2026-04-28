import { z } from 'zod';
import { IdSchema, TimestampSchema } from './base';

/**
 * 数据模型 Schema (JV-01)
 *
 * <p>定义数据模型的 Zod Schema，用于前后端类型安全。</p>
 */

// 字段类型枚举
export const FieldType = z.enum([
  'STRING',
  'NUMBER',
  'DATE',
  'DATETIME',
  'BOOLEAN',
  'TEXT',
  'SPATIAL',
  'TIMESERIES',
  'FORMULA',
  'ATTACHMENT',
]);

export type FieldType = z.infer<typeof FieldType>;

// 空间类型枚举
export const SpatialType = z.enum(['Point', 'LineString', 'Polygon', 'MultiPoint', 'MultiLineString', 'MultiPolygon']);

export type SpatialType = z.infer<typeof SpatialType>;

// 字段定义
export const ModelFieldSchema = z.object({
  id: IdSchema.optional(),
  modelId: IdSchema,
  name: z.string().min(1).max(100),
  code: z.string().min(1).max(50).regex(/^[a-zA-Z_][a-zA-Z0-9_]*$/),
  fieldType: FieldType,
  length: z.number().int().min(1).max(10000).optional(),
  precision: z.number().int().min(0).max(38).optional(),
  required: z.boolean().default(false),
  defaultValue: z.string().optional(),
  description: z.string().optional(),
  sortOrder: z.number().int().min(0).default(0),
  encrypted: z.boolean().default(false),
  formula: z.string().optional(),
  spatialType: SpatialType.optional(),
  srid: z.number().int().optional(),
  timeseriesSource: z.string().optional(),
  downsampling: z.string().optional(),
  createdTime: TimestampSchema.optional(),
  updatedTime: TimestampSchema.optional(),
});

export type ModelField = z.infer<typeof ModelFieldSchema>;

// 关联类型枚举
export const RelationType = z.enum(['1:1', '1:N', 'N:N']);

export type RelationType = z.infer<typeof RelationType>;

// 关联关系定义
export const RelationSchema = z.object({
  id: IdSchema.optional(),
  name: z.string().min(1).max(100),
  sourceModelId: IdSchema,
  targetModelId: IdSchema,
  relationType: RelationType,
  sourceField: z.string(),
  targetField: z.string(),
  cascadeDelete: z.boolean().default(false),
  cascadeUpdate: z.boolean().default(false),
});

export type Relation = z.infer<typeof RelationSchema>;

// 数据模型状态
export const ModelStatus = z.enum(['DRAFT', 'PUBLISHED', 'ARCHIVED']);

export type ModelStatus = z.infer<typeof ModelStatus>;

// 数据模型
export const DataModelSchema = z.object({
  id: IdSchema.optional(),
  name: z.string().min(1).max(100),
  code: z.string().min(1).max(50).regex(/^[a-zA-Z_][a-zA-Z0-9_]*$/),
  tableName: z.string().min(1).max(100),
  description: z.string().optional(),
  version: z.number().int().min(1).default(1),
  status: ModelStatus.default('DRAFT'),
  fields: z.array(ModelFieldSchema).default([]),
  relations: z.array(RelationSchema).default([]),
  createdBy: z.string().optional(),
  createdTime: TimestampSchema.optional(),
  updatedBy: z.string().optional(),
  updatedTime: TimestampSchema.optional(),
});

export type DataModel = z.infer<typeof DataModelSchema>;

// 创建数据模型请求
export const CreateDataModelSchema = DataModelSchema.omit({ id: true, version: true, status: true });

export type CreateDataModel = z.infer<typeof CreateDataModelSchema>;

// 更新数据模型请求
export const UpdateDataModelSchema = DataModelSchema.omit({ id: true, version: true, status: true, createdBy: true, createdTime: true });

export type UpdateDataModel = z.infer<typeof UpdateDataModelSchema>;
