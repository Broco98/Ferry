import { defineConfig, devices } from '@playwright/test'
import { E2E } from './e2e/env.ts'

process.env.FERRY_E2E_PORT ??= String(41000 + Math.floor(Math.random() * 8000))
process.env.FERRY_E2E_DB ??= `ferry_e2e_${process.env.FERRY_E2E_PORT}`
process.env.FERRY_DB_PORT ??= '5432'
process.env.FERRY_E2E_PAGES_PORT ??= String(Number(process.env.FERRY_E2E_PORT) + 8000)

const port = process.env.FERRY_E2E_PORT
const baseURL = `http://127.0.0.1:${port}`
const ONE_WORKER_FOR_SHARED_SERVER_AND_DB = 1
const FIRST_CARGO_BUILD_TIMEOUT = 600_000

export default defineConfig({
  testDir: './e2e',
  workers: ONE_WORKER_FOR_SHARED_SERVER_AND_DB,
  fullyParallel: false,
  forbidOnly: !!process.env.CI,
  reporter: 'list',
  globalTeardown: './e2e/teardown.ts',
  use: { baseURL, trace: 'retain-on-failure' },
  projects: [{ name: 'phone', use: { ...devices['Pixel 7'] } }],
  webServer: {
    command: 'sh e2e/start-server.sh',
    url: `${baseURL}/admin/`,
    reuseExistingServer: false,
    timeout: FIRST_CARGO_BUILD_TIMEOUT,
    stdout: 'pipe',
    env: {
      FERRY_E2E_PASSWORD: E2E.password,
      FERRY_E2E_BLOG_NAME: E2E.blogName,
      FERRY_E2E_BLOG_DESCRIPTION: E2E.blogDescription,
    },
  },
})
