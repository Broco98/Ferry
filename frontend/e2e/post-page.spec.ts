import { expect, test, type Page } from '@playwright/test'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'

const headers = { 'X-Ferry': '1' }

type Node = { type: string; attrs?: Record<string, unknown>; content?: Node[]; text?: string }

const paragraph = (text: string): Node => ({ type: 'paragraph', content: [{ type: 'text', text }] })
const heading = (level: number, text: string): Node => ({ type: 'heading', attrs: { level }, content: [{ type: 'text', text }] })
const code = (text: string): Node => ({ type: 'codeBlock', attrs: { language: 'rust' }, content: [{ type: 'text', text }] })
const longParagraphs = (label: string, count: number) =>
  Array.from({ length: count }, (_, index) => paragraph(`${label}의 ${index + 1}번째 문단. `.repeat(12)))

async function logIn(page: Page) {
  const loggedIn = await page.request.post('/api/session', { headers, data: { password: E2E.password } })
  expect(loggedIn.ok(), await loggedIn.text()).toBe(true)
}

async function publishedPost(page: Page, label: string, content: Node[]): Promise<{ id: string; number: number }> {
  await logIn(page)
  const category = await page.request.post('/api/categories', { headers, data: { name: `${label} 카테고리` } })
  expect(category.status(), await category.text()).toBe(201)
  const categoryId = ((await category.json()) as { id: string }).id
  const created = await page.request.post('/api/posts', { headers })
  expect(created.status()).toBe(201)
  const post = (await created.json()) as { id: string; version: number }
  const saved = await page.request.put(`/api/posts/${post.id}`, {
    headers,
    data: { title: `${label} 글`, body: { type: 'doc', content }, category_id: categoryId, version: post.version },
  })
  expect(saved.status(), await saved.text()).toBe(200)
  const published = await page.request.post(`/api/posts/${post.id}/publish`, {
    headers,
    data: { version: ((await saved.json()) as { version: number }).version },
  })
  expect(published.status(), await published.text()).toBe(200)
  return { id: post.id, number: ((await published.json()) as { number: number }).number }
}

function sectionedBody(label: string): Node[] {
  return [
    heading(1, '들어가며'),
    ...longParagraphs(label, 6),
    heading(2, '준비할 것'),
    ...longParagraphs(label, 6),
    heading(1, '본론'),
    ...longParagraphs(label, 6),
    heading(1, '정리'),
    paragraph('짧은 끝 문단'),
  ]
}

const wideScreen = { width: 1440, height: 900 }

test('자바스크립트를 끈 브라우저에서도 차례 항목을 누르면 그 제목으로 간다', async ({ page, browser, baseURL }) => {
  const post = await publishedPost(page, '스크립트 없는 차례', sectionedBody('스크립트 없는 차례'))
  const noScript = await browser.newContext({ baseURL, viewport: wideScreen, javaScriptEnabled: false })
  const reader = await noScript.newPage()
  await reader.goto(`/posts/${post.number}`)
  const toc = reader.getByRole('navigation', { name: '차례' })
  const target = reader.getByRole('heading', { level: 2, name: '본론' })
  await expect(target).not.toBeInViewport()

  await toc.getByRole('link', { name: '본론' }).click()

  await expect(reader).toHaveURL(new RegExp(`/posts/${post.number}#${encodeURIComponent('본론')}$`))
  await expect(target).toBeInViewport()
  await noScript.close()
})

test('차례에서 마지막 제목을 누르면 글이 끝나 그 제목이 위까지 오지 못해도 그 항목이 켜진다', async ({
  page,
  browser,
  baseURL,
}) => {
  const post = await publishedPost(page, '끝 제목', sectionedBody('끝 제목'))
  const wide = await browser.newContext({ baseURL, viewport: wideScreen })
  const reader = await wide.newPage()
  await reader.goto(`/posts/${post.number}`)
  const toc = reader.getByRole('navigation', { name: '차례' })
  const reading = toc.locator('a[aria-current="location"]')

  await toc.getByRole('link', { name: '준비할 것' }).click()
  await expect(reading).toHaveText('준비할 것')

  await toc.getByRole('link', { name: '정리' }).click()
  await expect(reading).toHaveText('정리')
  await expect(reading).toHaveCount(1)

  await reader.mouse.wheel(0, -200)
  await expect(reading).not.toHaveText('정리')
  await wide.close()
})

