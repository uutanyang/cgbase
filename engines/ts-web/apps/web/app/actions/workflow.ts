import { revalidatePath } from 'next/cache';

/**
 * Server Actions - 流程引擎相关操作 (TS-05)
 */

/**
 * 启动流程
 */
export async function startProcess(processDefinitionKey: string, variables: Record<string, unknown> = {}) {
  try {
    const response = await fetch(`${process.env.JAVA_API_URL}/workflow/processes/start`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        processDefinitionKey,
        variables,
      }),
    });

    if (!response.ok) {
      throw new Error(`启动失败: ${response.statusText}`);
    }

    const result = await response.json();
    revalidatePath('/tasks');
    return { success: true, data: result };
  } catch (error) {
    return {
      success: false,
      error: error instanceof Error ? error.message : '未知错误',
    };
  }
}

/**
 * 完成任务
 */
export async function completeTask(taskId: string, variables: Record<string, unknown> = {}, comment?: string) {
  try {
    const response = await fetch(`${process.env.JAVA_API_URL}/workflow/tasks/${taskId}/complete`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        taskId,
        variables,
        comment,
      }),
    });

    if (!response.ok) {
      throw new Error(`完成失败: ${response.statusText}`);
    }

    revalidatePath('/tasks');
    revalidatePath(`/tasks/${taskId}`);
    return { success: true };
  } catch (error) {
    return {
      success: false,
      error: error instanceof Error ? error.message : '未知错误',
    };
  }
}

/**
 * 审批任务（会签/转签/加签等）
 */
export async function approveTask(
  taskId: string,
  action: 'approve' | 'reject' | 'transfer' | 'delegate',
  variables: Record<string, unknown> = {},
  comment?: string,
  targetUserId?: string
) {
  try {
    const response = await fetch(`${process.env.JAVA_API_URL}/workflow/tasks/${taskId}/approve`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        taskId,
        action,
        variables,
        comment,
        targetUserId,
      }),
    });

    if (!response.ok) {
      throw new Error(`审批失败: ${response.statusText}`);
    }

    revalidatePath('/tasks');
    return { success: true };
  } catch (error) {
    return {
      success: false,
      error: error instanceof Error ? error.message : '未知错误',
    };
  }
}
