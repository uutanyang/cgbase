import { z } from 'zod';
import { IdSchema, TimestampSchema } from './base';

/**
 * 规则引擎 Schema (JV-06~07)
 */

// 规则类型
export const RuleType = z.enum(['drl', 'decision_table', 'scorecard']);
export type RuleType = z.infer<typeof RuleType>;

// 规则定义
export const RuleDefinitionSchema = z.object({
  id: IdSchema.optional(),
  name: z.string().min(1).max(100),
  code: z.string().min(1).max(50),
  description: z.string().optional(),
  ruleType: RuleType.default('drl'),
  ruleContent: z.string(),
  version: z.number().int().default(1),
  status: z.enum(['DRAFT', 'PUBLISHED', 'ARCHIVED']).default('DRAFT'),
  createdBy: z.string().optional(),
  createdTime: TimestampSchema.optional(),
  updatedTime: TimestampSchema.optional(),
});
export type RuleDefinition = z.infer<typeof RuleDefinitionSchema>;

// 决策表列
export const DecisionTableColumnSchema = z.object({
  id: z.string(),
  name: z.string(),
  type: z.enum(['condition', 'action']),
  expression: z.string(),
  order: z.number().int(),
});
export type DecisionTableColumn = z.infer<typeof DecisionTableColumnSchema>;

// 决策表行
export const DecisionTableRowSchema = z.object({
  id: z.string(),
  values: z.array(z.string()),
  priority: z.number().int().optional(),
});
export type DecisionTableRow = z.infer<typeof DecisionTableRowSchema>;

// 决策表
export const DecisionTableSchema = z.object({
  id: IdSchema.optional(),
  name: z.string(),
  columns: z.array(DecisionTableColumnSchema),
  rows: z.array(DecisionTableRowSchema),
  hitPolicy: z.enum(['UNIQUE', 'FIRST', 'PRIORITY', 'OUTPUT_ORDER']).default('UNIQUE'),
});
export type DecisionTable = z.infer<typeof DecisionTableSchema>;

// 规则执行请求
export const RuleExecuteRequestSchema = z.object({
  ruleCode: z.string(),
  facts: z.record(z.unknown()),
});
export type RuleExecuteRequest = z.infer<typeof RuleExecuteRequestSchema>;

// 规则执行结果
export const RuleExecuteResultSchema = z.object({
  success: z.boolean(),
  results: z.array(z.unknown()),
  errors: z.array(z.string()).optional(),
});
export type RuleExecuteResult = z.infer<typeof RuleExecuteResultSchema>;

// 国标规则类型
export const NationalStandardRuleType = z.enum([
  'GB_T_2589',      // 折标煤计算
  'ISO_14064',      // 碳排放核算
  'CULTIVATED_LAND', // 耕地非农化判定
  'CONSTRUCTION_LAND', // 建设用地合规
  'ECOLOGY',         // 生态环境执法
  'NATURAL_RESOURCE', // 自然资源执法
]);
export type NationalStandardRuleType = z.infer<typeof NationalStandardRuleType>;

// 排放因子
export const EmissionFactorSchema = z.object({
  id: IdSchema.optional(),
  name: z.string(),
  code: z.string(),
  unit: z.string(),
  value: z.number(),
  year: z.number().int(),
  region: z.string().optional(),
  category: z.string().optional(),
  validFrom: TimestampSchema,
  validTo: TimestampSchema.optional(),
});
export type EmissionFactor = z.infer<typeof EmissionFactorSchema>;
