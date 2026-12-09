import { devices, expect, test, type Page } from '@playwright/test'
import { E2E } from './env.ts'

const headers = { 'X-Ferry': '1' }
const POSTS = 45

async function logIn(page: Page) {
  const loggedIn = await page.request.post('/api/session', { headers, data: { password: E2E.password } })
  expect(loggedIn.ok(), await loggedIn.text()).toBe(true)
}

async function publishMany(page: Page, label: string, count: number) {
  await logIn(page)
  const category = await page.request.post('/api/categories', { headers, data: { name: label } })
  expect(category.status(), await category.text()).toBe(201)
  const { id } = (await category.json()) as { id: string }
  for (let n = 1; n <= count; n++) {
    const created = await page.request.post('/api/posts', { headers })
    const post = (await created.json()) as { id: string; version: number }
    const body = { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: `${label} ${n}번 글의 본문` }] }] }
    const saved = await page.request.put(`/api/posts/${post.id}`, {
      headers,
      data: { title: `${label} ${n}`, body, category_id: id, version: post.version },
    })
    expect(saved.status(), await saved.text()).toBe(200)
    const published = await page.request.post(`/api/posts/${post.id}/publish`, {
      headers,
      data: { version: ((await saved.json()) as { version: number }).version },
    })
    expect(published.status(), await published.text()).toBe(200)
  }
}

const items = (page: Page) => page.locator('[data-post-list] > li')

async function total(page: Page): Promise<number> {
  return Number(await page.locator('main .sec-h .n').first().innerText())
}

async function scrollToEnd(page: Page) {
  await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight))
}

test('전체 글은 끝까지 스크롤하면 20편씩 붙고, 다 받으면 모두 봤다고 알린다', async ({ page }) => {
  await publishMany(page, '이어 붙기', POSTS)
  await page.goto('/posts')
  const all = await total(page)
  expect(all).toBeGreaterThanOrEqual(POSTS)
  await expect(items(page)).toHaveCount(20)
  await expect(page.getByText(`${all}편을 모두 봤어요`)).toHaveCount(0)

  await scrollToEnd(page)
  await expect(items(page)).toHaveCount(40)

  await expect
    .poll(async () => {
      await scrollToEnd(page)
      return items(page).count()
    })
    .toBe(all)
  await expect(page.getByText(`${all}편을 모두 봤어요`)).toBeVisible()
})

test('정렬을 바꾸면 첫 20편부터 다시 보이고, 보기만 바꾸면 받은 글이 그대로다', async ({ page }) => {
  await publishMany(page, '정렬과 보기', POSTS)
  await page.goto('/posts')
  await scrollToEnd(page)
  await expect(items(page)).toHaveCount(40)
  const firstTitle = await page.locator('[data-post-list] > li .card').first().innerText()

  await page.getByRole('switch', { name: '목록으로 보기' }).click()
  await expect(page).toHaveURL(/view=list/)
  await expect(page.locator('[data-post-list]')).toHaveAttribute('data-view', 'list')
  await expect(items(page)).toHaveCount(40)
  await expect(page.locator('[data-post-list] > li .row').first()).toBeVisible()
  await expect(page.locator('[data-post-list] > li .card').first()).toBeHidden()

  await page.getByRole('link', { name: '최신순' }).click()
  await expect(page).toHaveURL(/sort=old/)
  await expect(page).toHaveURL(/view=list/)
  await expect(items(page)).toHaveCount(20)
  await expect(page.getByRole('link', { name: '오래된순' })).toBeVisible()
  expect(await page.locator('[data-post-list] > li .card').first().innerText()).not.toBe(firstTitle)
})

test('글을 열었다가 뒤로 가면 받은 글과 스크롤 위치가 그대로다', async ({ page }) => {
  await publishMany(page, '뒤로 가기', POSTS)
  await page.goto('/posts')
  await scrollToEnd(page)
  await expect(items(page)).toHaveCount(40)
  const target = items(page).nth(35)
  await target.scrollIntoViewIfNeeded()
  const before = await page.evaluate(() => window.scrollY)
  const href = await target.locator('.card').getAttribute('href')

  await target.locator('.card').click()
  await expect(page).toHaveURL(href ?? '')
  await page.goBack()

  await expect(items(page)).toHaveCount(40)
  await expect.poll(() => page.evaluate((expected) => Math.abs(window.scrollY - expected), before)).toBeLessThan(8)
})

test('자바스크립트를 끈 브라우저에서는 더 보기로 다음 20편을 보고, 정렬과 보기가 이어진다', async ({
  page,
  browser,
  baseURL,
}) => {
  await publishMany(page, '스크립트 없이 목록', POSTS)
  const noScript = await browser.newContext({ ...devices['Pixel 7'], baseURL, javaScriptEnabled: false })
  const reader = await noScript.newPage()

  await reader.goto('/posts')
  await expect(items(reader)).toHaveCount(20)
  await reader.getByRole('link', { name: '최신순' }).click()
  await expect(reader).toHaveURL(/sort=old/)
  await reader.getByRole('switch', { name: '목록으로 보기' }).click()
  await expect(reader).toHaveURL(/sort=old&view=list/)
  await expect(reader.locator('[data-post-list]')).toHaveAttribute('data-view', 'list')

  await reader.getByRole('link', { name: '더 보기' }).click()

  await expect(reader).toHaveURL(/page=2&sort=old&view=list/)
  await expect(items(reader).first()).toBeVisible()
  await expect(reader.locator('[data-post-list]')).toHaveAttribute('data-view', 'list')
  await noScript.close()
})
