import { devices, expect, test, type Page } from '@playwright/test'
import { E2E } from './env.ts'

const headers = { 'X-Ferry': '1' }
const LIGHT_BACKGROUND = 'rgb(255, 255, 255)'
const DARK_BACKGROUND = 'rgb(22, 22, 24)'
const DARK_SIDEBAR = 'rgb(28, 28, 31)'

async function publishedPosts(page: Page, label: string, titles: string[]): Promise<number[]> {
  const loggedIn = await page.request.post('/api/session', { headers, data: { password: E2E.password } })
  expect(loggedIn.ok(), await loggedIn.text()).toBe(true)
  const category = await page.request.post('/api/categories', { headers, data: { name: label } })
  expect(category.status(), await category.text()).toBe(201)
  const { id: categoryId } = (await category.json()) as { id: string }
  const numbers = []
  for (const title of titles) {
    const created = await page.request.post('/api/posts', { headers })
    expect(created.status()).toBe(201)
    const post = (await created.json()) as { id: string; version: number }
    const body = { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: `${title} 본문` }] }] }
    const saved = await page.request.put(`/api/posts/${post.id}`, {
      headers,
      data: { title, body, category_id: categoryId, version: post.version },
    })
    expect(saved.status(), await saved.text()).toBe(200)
    const published = await page.request.post(`/api/posts/${post.id}/publish`, {
      headers,
      data: { version: ((await saved.json()) as { version: number }).version },
    })
    expect(published.status(), await published.text()).toBe(200)
    numbers.push(((await published.json()) as { number: number }).number)
  }
  return numbers
}

async function rememberBackgroundWhenBodyStarts(page: Page) {
  await page.addInitScript(() => {
    const observer = new MutationObserver(() => {
      if (!document.body) return
      observer.disconnect()
      Object.assign(window, { backgroundWhenBodyStarts: getComputedStyle(document.body).backgroundColor })
    })
    observer.observe(document, { childList: true, subtree: true })
  })
}

function backgroundWhenBodyStarts(page: Page) {
  return page.evaluate(() => (window as unknown as { backgroundWhenBodyStarts?: string }).backgroundWhenBodyStarts)
}

test('어두운 테마로 바꾸면 그 브라우저가 기억해서, 다른 글로 가도 그리기 전부터 어둡다', async ({ page }) => {
  const [first, second] = await publishedPosts(page, '테마 기억', ['테마를 바꾸는 글', '이어 읽는 글'])
  await rememberBackgroundWhenBodyStarts(page)
  await page.goto(`/posts/${first}`)
  const body = page.locator('body')
  await expect(body).toHaveCSS('background-color', LIGHT_BACKGROUND)

  await page.getByRole('button', { name: '메뉴' }).click()
  await page.getByRole('button', { name: '다크 모드' }).click()
  await expect(body).toHaveCSS('background-color', DARK_BACKGROUND)
  await expect(page.getByRole('complementary', { name: '사이드바' })).toHaveCSS('background-color', DARK_SIDEBAR)
  await expect(page.getByRole('button', { name: '라이트 모드' })).toBeVisible()

  await page.goto(`/posts/${second}`)
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('이어 읽는 글')
  expect(await backgroundWhenBodyStarts(page)).toBe(DARK_BACKGROUND)
  await expect(body).toHaveCSS('background-color', DARK_BACKGROUND)

  await page.getByRole('button', { name: '메뉴' }).click()
  await page.getByRole('button', { name: '라이트 모드' }).click()
  await expect(body).toHaveCSS('background-color', LIGHT_BACKGROUND)
  await page.reload()
  await expect(body).toHaveCSS('background-color', LIGHT_BACKGROUND)
})

test('기기 설정이 어두우면 처음부터 어둡고, 단추는 라이트 모드로 바꾼다', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'dark' })
  await rememberBackgroundWhenBodyStarts(page)
  await page.goto('/')

  expect(await backgroundWhenBodyStarts(page)).toBe(DARK_BACKGROUND)
  await expect(page.locator('body')).toHaveCSS('background-color', DARK_BACKGROUND)
  await page.getByRole('button', { name: '메뉴' }).click()
  await expect(page.getByRole('button', { name: '라이트 모드' })).toBeVisible()
  await expect(page.getByRole('button', { name: '다크 모드' })).toHaveCount(0)
})

test('넓은 화면에서 사이드바를 접어도 아이콘 줄의 단추로 테마를 바꾼다', async ({ browser, baseURL }) => {
  const wide = await browser.newContext({ baseURL, viewport: { width: 1280, height: 800 } })
  const reader = await wide.newPage()
  await reader.goto('/')
  await reader.getByRole('button', { name: '사이드바 접기' }).click()

  await reader.getByRole('button', { name: '다크 모드' }).click()
  await expect(reader.locator('body')).toHaveCSS('background-color', DARK_BACKGROUND)
  await expect(reader.getByRole('button', { name: '라이트 모드' })).toBeVisible()
  await wide.close()
})

test('자바스크립트를 끄면 기기 설정만 따르고, 테마 단추는 보이지 않는다', async ({ browser, baseURL }) => {
  const noScript = await browser.newContext({
    ...devices['Pixel 7'],
    baseURL,
    javaScriptEnabled: false,
    colorScheme: 'dark',
  })
  const reader = await noScript.newPage()
  await reader.goto('/')
  const body = reader.locator('body')
  await expect(body).toHaveCSS('background-color', DARK_BACKGROUND)

  await reader.getByRole('button', { name: '메뉴' }).click()
  await expect(reader.getByRole('navigation', { name: '블로그' })).toBeVisible()
  await expect(reader.getByRole('button', { name: /다크 모드|라이트 모드/ })).toHaveCount(0)

  await reader.emulateMedia({ colorScheme: 'light' })
  await expect(body).toHaveCSS('background-color', LIGHT_BACKGROUND)
  await noScript.close()
})
