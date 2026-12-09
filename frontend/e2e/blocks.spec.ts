import { readFileSync } from 'node:fs'
import { devices, expect, test, type Page } from '@playwright/test'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'

const allBlocks = JSON.parse(
  readFileSync(new URL('../../server/tests/fixtures/all-blocks.json', import.meta.url), 'utf8'),
) as Doc

interface Doc {
  type: string
  attrs?: Record<string, unknown>
  content?: Doc[]
  text?: string
}

async function logIn(page: Page) {
  await page.goto('/admin/login')
  await page.getByLabel(ko.login.password).fill(E2E.password)
  await page.getByRole('button', { name: ko.login.submit }).click()
  await expect(page).toHaveURL(/\/admin\/$/)
}

async function postWithBody(page: Page, body: Doc): Promise<string> {
  const headers = { 'X-Ferry': '1' }
  const created = await page.request.post('/api/posts', { headers })
  expect(created.status()).toBe(201)
  const post = (await created.json()) as { id: string; version: number }
  const saved = await page.request.put(`/api/posts/${post.id}`, {
    headers,
    data: { title: 'E2E 블록', body, version: post.version },
  })
  expect(saved.status(), await saved.text()).toBe(200)
  return post.id
}

async function savedBody(page: Page, id: string): Promise<Doc> {
  const reply = await page.request.get(`/api/posts/${id}`)
  expect(reply.status()).toBe(200)
  return ((await reply.json()) as { body: Doc }).body
}

function postId(page: Page): string {
  const match = /\/admin\/posts\/([0-9a-f-]{36})$/.exec(page.url())
  if (!match) throw new Error(`글쓰기 화면이 아니다: ${page.url()}`)
  return match[1]
}

function selfAndDescendants(doc: Doc): Doc[] {
  return [doc, ...(doc.content ?? []).flatMap(selfAndDescendants)]
}

async function pickFromSlashMenu(page: Page, query: string, block: string) {
  await page.keyboard.type(`/${query}`)
  const option = page.getByRole('option', { name: block, exact: true })
  await expect(option).toBeVisible()
  await expect(option).toHaveAttribute('aria-selected', 'true')
  await page.keyboard.press('Enter')
  await expect(option).toBeHidden()
}

