import { devices, expect, test, type Page } from '@playwright/test'
import { E2E } from './env.ts'

const headers = { 'X-Ferry': '1' }

type Shelf = { parent: string; parentNumber: number; child: string; title: string; postNumber: number }

async function logIn(page: Page) {
  const loggedIn = await page.request.post('/api/session', { headers, data: { password: E2E.password } })
  expect(loggedIn.ok(), await loggedIn.text()).toBe(true)
}

async function newCategory(page: Page, name: string, parentId?: string): Promise<{ id: string; number: number }> {
  const created = await page.request.post('/api/categories', {
    headers,
    data: parentId ? { name, parent_id: parentId } : { name },
  })
  expect(created.status(), await created.text()).toBe(201)
  return (await created.json()) as { id: string; number: number }
}

function longBody(title: string) {
  const paragraph = (text: string) => ({ type: 'paragraph', content: [{ type: 'text', text }] })
  const code = {
    type: 'codeBlock',
    attrs: { language: 'rust' },
    content: [{ type: 'text', text: 'fn main() {\n    println!("안녕");\n}' }],
  }
  const paragraphs = Array.from({ length: 12 }, (_, index) => paragraph(`${title}의 ${index + 1}번째 문단. `.repeat(8)))
  return { type: 'doc', content: [paragraphs[0], code, ...paragraphs.slice(1)] }
}

async function shelfWithPost(page: Page, label: string): Promise<Shelf> {
  await logIn(page)
  const parent = `${label} 상위`
  const child = `${label} 하위`
  const title = `${label}에서 읽는 글`
  const parentCategory = await newCategory(page, parent)
  const childCategory = await newCategory(page, child, parentCategory.id)
  const created = await page.request.post('/api/posts', { headers })
  expect(created.status()).toBe(201)
  const post = (await created.json()) as { id: string; version: number }
  const saved = await page.request.put(`/api/posts/${post.id}`, {
    headers,
    data: { title, body: longBody(title), category_id: childCategory.id, version: post.version },
  })
  expect(saved.status(), await saved.text()).toBe(200)
  const published = await page.request.post(`/api/posts/${post.id}/publish`, {
    headers,
    data: { version: ((await saved.json()) as { version: number }).version },
  })
  expect(published.status(), await published.text()).toBe(200)
  const { number } = (await published.json()) as { number: number }
  return { parent, parentNumber: parentCategory.number, child, title, postNumber: number }
}

test('휴대폰에서는 메뉴 단추로 사이드바를 열어 카테고리로 가고, 간 화면에서는 사이드바가 닫혀 있다', async ({ page }) => {
  const shelf = await shelfWithPost(page, '서랍')
  await page.goto('/')
  const categories = page.getByRole('navigation', { name: '카테고리' })
  const menu = page.getByRole('button', { name: '메뉴' })
  await expect(categories).toBeHidden()

  await menu.click()
  await expect(categories).toBeVisible()
  await expect(menu).toHaveAttribute('aria-expanded', 'true')
  await categories.getByRole('link', { name: shelf.parent }).click()

  await expect(page).toHaveURL(`/categories/${shelf.parentNumber}`)
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(shelf.parent)
  await expect(categories).toBeHidden()
  await expect(menu).toHaveAttribute('aria-expanded', 'false')
})

test('자바스크립트를 끈 휴대폰에서도 메뉴 단추로 사이드바를 열어 카테고리로 간다', async ({ page, browser, baseURL }) => {
  const shelf = await shelfWithPost(page, '스크립트 없이')
  const noScript = await browser.newContext({ ...devices['Pixel 7'], baseURL, javaScriptEnabled: false })
  const reader = await noScript.newPage()
  await reader.goto('/')
  const categories = reader.getByRole('navigation', { name: '카테고리' })
  await expect(categories).toBeHidden()

  await reader.getByRole('button', { name: '메뉴' }).click()
  await expect(categories).toBeVisible()
  await categories.getByRole('link', { name: shelf.parent }).click()

  await expect(reader).toHaveURL(`/categories/${shelf.parentNumber}`)
  await expect(reader.getByRole('heading', { level: 1 })).toHaveText(shelf.parent)
  await noScript.close()
})

test('넓은 화면에서 사이드바를 접으면 다른 화면으로 가도 접힌 채이고, 단축키로 다시 편다', async ({
  page,
  browser,
  baseURL,
}) => {
  const shelf = await shelfWithPost(page, '접기')
  const wide = await browser.newContext({ baseURL, viewport: { width: 1280, height: 800 } })
  const reader = await wide.newPage()
  await reader.goto('/')
  const collapse = reader.getByRole('button', { name: '사이드바 접기' })
  const expand = reader.getByRole('button', { name: '사이드바 펼치기' })
  const categories = reader.getByRole('navigation', { name: '카테고리' })
  await expect(categories).toBeVisible()
  await expect(expand).toBeHidden()

  await collapse.click()
  await expect(categories).toBeHidden()
  await expect(expand).toBeVisible()

  await reader.goto(`/posts/${shelf.postNumber}`)
  await expect(reader.getByRole('heading', { level: 1 })).toHaveText(shelf.title)
  await expect(categories).toBeHidden()
  await expect(expand).toBeVisible()

  await reader.keyboard.press('ControlOrMeta+Backslash')
  await expect(categories).toBeVisible()
  await expect(expand).toBeHidden()

  await reader.goto('/')
  await expect(categories).toBeVisible()
  await wide.close()
})

test('글 페이지 맨 위에서는 위쪽 막대에 경로가 없고, 스크롤해 제목이 가려지면 경로가 나타난다', async ({ page }) => {
  const shelf = await shelfWithPost(page, '경로')
  await page.goto(`/posts/${shelf.postNumber}`)
  const crumbs = page.getByRole('navigation', { name: '경로' })
  await expect(page.getByRole('heading', { level: 1 })).toHaveText(shelf.title)
  await expect(crumbs).toBeHidden()

  await page.evaluate(() => window.scrollTo(0, 600))
  await expect(crumbs).toBeVisible()
  await expect(crumbs.getByRole('link', { name: shelf.parent })).toHaveAttribute(
    'href',
    `/categories/${shelf.parentNumber}`,
  )
  await expect(crumbs.getByRole('link', { name: shelf.child })).toBeVisible()
  await expect(crumbs).toContainText(shelf.title)

  await page.evaluate(() => window.scrollTo(0, 0))
  await expect(crumbs).toBeHidden()
})

test('공개 페이지의 글자는 Pretendard로, 코드는 JetBrains Mono로 그린다', async ({ page }) => {
  const shelf = await shelfWithPost(page, '글꼴')
  await page.goto(`/posts/${shelf.postNumber}`)
  await expect(page.locator('pre code')).toBeVisible()

  const loadedFonts = await page.evaluate(async () => {
    await document.fonts.ready
    return [...document.fonts].filter((font) => font.status === 'loaded').map((font) => font.family.replaceAll('"', ''))
  })

  expect(loadedFonts).toContain('Pretendard Variable')
  expect(loadedFonts).toContain('JetBrains Mono')
})
