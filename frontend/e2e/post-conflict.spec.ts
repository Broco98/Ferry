import { expect, test, type Browser, type Page } from '@playwright/test'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'

// 글 충돌 알림: 휴대폰과 컴퓨터에서 같은 글을 고치면, 나중에 저장하는(또는 발행하는) 쪽이 자동 저장을 멈추고 고르게 한다.
// 영감 카드 충돌 알림(card-conflict.spec.ts)과 같은 창(ko.conflict)이다.

const headers = { 'X-Ferry': '1' }

/** 글 API 응답에서 이 파일이 보는 것(src/api/types/Post.ts는 e2e의 모듈 해석으로 가져오지 못한다). */
interface Post {
  id: string
  state: 'draft' | 'public' | 'private'
  title: string
  body: { content?: unknown }
  category_id: string | null
  version: number
  number: number | null
}

async function logIn(page: Page) {
  await page.goto('/admin/login')
  await page.getByLabel(ko.login.password).fill(E2E.password)
  await page.getByRole('button', { name: ko.login.submit }).click()
  await expect(page).toHaveURL(/\/admin\/$/)
}

function doc(text: string) {
  return { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text }] }] }
}

/** 본문의 글자: 글자가 있는 문단마다 하나(에디터가 끝에 붙이는 빈 문단은 뺀다). */
function paragraphs(post: Post): string[] {
  const blocks = (post.body.content ?? []) as { content?: { text?: string }[] }[]
  return blocks.map((block) => (block.content ?? []).map((inline) => inline.text ?? '').join('')).filter(Boolean)
}

async function savedPost(page: Page, id: string): Promise<Post> {
  const reply = await page.request.get(`/api/posts/${id}`)
  expect(reply.status()).toBe(200)
  return (await reply.json()) as Post
}

/** API로 카테고리를 만든다. */
async function category(page: Page, name: string): Promise<string> {
  const reply = await page.request.post('/api/categories', { headers, data: { name } })
  expect(reply.status(), await reply.text()).toBe(201)
  return ((await reply.json()) as { id: string }).id
}

/** API로 제목, 본문 "처음 본문", 카테고리가 든 초안을 만든다. */
async function draft(page: Page, title: string, categoryId: string | null = null): Promise<Post> {
  const created = await page.request.post('/api/posts', { headers })
  expect(created.status()).toBe(201)
  const post = (await created.json()) as Post
  const saved = await page.request.put(`/api/posts/${post.id}`, {
    headers,
    data: { title, body: doc('처음 본문'), category_id: categoryId, version: post.version },
  })
  expect(saved.status(), await saved.text()).toBe(200)
  return (await saved.json()) as Post
}

const titleBox = (page: Page) => page.getByRole('textbox', { name: ko.postEdit.titleLabel, exact: true })
const body = (page: Page) => page.getByRole('textbox', { name: ko.postEdit.body })
const categorySelect = (page: Page) => page.getByRole('combobox', { name: ko.postEdit.category.label })
const conflictDialog = (page: Page) => page.getByRole('alertdialog', { name: ko.conflict.title })

/** 본문 끝에 글을 더 친다. */
async function typeAtBodyEnd(page: Page, text: string) {
  await body(page).locator('p').first().click()
  await page.keyboard.press('End')
  await page.keyboard.type(text)
}

async function openPost(page: Page, id: string) {
  await page.goto(`/admin/posts/${id}`)
  await expect(body(page)).toHaveText('처음 본문')
}

/**
 * 휴대폰(page)과 컴퓨터(새 브라우저)가 같은 글을 열고, 휴대폰이 먼저 제목과 본문을 고쳐 저장한 뒤
 * 컴퓨터가 본문을 고친다. 컴퓨터에 충돌 창이 뜬 데까지.
 */
