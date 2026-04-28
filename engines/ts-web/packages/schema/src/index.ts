/**
 * CGBase Schema - 端到端类型安全契约 (TS-01)
 *
 * <p>基于 Zod 定义一次 Schema，前端自动推导表单校验，后端自动推导 DTO 校验，
 * Python 获得结构约束，编译期消灭前后端不一致。</p>
 *
 * <h2>功能模块</h2>
 *
 * <table>
 *   <tr><th>模块</th><th>功能</th></tr>
 *   <tr><td>基础类型</td><td>通用 Zod Schema 定义</td></tr>
 *   <tr><td>业务实体</td><td>数据模型、流程、权限等实体 Schema</td></tr>
 *   <tr><td>API 接口</td><td>请求/响应 Schema</td></tr>
 *   <tr><td>类型导出</td><td>跨语言类型导出工具</td></tr>
 * </table>
 *
 * <h2>使用示例</h2>
 * <pre>
 * import { DataModelSchema, createDataModel } from '@cgbase/schema';
 *
 * // 前端表单校验
 * const result = DataModelSchema.safeParse(formData);
 *
 * // 后端 DTO 校验
 * const dto = createDataModel.parse(requestBody);
 *
 * // TypeScript 类型推导
 * type DataModel = z.infer<typeof DataModelSchema>;
 * </pre>
 *
 * @author CGBase Team
 * @since 0.1.0
 */

export * from './base';
export * from './modeler';
export * from './workflow';
export * from './rules';
export * from './permission';
export * from './api';
export * from './export';
