import { defineConfig, devices } from '@playwright/test'
import { E2E } from './e2e/env.ts'

// 브라우저 E2E(이음매 ②). 실행마다 서버 포트와 새 DB를 따로 정한다.
// 여러 워크트리가 동시에 돌려도 부딪히지 않게, 정하지 않으면 무작위 포트와 그 포트 이름의 DB를 쓴다.
//
//   pnpm e2e                                              # 무작위 포트, DB ferry_e2e_<포트>
//   FERRY_E2E_PORT=40017 FERRY_E2E_DB=ferry_e2e_t17 pnpm e2e
//   FERRY_DB_PORT=5433 pnpm e2e                           # Docker DB의 바깥 포트가 5432가 아닐 때
//
// 설정 파일은 워커마다 다시 읽힌다. 처음 고른 값을 process.env에 넣어 워커가 같은 값을 물려받게 한다.
process.env.FERRY_E2E_PORT ??= String(41000 + Math.floor(Math.random() * 8000))
process.env.FERRY_E2E_DB ??= `ferry_e2e_${process.env.FERRY_E2E_PORT}`
process.env.FERRY_DB_PORT ??= '5432'
// 링크 미리보기의 로컬 가짜 페이지 포트(link-previews.spec.ts가 띄우고, 서버는 이 주소만 허락한다).
process.env.FERRY_E2E_PAGES_PORT ??= String(Number(process.env.FERRY_E2E_PORT) + 8000)

const port = process.env.FERRY_E2E_PORT
const baseURL = `http://127.0.0.1:${port}`

export default defineConfig({
  testDir: './e2e',
  // 서버 하나, DB 하나를 함께 쓴다.
  workers: 1,
  fullyParallel: false,
  forbidOnly: !!process.env.CI,
  reporter: 'list',
  globalTeardown: './e2e/teardown.ts',
  use: { baseURL, trace: 'retain-on-failure' },
  projects: [
    // 휴대폰 화면 크기. Chromium이다(`pnpm exec playwright install chromium`).
    { name: 'phone', use: { ...devices['Pixel 7'] } },
  ],
  webServer: {
    // 새 DB를 만들고, 관리 화면을 빌드하고, Rust 서버를 띄운다.
    command: 'sh e2e/start-server.sh',
    url: `${baseURL}/admin/`,
    reuseExistingServer: false,
    timeout: 600_000, // 처음 cargo 빌드는 오래 걸린다
    stdout: 'pipe',
    env: {
      FERRY_E2E_PASSWORD: E2E.password,
      FERRY_E2E_BLOG_NAME: E2E.blogName,
      FERRY_E2E_BLOG_DESCRIPTION: E2E.blogDescription,
    },
  },
})
