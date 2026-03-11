/**
 * E2E 测试
 *
 * 使用 Playwright 测试配置编辑器功能
 */

import { test, expect } from '@playwright/test';

const BASE_URL = 'http://localhost:3000';

test.describe('jkconfig-web E2E Tests', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto(BASE_URL);
  });

  test('should load the application', async ({ page }) => {
    // AppBar 标题是 div.MuiTypography-h6 (component="div")
    await expect(page.locator('.MuiToolbar-root').first()).toBeVisible();
    await expect(page.getByText('配置编辑器', { exact: false }).first()).toBeVisible();
  });

  test('should load schema and config', async ({ page }) => {
    // 等待配置编辑器加载 (RJSF 渲染一个 form 元素)
    await page.waitForSelector('form', { timeout: 10000 });
    await expect(page.locator('form').first()).toBeVisible();
  });

  test('should display health check', async ({ request }) => {
    const response = await request.get(`${BASE_URL}/api/health`);
    expect(response.ok()).toBeTruthy();
    const body = await response.json();
    expect(body.status).toBe('healthy');
  });

  test('should fetch schema', async ({ request }) => {
    const response = await request.get(`${BASE_URL}/api/schema`);
    expect(response.ok()).toBeTruthy();
    const body = await response.json();
    expect(body.success).toBe(true);
    expect(body.data).toBeDefined();
  });

  test('should fetch config', async ({ request }) => {
    const response = await request.get(`${BASE_URL}/api/config`);
    expect(response.ok()).toBeTruthy();
    const body = await response.json();
    expect(body.success).toBe(true);
  });
});
