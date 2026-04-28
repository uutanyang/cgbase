import { z } from 'zod';

/**
 * 跨语言类型导出工具
 *
 * <p>将 Zod Schema 导出为 JSON Schema、Python 类型定义等。</p>
 */

// JSON Schema 导出配置
export interface JsonSchemaExportOptions {
  /** 输出格式: draft-07, draft-2019-09, draft-2020-12 */
  version?: 'draft-07' | 'draft-2019-09' | 'draft-2020-12';
  /** 是否包含 $ref */
  $ref?: boolean;
  /** 是否移除 additionalProperties */
  removeAdditionalProperties?: boolean;
}

// Python 类型映射
const TypeMapping: Record<string, string> = {
  string: 'str',
  number: 'int | float',
  integer: 'int',
  boolean: 'bool',
  null: 'None',
  array: 'list',
  object: 'dict',
};

/**
 * 将 Zod Schema 转换为 JSON Schema
 */
export function zodToJsonSchema(schema: z.ZodTypeAny, options: JsonSchemaExportOptions = {}): Record<string, unknown> {
  const { version = 'draft-07', removeAdditionalProperties = true } = options;

  // 基础 JSON Schema 转换
  const jsonSchema: Record<string, unknown> = {};

  // 处理 Zod 类型
  if (schema instanceof z.ZodString) {
    jsonSchema.type = 'string';
    if (schema._def.checks) {
      for (const check of schema._def.checks) {
        if (check.kind === 'min') jsonSchema.minLength = check.value;
        if (check.kind === 'max') jsonSchema.maxLength = check.value;
        if (check.kind === 'email') jsonSchema.format = 'email';
        if (check.kind === 'url') jsonSchema.format = 'uri';
        if (check.kind === 'regex') jsonSchema.pattern = check.regex.source;
      }
    }
  } else if (schema instanceof z.ZodNumber) {
    jsonSchema.type = 'number';
    if (schema._def.checks) {
      for (const check of schema._def.checks) {
        if (check.kind === 'int') jsonSchema.type = 'integer';
        if (check.kind === 'min') jsonSchema.minimum = check.value;
        if (check.kind === 'max') jsonSchema.maximum = check.value;
      }
    }
  } else if (schema instanceof z.ZodBoolean) {
    jsonSchema.type = 'boolean';
  } else if (schema instanceof z.ZodArray) {
    jsonSchema.type = 'array';
    jsonSchema.items = zodToJsonSchema(schema.element, options);
  } else if (schema instanceof z.ZodObject) {
    jsonSchema.type = 'object';
    jsonSchema.properties = {};
    jsonSchema.required = [];
    for (const [key, value] of Object.entries(schema.shape)) {
      const zodValue = value as z.ZodTypeAny;
      jsonSchema.properties[key] = zodToJsonSchema(zodValue, options);
      if (!(zodValue instanceof z.ZodOptional)) {
        jsonSchema.required.push(key);
      }
    }
    if (removeAdditionalProperties) {
      jsonSchema.additionalProperties = false;
    }
  } else if (schema instanceof z.ZodEnum) {
    jsonSchema.type = 'string';
    jsonSchema.enum = schema._def.values;
  } else if (schema instanceof z.ZodOptional) {
    return zodToJsonSchema(schema.unwrap(), options);
  } else if (schema instanceof z.ZodDefault) {
    const inner = zodToJsonSchema(schema._def.innerType, options);
    inner.default = schema._def.defaultValue();
    return inner;
  } else if (schema instanceof z.ZodTuple) {
    jsonSchema.type = 'array';
    jsonSchema.items = schema.items.map(item => zodToJsonSchema(item, options));
  } else if (schema instanceof z.ZodRecord) {
    jsonSchema.type = 'object';
    jsonSchema.additionalProperties = zodToJsonSchema(schema.valueType, options);
  } else if (schema instanceof z.ZodUnion) {
    jsonSchema.oneOf = schema._def.options.map(option => zodToJsonSchema(option, options));
  } else if (schema instanceof z.ZodIntersection) {
    jsonSchema.allOf = [
      zodToJsonSchema(schema._def.left, options),
      zodToJsonSchema(schema._def.right, options),
    ];
  } else if (schema instanceof z.ZodLiteral) {
    jsonSchema.const = schema._def.value;
  } else if (schema instanceof z.ZodNull) {
    jsonSchema.type = 'null';
  } else if (schema instanceof z.ZodAny || schema instanceof z.ZodUnknown) {
    // 空对象表示任意类型
  }

  // 添加描述
  if (schema.description) {
    jsonSchema.description = schema.description;
  }

  return jsonSchema;
}

/**
 * 将 Zod Schema 转换为 Python 类型定义
 */
export function zodToPython(schema: z.ZodTypeAny, name: string): string {
  const lines: string[] = [];

  if (schema instanceof z.ZodObject) {
    lines.push(`class ${name}(TypedDict):`);
    for (const [key, value] of Object.entries(schema.shape)) {
      const zodValue = value as z.ZodTypeAny;
      const pythonType = getPythonType(zodValue);
      const optional = zodValue instanceof z.ZodOptional ? '' : '';
      lines.push(`    ${key}: ${pythonType}${optional}`);
    }
  } else {
    const pythonType = getPythonType(schema);
    lines.push(`${name}: TypeAlias = ${pythonType}`);
  }

  return lines.join('\n');
}

/**
 * 获取 Python 类型
 */
function getPythonType(schema: z.ZodTypeAny): string {
  if (schema instanceof z.ZodString) return 'str';
  if (schema instanceof z.ZodNumber) return 'int | float';
  if (schema instanceof z.ZodBoolean) return 'bool';
  if (schema instanceof z.ZodArray) {
    const itemType = getPythonType(schema.element);
    return `list[${itemType}]`;
  }
  if (schema instanceof z.ZodObject) return 'dict';
  if (schema instanceof z.ZodEnum) return 'str';
  if (schema instanceof z.ZodOptional) return `Optional[${getPythonType(schema.unwrap())}]`;
  if (schema instanceof z.ZodAny || schema instanceof z.ZodUnknown) return 'Any';
  return 'Any';
}

/**
 * 导出所有 Schema
 */
export function exportAllSchemas(): {
  jsonSchema: Record<string, unknown>;
  pythonTypes: string;
} {
  // TODO: 导出所有业务 Schema
  return {
    jsonSchema: {},
    pythonTypes: '',
  };
}
