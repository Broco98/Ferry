import { readFileSync } from 'node:fs'
import { expect, test, type Page } from '@playwright/test'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'

// 글쓰기 화면의 블록: / 메뉴, 블록 끌기, 에디터와 서버 IR이 같은 블록을 아는지.

/** 지원하는 모든 블록과 글자 서식이 든 본문(서버 테스트와 같은 파일). */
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

/** API로 글을 만들고 본문을 넣은 뒤 그 id를 돌려준다(브라우저와 같은 로그인 쿠키). */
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

/** 문서 안의 모든 노드(자기 포함). */
function nodes(doc: Doc): Doc[] {
  return [doc, ...(doc.content ?? []).flatMap(nodes)]
}

/** `/`를 치고 블록 이름의 일부를 쳐서 메뉴에서 고른다. */
async function slash(page: Page, query: string, block: string) {
  await page.keyboard.type(`/${query}`)
  const option = page.getByRole('option', { name: block, exact: true })
  await expect(option).toBeVisible()
  await expect(option).toHaveAttribute('aria-selected', 'true')
  await page.keyboard.press('Enter')
  await expect(option).toBeHidden()
}

test('주인은 / 메뉴로 지원 블록을 모두 넣고, 서버는 그 글을 받아 저장한다', async ({ page }) => {
  await logIn(page)
  await page.goto('/admin/posts')
  await page.getByRole('button', { name: ko.posts.new }).click()
  await expect(page).toHaveURL(/\/admin\/posts\/[0-9a-f-]{36}$/)
  const body = page.getByRole('textbox', { name: ko.postEdit.body })
  await body.click()
  const blocks = ko.postEdit.blocks

  // 메뉴는 이름의 일부로 거르고, 고르면 친 글자(/와 거른 말)는 남지 않는다.
  await slash(page, '제목2', blocks.heading2)
  await page.keyboard.type('소제목')
  await page.keyboard.press('Enter')

  // 글머리 목록과 그 안의 번호 목록(Tab으로 들여 쓰고, 빈 항목에서 Enter로 빠져나온다).
  await slash(page, '글머리', blocks.bulletList)
  await page.keyboard.type('글머리 하나')
  await page.keyboard.press('Enter')
  await page.keyboard.press('Tab')
  await slash(page, '번호', blocks.orderedList)
  await page.keyboard.type('안의 번호')
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')

  await slash(page, 'quote', blocks.blockquote)
  await page.keyboard.type('인용한 말')
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')

  // 메뉴는 마우스(손가락)로도 고른다.
  await page.keyboard.type('/콜')
  await page.getByRole('option', { name: blocks.callout, exact: true }).click()
  await page.keyboard.type('눈에 띄게 둘 말')
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')

  await slash(page, '코드', blocks.codeBlock)
  await page.keyboard.type('let x = 1;')
  // 코드 블록 끝에서 Enter 세 번이면 빠져나온다.
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')

  await slash(page, '구분', blocks.horizontalRule)
  await slash(page, '표', blocks.table)
  await page.keyboard.type('머리글')

  // 코드 블록의 언어를 고른다.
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
  const all = nodes(saved)
  expect(all.find((n) => n.type === 'heading')?.attrs).toEqual({ level: 2 })
  const nested = (saved.content ?? [])[1].content?.[0].content?.[1]
  expect(nested?.type, '글머리 항목 안의 번호 목록').toBe('orderedList')
  expect(all.find((n) => n.type === 'codeBlock')).toMatchObject({
    attrs: { language: 'rust' },
    content: [{ type: 'text', text: 'let x = 1;' }],
  })
  expect(all.filter((n) => n.type === 'tableHeader')).toHaveLength(3)
  expect(all.filter((n) => n.type === 'tableCell')).toHaveLength(6)
  expect(all.some((n) => n.text?.includes('/'))).toBe(false)

  // 다시 열어도 블록이 그대로 보인다.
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
})

test('모든 블록과 글자 서식이 든 글을 에디터로 열어 고쳐도 문서 모양이 그대로다', async ({ page }) => {
  // 에디터가 모르는 노드나 속성이 있으면 열 때 바꾸거나 버리므로, 저장한 문서가 fixture와 달라진다.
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
