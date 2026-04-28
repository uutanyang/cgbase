import { z } from 'zod';
import { IdSchema, TimestampSchema } from './base';

/**
 * 流程引擎 Schema (JV-02~05)
 */

// 网关类型
export const GatewayType = z.enum(['exclusive', 'inclusive', 'parallel', 'event']);
export type GatewayType = z.infer<typeof GatewayType>;

// 节点类型
export const NodeType = z.enum([
  'startEvent',
  'endEvent',
  'userTask',
  'serviceTask',
  'scriptTask',
  'gateway',
  'subProcess',
  'callActivity',
]);
export type NodeType = z.infer<typeof NodeType>;

// 流程节点
export const WorkflowNodeSchema = z.object({
  id: z.string(),
  name: z.string(),
  type: NodeType,
  gatewayType: GatewayType.optional(),
  assignee: z.string().optional(),
  candidateUsers: z.array(z.string()).optional(),
  candidateGroups: z.array(z.string()).optional(),
  formKey: z.string().optional(),
  expression: z.string().optional(),
  x: z.number().optional(),
  y: z.number().optional(),
});
export type WorkflowNode = z.infer<typeof WorkflowNodeSchema>;

// 连线
export const SequenceFlowSchema = z.object({
  id: z.string(),
  sourceRef: z.string(),
  targetRef: z.string(),
  name: z.string().optional(),
  conditionExpression: z.string().optional(),
});
export type SequenceFlow = z.infer<typeof SequenceFlowSchema>;

// 流程定义
export const ProcessDefinitionSchema = z.object({
  id: IdSchema.optional(),
  key: z.string(),
  name: z.string(),
  description: z.string().optional(),
  version: z.number().int().default(1),
  nodes: z.array(WorkflowNodeSchema).default([]),
  flows: z.array(SequenceFlowSchema).default([]),
  bpmnXml: z.string().optional(),
  status: z.enum(['DRAFT', 'PUBLISHED', 'SUSPENDED']).default('DRAFT'),
  createdTime: TimestampSchema.optional(),
  updatedTime: TimestampSchema.optional(),
});
export type ProcessDefinition = z.infer<typeof ProcessDefinitionSchema>;

// 流程实例状态
export const ProcessInstanceStatus = z.enum(['RUNNING', 'COMPLETED', 'SUSPENDED', 'TERMINATED']);
export type ProcessInstanceStatus = z.infer<typeof ProcessInstanceStatus>;

// 流程实例
export const ProcessInstanceSchema = z.object({
  id: IdSchema,
  processDefinitionId: IdSchema,
  processDefinitionKey: z.string(),
  businessKey: z.string().optional(),
  status: ProcessInstanceStatus,
  variables: z.record(z.unknown()).optional(),
  startedBy: z.string(),
  startedTime: TimestampSchema,
  endedTime: TimestampSchema.optional(),
});
export type ProcessInstance = z.infer<typeof ProcessInstanceSchema>;

// 任务
export const TaskSchema = z.object({
  id: IdSchema,
  processInstanceId: IdSchema,
  name: z.string(),
  assignee: z.string().optional(),
  candidateUsers: z.array(z.string()).optional(),
  candidateGroups: z.array(z.string()).optional(),
  formKey: z.string().optional(),
  status: z.enum(['PENDING', 'IN_PROGRESS', 'COMPLETED']),
  createdTime: TimestampSchema,
  dueTime: TimestampSchema.optional(),
  completedTime: TimestampSchema.optional(),
});
export type Task = z.infer<typeof TaskSchema>;

// 审批操作
export const ApprovalAction = z.enum(['approve', 'reject', 'transfer', 'delegate', 'addSign', 'reduceSign']);
export type ApprovalAction = z.infer<typeof ApprovalAction>;

// 审批请求
export const ApprovalRequestSchema = z.object({
  taskId: IdSchema,
  action: ApprovalAction,
  comment: z.string().optional(),
  variables: z.record(z.unknown()).optional(),
  targetUserId: z.string().optional(), // 用于转签/加签
});
export type ApprovalRequest = z.infer<typeof ApprovalRequestSchema>;

// 会签策略
export const CountersignStrategy = z.enum(['all_pass', 'one_vote_veto', 'ratio_pass']);
export type CountersignStrategy = z.infer<typeof CountersignStrategy>;

// 路由策略
export const RoutingStrategy = z.enum([
  'assignee',
  'role',
  'leader',
  'field_mapping',
  'department_head',
  'script',
  'self_select',
]);
export type RoutingStrategy = z.infer<typeof RoutingStrategy>;