async function conflictOnComputer(phone: Page, browser: Browser, baseURL: string | undefined, name: string) {
  const computer = await (await browser.newContext({ baseURL })).newPage()
  await logIn(phone)
  await logIn(computer)
  const { id } = await draft(phone, name)
  await openPost(phone, id)
  await openPost(computer, id)

  await titleBox(phone).fill(`${name} (휴대폰)`)
  await typeAtBodyEnd(phone, ' 휴대폰에서')
  await expect(phone.getByRole('status')).toHaveText(ko.postEdit.save.saved)

  await typeAtBodyEnd(computer, ' 컴퓨터에서')
  await expect(conflictDialog(computer)).toBeVisible()
  await expect(conflictDialog(computer)).toContainText(ko.conflict.description)
  return { computer, id }
}

test('두 기기에서 같은 글을 고치면 나중에 저장하는 쪽은 저장하지 않고 알리며, 이 기기 내용으로 덮어쓸 수 있다', async ({
  page: phone,
  browser,
  baseURL,
}) => {
  const { computer, id } = await conflictOnComputer(phone, browser, baseURL, '덮어쓸 글')

  // 고를 때까지 자동 저장을 멈춘다: 탭을 숨겨도 저장하지 않는다.
  await computer.evaluate(() => {
    Object.defineProperty(document, 'visibilityState', { value: 'hidden', configurable: true })
    document.dispatchEvent(new Event('visibilitychange'))
  })
  await computer.waitForTimeout(1500)
  const kept = await savedPost(phone, id)
  expect(kept.title).toBe('덮어쓸 글 (휴대폰)')
  expect(paragraphs(kept)).toEqual(['처음 본문 휴대폰에서'])

  await conflictDialog(computer).getByRole('button', { name: ko.conflict.overwrite }).click()

  await expect(conflictDialog(computer)).toBeHidden()
  await expect(computer.getByRole('status')).toHaveText(ko.postEdit.save.saved)
  const post = await savedPost(phone, id)
  expect(post.title).toBe('덮어쓸 글')
  expect(paragraphs(post)).toEqual(['처음 본문 컴퓨터에서'])
  expect(post.version).toBeGreaterThan(kept.version)
})

test('충돌 창에서 다른 기기 내용을 불러오면 제목과 본문이 그 내용으로 바뀌고, 이어 고친 것은 그 위에 저장된다', async ({
  page: phone,
  browser,
  baseURL,
}) => {
  const { computer, id } = await conflictOnComputer(phone, browser, baseURL, '불러올 글')

  await conflictDialog(computer).getByRole('button', { name: ko.conflict.load }).click()

  await expect(conflictDialog(computer)).toBeHidden()
  await expect(titleBox(computer)).toHaveValue('불러올 글 (휴대폰)')
  await expect(body(computer)).toHaveText('처음 본문 휴대폰에서')
  expect(paragraphs(await savedPost(phone, id))).toEqual(['처음 본문 휴대폰에서'])

  // 불러온 뒤에는 충돌 없이 이어서 저장한다.
  await typeAtBodyEnd(computer, ', 컴퓨터가 이었다')
  await expect(computer.getByRole('status')).toHaveText(ko.postEdit.save.saved)
  await expect(conflictDialog(computer)).toBeHidden()
  const post = await savedPost(phone, id)
  expect(post.title).toBe('불러올 글 (휴대폰)')
  expect(paragraphs(post)).toEqual(['처음 본문 휴대폰에서, 컴퓨터가 이었다'])
})

test('다른 기기가 고친 뒤에 발행하면 발행하지 않고 알리며, 다른 기기 내용을 불러와 발행할 수 있다', async ({
  page: phone,
  browser,
  baseURL,
}) => {
  const computer = await (await browser.newContext({ baseURL })).newPage()
  await logIn(phone)
  await logIn(computer)
  const { id } = await draft(phone, '발행할 글', await category(phone, '충돌 발행'))
  await openPost(phone, id)
  await openPost(computer, id)
  await typeAtBodyEnd(phone, ' 휴대폰에서')
  await expect(phone.getByRole('status')).toHaveText(ko.postEdit.save.saved)

  // 컴퓨터는 고친 것 없이 본 그대로 발행하려 한다.
  await computer.getByRole('button', { name: ko.postEdit.publish.button }).click()

  await expect(conflictDialog(computer)).toBeVisible()
  expect((await savedPost(phone, id)).state).toBe('draft')

  await conflictDialog(computer).getByRole('button', { name: ko.conflict.load }).click()
  await expect(body(computer)).toHaveText('처음 본문 휴대폰에서')
  await computer.getByRole('button', { name: ko.postEdit.publish.button }).click()
  await expect(computer.getByText(ko.posts.state.public, { exact: true })).toBeVisible()
  const post = await savedPost(phone, id)
  expect(post.state).toBe('public')
  const reader = await phone.request.get(`/posts/${post.number}`)
  expect(await reader.text()).toContain('처음 본문 휴대폰에서')
})

