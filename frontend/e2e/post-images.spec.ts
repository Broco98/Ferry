import { readFileSync } from 'node:fs'
import { devices, expect, test, type Page } from '@playwright/test'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'
import { hasExif, photoWithLocation } from './photo.ts'

const png = readFileSync(new URL('../../server/tests/fixtures/images/ownership.png', import.meta.url))
const gif = readFileSync(new URL('../../server/tests/fixtures/images/photo.gif', import.meta.url))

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

const headers = { 'X-Ferry': '1' }

async function postWithBody(page: Page, body: Doc, categoryId: string | null = null): Promise<string> {
  const created = await page.request.post('/api/posts', { headers })
  expect(created.status()).toBe(201)
  const post = (await created.json()) as { id: string; version: number }
  const saved = await page.request.put(`/api/posts/${post.id}`, {
    headers,
    data: { title: '그림이 든 글', body, category_id: categoryId, version: post.version },
  })
  expect(saved.status(), await saved.text()).toBe(200)
  return post.id
}

async function savedBody(page: Page, id: string): Promise<Doc> {
  const reply = await page.request.get(`/api/posts/${id}`)
  expect(reply.status()).toBe(200)
  return ((await reply.json()) as { body: Doc }).body
}

const paragraph = (text: string): Doc => ({ type: 'paragraph', content: [{ type: 'text', text }] })

function outline(body: Doc): string[] {
  const isTrailingEmptyParagraph = (line: string, i: number, all: string[]) => i === all.length - 1 && line === ''
  return (body.content ?? [])
    .map((node) =>
      node.type === 'figure'
        ? `그림:${String(node.attrs?.src).split('.').pop()}`
        : (node.content ?? []).map((n) => n.text ?? '').join(''),
    )
    .filter((line, i, all) => !isTrailingEmptyParagraph(line, i, all))
}

const editorBody = (page: Page) => page.getByRole('textbox', { name: ko.postEdit.body })
const figuresOnScreen = (page: Page) => editorBody(page).locator('figure img[src^="/media/"]')
const uploadPlaceholder = (page: Page) => editorBody(page).getByText(ko.image.uploading)

async function holdUploads(page: Page): Promise<() => void> {
  let release!: () => void
  const released = new Promise<void>((resolve) => (release = resolve))
  await page.route('**/api/images', async (route) => {
    await released
    await route.continue()
  })
  return release
}

test('주인은 / 메뉴로 사진을 골라 글에 넣고 캡션을 달아 발행하고, 독자는 공개 페이지에서 크기와 캡션이 든 그림을 본다', async ({
  page,
  browser,
}) => {
  await logIn(page)
  const category = await page.request.post('/api/categories', { headers, data: { name: '그림 발행' } })
  expect(category.status(), await category.text()).toBe(201)
  const categoryId = ((await category.json()) as { id: string }).id
  const id = await postWithBody(page, { type: 'doc', content: [paragraph('바다에 다녀왔다')] }, categoryId)
  const photo = await photoWithLocation(page, 4000, 3000)

  await page.goto(`/admin/posts/${id}`)
  await editorBody(page).getByText('바다에 다녀왔다').click()
  await page.keyboard.press('End')
  await page.keyboard.press('Enter')

  const release = await holdUploads(page)
  const chooser = page.waitForEvent('filechooser')
  await page.keyboard.type('/그림')
  const option = page.getByRole('option', { name: ko.postEdit.blocks.figure, exact: true })
  await expect(option).toHaveAttribute('aria-selected', 'true')
  await page.keyboard.press('Enter')
  await (await chooser).setFiles([{ name: 'IMG_0001.jpg', mimeType: 'image/jpeg', buffer: photo }])
  await expect(uploadPlaceholder(page)).toBeVisible()
  release()
  await expect(figuresOnScreen(page)).toHaveCount(1)
  await expect(uploadPlaceholder(page)).toHaveCount(0)

  const caption = editorBody(page).getByRole('textbox', { name: ko.postEdit.figure.caption })
  await caption.fill('해 질 녘 <바다> & "하늘"')
  await caption.press('Enter')
  await page.keyboard.type('사진 아래 문단')
  await expect(page.getByRole('status')).toHaveText(ko.postEdit.save.saved)

  const body = await savedBody(page, id)
  expect(outline(body)).toEqual(['바다에 다녀왔다', expect.stringMatching(/^그림:(webp|jpg)$/), '사진 아래 문단'])
  const figure = (body.content ?? [])[1]
  expect(figure.attrs).toMatchObject({ width: 2560, height: 1920, caption: '해 질 녘 <바다> & "하늘"' })
  const src = String(figure.attrs?.src)
  expect(src).toMatch(/^\/media\/[0-9a-f]{64}\.(webp|jpg)$/)
  const stored = await page.request.get(src)
  expect(stored.status()).toBe(200)
  expect(hasExif(await stored.body())).toBe(false)

  await page.reload()
  await expect(figuresOnScreen(page)).toHaveCount(1)
  await expect(figuresOnScreen(page)).toHaveJSProperty('naturalWidth', 2560)
  await expect(caption).toHaveValue('해 질 녘 <바다> & "하늘"')

  await page.getByRole('button', { name: ko.postEdit.publish.button, exact: true }).click()
  const address = page.getByRole('link', { name: /\/posts\/\d+$/ })
  await expect(address).toBeVisible()
  const reader = await browser.newContext({ ...devices['Pixel 7'], javaScriptEnabled: false })
  const readerPage = await reader.newPage()
  await readerPage.goto(new URL((await address.getAttribute('href')) ?? '', page.url()).toString())
  const published = readerPage.locator('article figure')
  await expect(published.locator('img')).toHaveAttribute('src', src)
  await expect(published.locator('img')).toHaveAttribute('width', '2560')
  await expect(published.locator('img')).toHaveAttribute('height', '1920')
  await expect(published.locator('img')).toHaveAttribute('loading', 'lazy')
  await expect(published.locator('figcaption')).toHaveText('해 질 녘 <바다> & "하늘"')
  await expect(published.locator('img')).toHaveJSProperty('naturalWidth', 2560)
  const readByReader = await readerPage.request.get(src)
  expect(readByReader.status()).toBe(200)
  expect(await readByReader.body()).toEqual(await stored.body())
  await reader.close()
})