test('주인은 / 메뉴로 지원 블록을 모두 넣고 카테고리를 골라 발행하고, 독자는 자바스크립트 없이 블록을 모두 보며, 고친 내용은 다시 발행해야 독자에게 보인다', async ({
  page,
  browser,
}) => {
  await logIn(page)
  const publishCategory = await page.request.post('/api/categories', {
    headers: { 'X-Ferry': '1' },
    data: { name: '블록 발행' },
  })
  expect(publishCategory.status(), await publishCategory.text()).toBe(201)
  await page.goto('/admin/posts')
  await page.getByRole('button', { name: ko.posts.new }).click()
  await expect(page).toHaveURL(/\/admin\/posts\/[0-9a-f-]{36}$/)
  const body = page.getByRole('textbox', { name: ko.postEdit.body })
  await body.click()
  const blocks = ko.postEdit.blocks

  await pickFromSlashMenu(page, '제목2', blocks.heading2)
  await page.keyboard.type('소제목')
  await page.keyboard.press('Enter')

  await pickFromSlashMenu(page, '글머리', blocks.bulletList)
  await page.keyboard.type('글머리 하나')
  await page.keyboard.press('Enter')
  await page.keyboard.press('Tab')
  await pickFromSlashMenu(page, '번호', blocks.orderedList)
  await page.keyboard.type('안의 번호')
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')

  await pickFromSlashMenu(page, 'quote', blocks.blockquote)
  await page.keyboard.type('인용한 말')
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')

  await page.keyboard.type('/콜')
  await page.getByRole('option', { name: blocks.callout, exact: true }).click()
  await page.keyboard.type('눈에 띄게 둘 말')
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')

  await pickFromSlashMenu(page, '코드', blocks.codeBlock)
  await page.keyboard.type('let x = 1;')
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')

  await pickFromSlashMenu(page, '구분', blocks.horizontalRule)
  await pickFromSlashMenu(page, '표', blocks.table)
  await page.keyboard.type('머리글')

  await page.getByRole('combobox', { name: ko.postEdit.code.language }).selectOption('rust')

  await expect(page.getByRole('status')).toHaveText(ko.postEdit.save.saved)
  const saved = await savedBody(page, postId(page))
  const top = (saved.content ?? []).map((node) => node.type)
  expect(top).toEqual([
    'heading',
    'bulletList',
    'blockquote',
    'callout',
    'codeBlock',
    'horizontalRule',
    'table',
    'paragraph',
  ])
  const all = selfAndDescendants(saved)
  expect(all.find((n) => n.type === 'heading')?.attrs).toEqual({ level: 2 })
  const nested = (saved.content ?? [])[1].content?.[0].content?.[1]
  expect(nested?.type, '글머리 항목 안의 번호 목록').toBe('orderedList')
  expect(all.find((n) => n.type === 'codeBlock')).toMatchObject({
    attrs: { language: 'rust' },
    content: [{ type: 'text', text: 'let x = 1;' }],
  })
  expect(all.filter((n) => n.type === 'tableHeader')).toHaveLength(3)
  expect(all.filter((n) => n.type === 'tableCell')).toHaveLength(6)
  const slashQueryLeftInText = all.some((n) => n.text?.includes('/'))
  expect(slashQueryLeftInText).toBe(false)

  await page.reload()
  const reopened = page.getByRole('textbox', { name: ko.postEdit.body })
  await expect(reopened.locator('h2')).toHaveText('소제목')
  await expect(reopened.locator('ul > li > ol > li')).toHaveText('안의 번호')
  await expect(reopened.locator('blockquote')).toHaveText('인용한 말')
  await expect(reopened.locator('aside[data-callout]')).toHaveText('눈에 띄게 둘 말')
  await expect(reopened.locator('pre')).toHaveText('let x = 1;')
  await expect(page.getByRole('combobox', { name: ko.postEdit.code.language })).toHaveValue('rust')
  await expect(reopened.locator('hr')).toHaveCount(1)
  await expect(reopened.locator('th').first()).toHaveText('머리글')

  const publish = page.getByRole('button', { name: ko.postEdit.publish.button, exact: true })
  await publish.click()
  await expect(page.getByText(ko.postEdit.publish.needCategory)).toBeVisible()

  await page.getByRole('textbox', { name: ko.postEdit.titleLabel, exact: true }).fill('모든 블록이 든 글')
  await page.getByRole('combobox', { name: ko.postEdit.category.label, exact: true }).selectOption({ label: '블록 발행' })
  await publish.click()

  const address = page.getByRole('link', { name: /\/posts\/\d+$/ })
  await expect(address).toBeVisible()
  await expect(page.getByText(ko.posts.state.public, { exact: true })).toBeVisible()
  const href = await address.getAttribute('href')
  expect(href).toMatch(/^\/posts\/\d+$/)

  const reader = await browser.newContext({ ...devices['Pixel 7'], javaScriptEnabled: false })
  const readerPage = await reader.newPage()
  await readerPage.goto(new URL(href ?? '', page.url()).toString())
  await expect(readerPage.locator('h1')).toHaveText('모든 블록이 든 글')
  const article = readerPage.locator('article')
  const heading2UnderPostTitle = article.getByRole('heading', { level: 3, name: '소제목', exact: true })
  await expect(heading2UnderPostTitle).toBeVisible()
  await expect(article.locator('ul > li')).toContainText('글머리 하나')
  await expect(article.locator('ul > li > ol > li')).toHaveText('안의 번호')
  await expect(article.locator('blockquote')).toHaveText('인용한 말')
  await expect(article.locator('aside[data-callout]')).toHaveText('눈에 띄게 둘 말')
  await expect(article.locator('pre')).toHaveText('let x = 1;')
  await expect(article.getByText('rust', { exact: true })).toBeVisible()
  await expect(article.locator('hr')).toBeVisible()
  await expect(article.locator('th').first()).toHaveText('머리글')
  for (const block of ['h3', 'ul', 'blockquote', 'aside[data-callout]', 'pre', 'table']) {
    await expect(article.locator(block).first(), block).toBeVisible()
  }

  await page.getByRole('textbox', { name: ko.postEdit.titleLabel, exact: true }).fill('고친 제목')
  const changed = page.getByText(ko.postEdit.publish.changed, { exact: true })
  await expect(changed).toBeVisible()
  await readerPage.reload()
  await expect(readerPage.locator('h1')).toHaveText('모든 블록이 든 글')
  await page.getByRole('button', { name: ko.postEdit.publish.republish, exact: true }).click()
  await expect(changed).toBeHidden()
  await readerPage.reload()
  await expect(readerPage.locator('h1')).toHaveText('고친 제목')
  await reader.close()
})

test('에디터는 서버가 아는 모든 블록과 글자 서식을 알아서, 그런 글을 열어 고쳐도 문서 모양이 그대로다', async ({ page }) => {
  await logIn(page)
  const id = await postWithBody(page, allBlocks)

  await page.goto(`/admin/posts/${id}`)
  const body = page.getByRole('textbox', { name: ko.postEdit.body })
  await body.locator(':scope > p').last().click()
  await page.keyboard.type('x')
  await page.keyboard.press('Backspace')

  await expect(page.getByRole('status')).toHaveText(ko.postEdit.save.saved)
  expect(await savedBody(page, id)).toEqual(allBlocks)
})

test('주인은 블록을 끌어 순서를 바꾸고, 바뀐 순서로 저장된다', async ({ page }) => {
  await logIn(page)
  const paragraph = (text: string): Doc => ({ type: 'paragraph', content: [{ type: 'text', text }] })
  const id = await postWithBody(page, {
    type: 'doc',
    content: [paragraph('하나'), paragraph('둘'), paragraph('셋')],
  })

  await page.goto(`/admin/posts/${id}`)
  const body = page.getByRole('textbox', { name: ko.postEdit.body })
  const first = body.getByText('하나', { exact: true })
  const last = body.getByText('셋', { exact: true })
  await last.hover()
  const handle = page.getByRole('button', { name: ko.postEdit.dragHandle })
  await expect(handle).toBeVisible()
  await handle.dragTo(first, { targetPosition: { x: 4, y: 2 } })

  await expect(body.locator(':scope > p')).toHaveText(['셋', '하나', '둘'])
  await expect(page.getByRole('status')).toHaveText(ko.postEdit.save.saved)
  const saved = await savedBody(page, id)
  expect((saved.content ?? []).map((n) => n.content?.[0]?.text)).toEqual(['셋', '하나', '둘'])
})