test('다른 기기에서 글의 카테고리를 지운 뒤 이 기기 내용으로 덮어쓰면, 카테고리를 비우고 저장한다', async ({ page }) => {
  await logIn(page)
  const categoryId = await category(page, '다른 기기가 지울 카테고리')
  const { id } = await draft(page, '카테고리가 지워질 글', categoryId)
  await openPost(page, id)
  await expect(categorySelect(page)).toHaveValue(categoryId)

  // 다른 기기에서 카테고리를 지우면 글의 카테고리가 비고 version이 오른다.
  const deleted = await page.request.delete(`/api/categories/${categoryId}`, { headers })
  expect(deleted.status(), await deleted.text()).toBe(204)
  await typeAtBodyEnd(page, ' 이 기기에서')
  await expect(conflictDialog(page)).toBeVisible()

  await conflictDialog(page).getByRole('button', { name: ko.conflict.overwrite }).click()

  await expect(conflictDialog(page)).toBeHidden()
  await expect(page.getByRole('status')).toHaveText(ko.postEdit.save.saved)
  await expect(categorySelect(page)).toHaveValue('')
  const post = await savedPost(page, id)
  expect(post.category_id).toBeNull()
  expect(paragraphs(post)).toEqual(['처음 본문 이 기기에서'])
})

test('불러온 글에 이 화면이 모르는 블록이 있으면 본문을 고치지 못하게 하고 알리며, 본문은 받은 그대로 둔다', async ({
  page,
}) => {
  await logIn(page)
  const created = await draft(page, '새 블록이 든 글')
  await openPost(page, created.id)
  // 다른 기기(더 새 Ferry)가 이 화면이 모르는 블록을 넣어 저장했다.
  // 이 서버도 그 블록을 모르므로, 충돌 응답의 지금 글에 블록을 넣어 흉내 낸다.
  const saved = await page.request.put(`/api/posts/${created.id}`, {
    headers,
    data: { title: '다른 기기 제목', body: doc('다른 기기 본문'), category_id: null, version: created.version },
  })
  expect(saved.status(), await saved.text()).toBe(200)
  const theirBody = {
    type: 'doc',
    content: [
      { type: 'paragraph', content: [{ type: 'text', text: '다른 기기 본문' }] },
      { type: 'futureBlock', attrs: { id: 'x' } },
    ],
  }
  await page.route(`**/api/posts/${created.id}`, async (route) => {
    const response = await route.fetch()
    if (response.status() !== 409) return route.fulfill({ response })
    const json = (await response.json()) as { error: { current: { body: unknown } } }
    json.error.current.body = theirBody
    return route.fulfill({ response, json })
  })
  await typeAtBodyEnd(page, ' 이 기기에서')
  await conflictDialog(page).getByRole('button', { name: ko.conflict.load }).click()

  await expect(conflictDialog(page)).toBeHidden()
  await expect(page.getByText(ko.postEdit.unknownContent)).toBeVisible()
  await expect(body(page)).toHaveAttribute('contenteditable', 'false')
  await expect(page.getByRole('button', { name: ko.postEdit.toolbar.bold })).toHaveCount(0)

  // 제목을 고쳐도 본문은 받은 그대로 보낸다(에디터가 모르는 블록을 빼고 지우지 않는다).
  const put = page.waitForRequest((request) => request.method() === 'PUT')
  await titleBox(page).fill('이 기기 제목')
  expect((await put).postDataJSON()).toMatchObject({ title: '이 기기 제목', body: theirBody })
})
