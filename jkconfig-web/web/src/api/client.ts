/**
 * API 客户端
 *
 * 与后端 API 通信的客户端
 */

const API_BASE = '/api';

export interface ApiResponse<T = unknown> {
  success: boolean;
  data?: T;
  error?: string;
  message?: string;
  path?: string;
}

/**
 * 获取配置
 */
export async function getConfig(): Promise<ApiResponse> {
  const response = await fetch(`${API_BASE}/config`);
  return response.json();
}

/**
 * 更新配置
 */
export async function updateConfig(config: unknown): Promise<ApiResponse> {
  const response = await fetch(`${API_BASE}/config`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({ config }),
  });
  return response.json();
}

/**
 * 保存配置
 */
export async function saveConfig(): Promise<ApiResponse> {
  const response = await fetch(`${API_BASE}/config/save`, {
    method: 'POST',
  });
  return response.json();
}

/**
 * 获取 Schema
 */
export async function getSchema(): Promise<ApiResponse> {
  const response = await fetch(`${API_BASE}/schema`);
  return response.json();
}

/**
 * 健康检查
 */
export async function healthCheck(): Promise<ApiResponse> {
  const response = await fetch(`${API_BASE}/health`);
  return response.json();
}