async function dataTransfer(page: Page, files: { name: string; type: string; bytes: Buffer }[], html?: string) {
  return page.evaluateHandle(
    ({ files, html }) => {
      const transfer = new DataTransfer()
      for (const file of files) {
        transfer.items.add(new File([Uint8Array.from(atob(file.base64), (c) => c.charCodeAt(0))], file.name, { type: file.type }))
      }
      if (html) transfer.setData('text/html', html)
      return transfer
    },
    { files: files.map(({ name, type, bytes }) => ({ name, type, base64: bytes.toString('base64') })), html },
  )
}

async function pasteAtCursor(page: Page, files: { name: string; type: string; bytes: Buffer }[], html?: string) {
  const transfer = await dataTransfer(page, files, html)
  await editorBody(page).evaluate((element, clipboardData) => {
    element.dispatchEvent(new ClipboardEvent('paste', { clipboardData, bubbles: true, cancelable: true }))
  }, transfer)
}

test('끌어다 놓은 사진은 놓은 문단 뒤에, 붙여 넣은 사진은 커서가 있는 문단 뒤에 들어가고, 글과 함께 복사된 그림은 붙여 넣지 않고 글만 붙여 넣는다', async ({
  page,
}) => {
  await logIn(page)
  const id = await postWithBody(page, {
    type: 'doc',
    content: [paragraph('첫 문단'), paragraph('둘째 문단'), paragraph('셋째 문단')],
  })
  await page.goto(`/admin/posts/${id}`)

  const first = editorBody(page).getByText('첫 문단', { exact: true })
  const box = (await first.boundingBox())!
  const dropped = await dataTransfer(page, [{ name: 'ownership.png', type: 'image/png', bytes: png }])
  await first.dispatchEvent('drop', {
    dataTransfer: dropped,
    clientX: box.x + box.width / 2,
    clientY: box.y + box.height / 2,
  })
  await expect(figuresOnScreen(page)).toHaveCount(1)

  await editorBody(page).getByText('둘째 문단', { exact: true }).click()
  await page.keyboard.press('End')
  await pasteAtCursor(page, [{ name: 'moving.gif', type: 'image/gif', bytes: gif }])
  await expect(figuresOnScreen(page)).toHaveCount(2)

  await expect(page.getByRole('status')).toHaveText(ko.postEdit.save.saved)
  expect(outline(await savedBody(page, id))).toEqual(['첫 문단', '그림:webp', '둘째 문단', '그림:gif', '셋째 문단'])

  await editorBody(page).getByText('셋째 문단', { exact: true }).click()
  await page.keyboard.press('End')
  await page.keyboard.press('Enter')
  const snapshotOfCopiedText = { name: 'image.png', type: 'image/png', bytes: png }
  await pasteAtCursor(page, [snapshotOfCopiedText], '<p>복사한 글</p>')
  await expect(editorBody(page)).toContainText('복사한 글')
  await expect(page.getByRole('status')).toHaveText(ko.postEdit.save.saved)
  expect(outline(await savedBody(page, id))).toEqual([
    '첫 문단',
    '그림:webp',
    '둘째 문단',
    '그림:gif',
    '셋째 문단',
    '복사한 글',
  ])
})

test('그림으로 읽을 수 없는 파일을 끌어다 놓으면 알리고 본문은 그대로다', async ({ page }) => {
  await logIn(page)
  const id = await postWithBody(page, { type: 'doc', content: [paragraph('글자만 있는 글')] })
  await page.goto(`/admin/posts/${id}`)

  const target = editorBody(page).getByText('글자만 있는 글', { exact: true })
  const box = (await target.boundingBox())!
  const dropped = await dataTransfer(page, [{ name: 'notes.jpg', type: 'image/jpeg', bytes: Buffer.from('그림이 아니다') }])
  await target.dispatchEvent('drop', { dataTransfer: dropped, clientX: box.x + 4, clientY: box.y + box.height / 2 })

  await expect(page.getByRole('alert')).toHaveText(ko.image.unreadable)
  await expect(uploadPlaceholder(page)).toHaveCount(0)
  await expect(figuresOnScreen(page)).toHaveCount(0)
  await expect(editorBody(page)).toHaveText('글자만 있는 글')
})