test('차례에서 누른 제목은 맨 아래에서 다른 제목이 더 보여도 켜지고, 독자가 직접 스크롤할 때까지 그대로다', async ({
  page,
  browser,
  baseURL,
}) => {
  const post = await publishedPost(page, '누른 제목', [
    heading(1, '들어가며'),
    ...longParagraphs('누른 제목', 10),
    heading(1, '본론'),
    paragraph('짧은 본론'),
    heading(1, '정리'),
    paragraph('짧은 정리'),
  ])
  const wide = await browser.newContext({ baseURL, viewport: wideScreen })
  const reader = await wide.newPage()
  await reader.goto(`/posts/${post.number}`)
  const toc = reader.getByRole('navigation', { name: '차례' })
  const reading = toc.locator('a[aria-current="location"]')

  await toc.getByRole('link', { name: '본론' }).click()

  await expect(reader.getByRole('heading', { level: 2, name: '정리' })).toBeInViewport()
  await expect(reading).toHaveText('본론')

  await reader.mouse.wheel(0, 100)
  await expect(reading).toHaveText('정리')
  await wide.close()
})

test('넓은 화면에서 사이드바를 연 채로는 1360px부터, 접으면 1181px부터 차례가 보인다', async ({ page, browser, baseURL }) => {
  const post = await publishedPost(page, '차례 폭', sectionedBody('차례 폭'))
  const wide = await browser.newContext({ baseURL, viewport: { width: 1359, height: 900 } })
  const reader = await wide.newPage()
  await reader.goto(`/posts/${post.number}`)
  const toc = reader.getByRole('navigation', { name: '차례' })
  await expect(toc).toBeHidden()

  await reader.setViewportSize({ width: 1360, height: 900 })
  await expect(toc).toBeVisible()
  expect((await toc.boundingBox())?.width).toBeGreaterThanOrEqual(180)

  await reader.setViewportSize({ width: 1181, height: 900 })
  await expect(toc).toBeHidden()
  await reader.getByRole('button', { name: '사이드바 접기' }).click()
  await expect(toc).toBeVisible()

  await reader.setViewportSize({ width: 1180, height: 900 })
  await expect(toc).toBeHidden()
  await wide.close()
})

test('링크 복사 단추를 누르면 글 주소를 복사하고 복사했다고 알린다', async ({ page, browser, baseURL }) => {
  const copiedCode = 'fn main() {\n    let s = "<a> & b"; // 끝\n}'
  const post = await publishedPost(page, '링크 복사', [paragraph('나눌 글'), code(copiedCode)])
  const reader = await browser.newContext({ baseURL, viewport: wideScreen })
  await reader.grantPermissions(['clipboard-read', 'clipboard-write'])
  const readerPage = await reader.newPage()
  await readerPage.goto(`/posts/${post.number}`)

  await readerPage.getByRole('button', { name: '링크 복사' }).click()

  await expect(readerPage.getByRole('status')).toHaveText('링크를 복사했어요')
  expect(await readerPage.evaluate(() => navigator.clipboard.readText())).toBe(`${baseURL}/posts/${post.number}`)

  await readerPage.getByRole('button', { name: '복사', exact: true }).click()

  await expect(readerPage.getByRole('status')).toHaveText('코드를 복사했어요')
  expect(await readerPage.evaluate(() => navigator.clipboard.readText())).toBe(copiedCode)
  await reader.close()
})

test('같은 문서를 글쓰기 화면과 공개 글 페이지에서 열면 본문 글꼴, 크기, 줄 간격이 같다', async ({ page }) => {
  const post = await publishedPost(page, '같은 모양', [
    heading(1, '첫 제목'),
    paragraph('본문 문단'),
    heading(2, '둘째 제목'),
    code('let x = 1;'),
  ])
  const looks = (selectors: Record<string, string>) =>
    page.evaluate((selectors) => {
      const look = (selector: string) => {
        const element = document.querySelector(selector)
        if (!element) return null
        const style = getComputedStyle(element)
        return { font: style.fontFamily, size: style.fontSize, lineHeight: style.lineHeight, weight: style.fontWeight }
      }
      return Object.fromEntries(Object.entries(selectors).map(([name, selector]) => [name, look(selector)]))
    }, selectors)

  await page.goto(`/admin/posts/${post.id}`)
  const editorBody = page.getByRole('textbox', { name: ko.postEdit.body })
  await expect(editorBody.getByText('본문 문단')).toBeVisible()
  const inEditor = await looks({
    paragraph: '.post-body > p',
    firstHeading: '.post-body > h1',
    secondHeading: '.post-body > h2',
    code: '.post-body pre code',
  })

  await page.goto(`/posts/${post.number}`)
  await expect(page.getByText('본문 문단')).toBeVisible()
  const published = await looks({
    paragraph: '.post-body > p',
    firstHeading: '.post-body > h2',
    secondHeading: '.post-body > h3',
    code: '.post-body pre code',
  })

  expect(inEditor.paragraph).not.toBeNull()
  expect(published).toEqual(inEditor)
  expect(published.paragraph).toMatchObject({ size: '17px' })
})
