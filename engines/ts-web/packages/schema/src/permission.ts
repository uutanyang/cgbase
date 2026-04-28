import { z } from 'zod';
import { IdSchema, TimestampSchema } from './base';

/**
 * 权限模型 Schema (JV-10~11)
 */

// 权限类型
export const PermissionType = z.enum(['RBAC', 'ABAC']);
export type PermissionType = z.infer<typeof PermissionType>;

// 用户
export const UserSchema = z.object({
  id: IdSchema,
  username: z.string().min(1).max(50),
  name: z.string().min(1).max(100),
  email: z.string().email().optional(),
  phone: z.string().optional(),
  departmentId: IdSchema.optional(),
  status: z.enum(['ACTIVE', 'INACTIVE', 'LOCKED']).default('ACTIVE'),
  createdTime: TimestampSchema.optional(),
});
export type User = z.infer<typeof UserSchema>;

// 角色
export const RoleSchema = z.object({
  id: IdSchema,
  name: z.string().min(1).max(50),
  code: z.string().min(1).max(50),
  description: z.string().optional(),
  roleType: PermissionType.default('RBAC'),
  createdTime: TimestampSchema.optional(),
});
export type Role = z.infer<typeof RoleSchema>;

// 权限
export const PermissionSchema = z.object({
  id: IdSchema,
  name: z.string().min(1).max(100),
  code: z.string().min(1).max(100),
  resourceType: z.string(),
  actions: z.array(z.string()),
  description: z.string().optional(),
});
export type Permission = z.infer<typeof PermissionSchema>;

// 资源
export const ResourceSchema = z.object({
  id: IdSchema,
  name: z.string(),
  type: z.string(),
  parentId: IdSchema.optional(),
  path: z.string().optional(),
  metadata: z.record(z.unknown()).optional(),
});
export type Resource = z.infer<typeof ResourceSchema>;

// ABAC 属性
export const ABACAttributeSchema = z.object({
  id: IdSchema.optional(),
  name: z.string(),
  category: z.enum(['user', 'resource', 'environment']),
  type: z.enum(['string', 'number', 'boolean', 'datetime', 'ip']),
  value: z.unknown(),
});
export type ABACAttribute = z.infer<typeof ABACAttributeSchema>;

// ABAC 策略
export const ABACPolicySchema = z.object({
  id: IdSchema.optional(),
  name: z.string(),
  code: z.string(),
  effect: z.enum(['permit', 'deny']).default('permit'),
  target: z.string(), // 目标表达式
  conditions: z.array(z.object({
    attribute: z.string(),
    operator: z.enum(['equals', 'not_equals', 'greater_than', 'less_than', 'in', 'not_in']),
    value: z.unknown(),
  })),
  status: z.enum(['ENABLED', 'DISABLED']).default('ENABLED'),
  createdTime: TimestampSchema.optional(),
});
export type ABACPolicy = z.infer<typeof ABACPolicySchema>;

// 行级权限
export const RowPermissionSchema = z.object({
  id: IdSchema.optional(),
  name: z.string(),
  modelCode: z.string(),
  condition: z.string(), // SQL WHERE 条件
  description: z.string().optional(),
  status: z.enum(['ENABLED', 'DISABLED']).default('ENABLED'),
});
export type RowPermission = z.infer<typeof RowPermissionSchema>;

// 列级权限
export const ColumnPermissionSchema = z.object({
  id: IdSchema.optional(),
  name: z.string(),
  modelCode: z.string(),
  fieldCode: z.string(),
  visibility: z.enum(['visible', 'hidden', 'masked']).default('visible'),
  editable: z.boolean().default(true),
  maskRule: z.string().optional(), // 脱敏规则
});
export type ColumnPermission = z.infer<typeof ColumnPermissionSchema>;

// 权限检查请求
export const PermissionCheckRequestSchema = z.object({
  userId: IdSchema,
  resourceType: z.string(),
  resourceId: z.string().optional(),
  action: z.string(),
  attributes: z.record(z.unknown()).optional(),
});
export type PermissionCheckRequest = z.infer<typeof PermissionCheckRequestSchema>;

// 权限检查结果
export const PermissionCheckResultSchema = z.object({
  allowed: z.boolean(),
  reason: z.string().optional(),
  rowFilter: z.string().optional(), // SQL WHERE 条件
  columnPermissions: z.record(z.enum(['visible', 'hidden', 'masked'])).optional(),
});
export type PermissionCheckResult = z.infer<typeof PermissionCheckResultSchema>;
