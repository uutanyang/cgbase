import { revalidatePath } from 'next/cache';
import { CreateDataModelSchema } from '@cgbase/schema';

/**
 * Server Actions - 数据模型相关操作 (TS-05)
 *
 * <p>表单保存、状态变更等写操作，直接调用 Server Actions 在服务端执行，
 * 减少 50% 以上样板代码。</p>
 */

// ==================== 数据模型 Actions ====================

/**
 * 创建数据模型
 */
export async function createDataModel(formData: FormData) {
  const data = {
    name: formData.get('name'),
    code: formData.get('code'),
    tableName: formData.get('tableName'),
    description: formData.get('description'),
  };

  // 使用 Schema 校验
  const result = CreateDataModelSchema.safeParse(data);
  if (!result.success) {
    return {
      success: false,
      error: result.error.errors[0]?.message || '校验失败',
    };
  }

  try {
    // 调用 Java 引擎 API
    const response = await fetch(`${process.env.JAVA_API_URL}/modeler/models`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(result.data),
    });

    if (!response.ok) {
      throw new Error(`创建失败: ${response.statusText}`);
    }

    const resultData = await response.json();
    revalidatePath('/models');
    return { success: true, data: resultData };
  } catch (error) {
    return {
      success: false,
      error: error instanceof Error ? error.message : '未知错误',
    };
  }
}

/**
 * 更新数据模型
 */
export async function updateDataModel(id: string, formData: FormData) {
  const data = {
    name: formData.get('name'),
    code: formData.get('code'),
    tableName: formData.get('tableName'),
    description: formData.get('description'),
  };

  try {
    const response = await fetch(`${process.env.JAVA_API_URL}/modeler/models/${id}`, {
      method: 'PUT',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(data),
    });

    if (!response.ok) {
      throw new Error(`更新失败: ${response.statusText}`);
    }

    revalidatePath(`/models/${id}`);
    revalidatePath('/models');
    return { success: true };
  } catch (error) {
    return {
      success: false,
      error: error instanceof Error ? error.message : '未知错误',
    };
  }
}

/**
 * 删除数据模型
 */
export async function deleteDataModel(id: string) {
  try {
    const response = await fetch(`${process.env.JAVA_API_URL}/modeler/models/${id}`, {
      method: 'DELETE',
    });

    if (!response.ok) {
      throw new Error(`删除失败: ${response.statusText}`);
    }

    revalidatePath('/models');
    return { success: true };
  } catch (error) {
    return {
      success: false,
      error: error instanceof Error ? error.message : '未知错误',
    };
  }
}

/**
 * 发布数据模型
 */
export async function publishDataModel(id: string) {
  try {
    const response = await fetch(`${process.env.JAVA_API_URL}/modeler/models/${id}/publish`, {
      method: 'POST',
    });

    if (!response.ok) {
      throw new Error(`发布失败: ${response.statusText}`);
    }

    revalidatePath(`/models/${id}`);
    return { success: true };
  } catch (error) {
    return {
      success: false,
      error: error instanceof Error ? error.message : '未知错误',
    };
  }
}
