// E2E 서버 설정. playwright.config.ts가 서버에 넘기고, 테스트가 같은 값을 쓴다. 테스트 전용 값이다.
export const E2E = {
  password: 'e2e-owner-password',
  blogName: 'E2E 블로그',
  blogDescription: 'Playwright가 띄운 블로그',
} as const
