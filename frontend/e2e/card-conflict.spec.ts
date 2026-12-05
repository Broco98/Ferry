import { expect, test, type Browser, type Page } from '@playwright/test'
import type { Card } from '../src/api/types/Card.ts'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'

const LONGER_THAN_AUTOSAVE_DELAY = 1500

async function logIn(page: Page) {
  await page.goto('/admin/login')
  await page.getByLabel(ko.login.password).fill(E2E.password)
  await page.getByRole('button', { name: ko.login.submit }).click()
  await expect(page).toHaveURL(/\/admin\/$/)
}

async function hideTab(page: Page) {
  await page.evaluate(() => {
    Object.defineProperty(document, 'visibilityState', { value: 'hidden', configurable: true })
    document.dispatchEvent(new Event('visibilitychange'))
  })
}

function paragraph(text: string) {
  return { type: 'paragraph', content: [{ type: 'text', text }] }
}

async function savedCard(page: Page, id: string): Promise<Card> {
  const reply = await page.request.get(`/api/cards/${id}`)
  expect(reply.status()).toBe(200)
  return (await reply.json()) as Card
}

const memo = (page: Page) => page.getByRole('textbox', { name: ko.cardEdit.memo })
const title = (page: Page) => page.getByRole('textbox', { name: ko.cardEdit.titleLabel })
const conflictDialog = (page: Page) => page.getByRole('alertdialog', { name: ko.conflict.title })

async function typeAtMemoEnd(page: Page, text: string) {
  await memo(page).click()
  await page.keyboard.press('End')
  await page.keyboard.type(text)
}

async function conflictOnComputer(phone: Page, browser: Browser, baseURL: string | undefined, name: string) {
  const computer = await (await browser.newContext({ baseURL })).newPage()
  await logIn(phone)
  await logIn(computer)
  const created = await phone.request.post('/api/cards', {
    headers: { 'X-Ferry': '1' },
    data: { title: name, tags: [], memo: { type: 'doc', content: [paragraph('처음 메모')] } },
  })
  expect(created.status()).toBe(201)
  const { id } = (await created.json()) as Card
  for (const page of [phone, computer]) {
    await page.goto(`/admin/cards/${id}`)
    await expect(memo(page)).toHaveText('처음 메모')
  }

  await title(phone).fill(`${name} (휴대폰)`)
  await typeAtMemoEnd(phone, ' 휴대폰에서')
  await expect(phone.getByRole('status')).toHaveText(ko.cardEdit.save.saved)

  await typeAtMemoEnd(computer, ' 컴퓨터에서')
  await expect(conflictDialog(computer)).toBeVisible()
  await expect(conflictDialog(computer)).toContainText(ko.conflict.description)
  return { computer, id }
}

test('두 기기에서 같은 카드를 고치면 나중에 저장하는 쪽은 고를 때까지 저장하지 않고 알리며, 이 기기 내용으로 덮어쓸 수 있다', async ({
  page: phone,
  browser,
  baseURL,
}) => {
  const { computer, id } = await conflictOnComputer(phone, browser, baseURL, '덮어쓸 카드')

  await hideTab(computer)
  await computer.waitForTimeout(LONGER_THAN_AUTOSAVE_DELAY)
  const kept = await savedCard(phone, id)
  expect(kept.title).toBe('덮어쓸 카드 (휴대폰)')
  expect(kept.memo).toEqual({ type: 'doc', content: [paragraph('처음 메모 휴대폰에서')] })

  await conflictDialog(computer).getByRole('button', { name: ko.conflict.overwrite }).click()

  await expect(conflictDialog(computer)).toBeHidden()
  await expect(computer.getByRole('status')).toHaveText(ko.cardEdit.save.saved)
  const card = await savedCard(phone, id)
  expect(card.title).toBe('덮어쓸 카드')
  expect(card.memo).toEqual({ type: 'doc', content: [paragraph('처음 메모 컴퓨터에서')] })
  expect(card.version).toBeGreaterThan(kept.version)
})

test('카드의 메모에 이 화면이 모르는 블록이 있으면 메모를 고치지 못하게 하고 알리며, 메모는 받은 그대로 둔다', async ({
  page,
}) => {
  await logIn(page)
  const created = await page.request.post('/api/cards', {
    headers: { 'X-Ferry': '1' },
    data: { title: '새 블록이 든 카드', tags: [], memo: { type: 'doc', content: [paragraph('처음 메모')] } },
  })
  expect(created.status()).toBe(201)
  const { id } = (await created.json()) as Card
  const memoFromNewerFerry = {
    type: 'doc',
    content: [paragraph('다른 기기 메모'), { type: 'futureBlock', attrs: { id: 'x' } }],
  }
  await page.route(`**/api/cards/${id}`, async (route) => {
    if (route.request().method() !== 'GET') return route.fallback()
    const response = await route.fetch()
    const json = (await response.json()) as Card
    return route.fulfill({ response, json: { ...json, memo: memoFromNewerFerry } })
  })

  await page.goto(`/admin/cards/${id}`)

  await expect(page.getByText(ko.cardEdit.unknownContent)).toBeVisible()
  await expect(memo(page)).toHaveAttribute('contenteditable', 'false')
  await expect(page.getByRole('button', { name: ko.cardEdit.image.add })).toHaveCount(0)

  const put = page.waitForRequest((request) => request.method() === 'PUT')
  await title(page).fill('이 기기 제목')
  expect((await put).postDataJSON()).toMatchObject({ title: '이 기기 제목', memo: memoFromNewerFerry })
})

test('충돌 창에서 다른 기기 내용을 불러오면 화면이 그 내용으로 바뀌고, 이어 고친 것은 그 위에 저장된다', async ({
  page: phone,
  browser,
  baseURL,
}) => {
  const { computer, id } = await conflictOnComputer(phone, browser, baseURL, '불러올 카드')

  await conflictDialog(computer).getByRole('button', { name: ko.conflict.load }).click()

  await expect(conflictDialog(computer)).toBeHidden()
  await expect(title(computer)).toHaveValue('불러올 카드 (휴대폰)')
  await expect(memo(computer)).toHaveText('처음 메모 휴대폰에서')
  const phoneCard = await savedCard(phone, id)
  expect(phoneCard.memo).toEqual({ type: 'doc', content: [paragraph('처음 메모 휴대폰에서')] })

  await typeAtMemoEnd(computer, ', 컴퓨터가 이었다')
  await expect(computer.getByRole('status')).toHaveText(ko.cardEdit.save.saved)
  await expect(conflictDialog(computer)).toBeHidden()
  const card = await savedCard(phone, id)
  expect(card.title).toBe('불러올 카드 (휴대폰)')
  expect(card.memo).toEqual({ type: 'doc', content: [paragraph('처음 메모 휴대폰에서, 컴퓨터가 이었다')] })
})
