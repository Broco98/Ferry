import { expect, test, type Page } from '@playwright/test'
import type { Card } from '../src/api/types/Card.ts'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'

// 영감 카드(휴대폰 화면). 기기 시간대를 한국으로 둔다: 제목이 비면 그 기기의 시각이 제목이 된다.
test.use({ timezoneId: 'Asia/Seoul' })

async function logIn(page: Page) {
  await page.goto('/admin/login')
  await page.getByLabel(ko.login.password).fill(E2E.password)
  await page.getByRole('button', { name: ko.login.submit }).click()
  await expect(page).toHaveURL(/\/admin\/$/)
}

/** 탭이 숨겨진 것처럼 visibilitychange를 보낸다(휴대폰에서 다른 앱으로 가거나 탭을 닫을 때). */
async function hideTab(page: Page) {
  await page.evaluate(() => {
    Object.defineProperty(document, 'visibilityState', { value: 'hidden', configurable: true })
    document.dispatchEvent(new Event('visibilitychange'))
  })
}

/** 카드 목록 응답에서 이 테스트가 보는 것(ts-rs의 CardList는 확장자 없는 import라 E2E에서 가져오지 못한다). */
interface CardList {
  cards: { id: string }[]
  next_cursor: string | null
}

/** 서버에 있는 카드 id들(최근 만든 순, 모든 쪽). */
async function cardIds(page: Page): Promise<string[]> {
  const ids: string[] = []
  let cursor: string | null = null
  do {
    const reply = await page.request.get(cursor ? `/api/cards?cursor=${encodeURIComponent(cursor)}` : '/api/cards')
    expect(reply.status()).toBe(200)
    const list = (await reply.json()) as CardList
    ids.push(...list.cards.map((card) => card.id))
    cursor = list.next_cursor
  } while (cursor)
  return ids
}

async function savedCard(page: Page, id: string): Promise<Card> {
  const reply = await page.request.get(`/api/cards/${id}`)
  expect(reply.status()).toBe(200)
  return (await reply.json()) as Card
}

function paragraph(text: string) {
  return { type: 'paragraph', content: [{ type: 'text', text }] }
}

const memo = (page: Page) => page.getByRole('textbox', { name: ko.cardEdit.memo })
const title = (page: Page) => page.getByRole('textbox', { name: ko.cardEdit.titleLabel })

test('제목을 비우고 메모만 쳐서 만든 카드의 제목은 그 기기의 날짜와 시간이다', async ({ page }) => {
  // 기기 시각: 한국 시간 2026-12-02 18:40
  await page.clock.setFixedTime(new Date('2026-12-02T09:40:00Z'))
  await logIn(page)
  await page.getByRole('link', { name: ko.admin.cards }).click()
  await page.getByRole('link', { name: ko.cards.new }).click()

  // 새 카드 화면에서 바로 메모를 친다.
  await expect(memo(page)).toBeFocused()
  await page.keyboard.type('버스에서 떠오른 생각')
  await expect(page.getByRole('status')).toHaveText(ko.cardEdit.save.saved)
  await expect(page).toHaveURL(/\/admin\/cards\/[0-9a-f-]{36}$/)
  await expect(title(page)).toHaveValue('2026-12-02 18:40')

  // 만든 뒤에도 같은 카드를 이어서 고친다.
  await page.keyboard.press('Enter')
  await page.keyboard.type('둘째 줄')
  await expect(page.getByRole('status')).toHaveText(ko.cardEdit.save.saved)
  const id = page.url().split('/').pop()!
  const card = await savedCard(page, id)
  expect(card.title).toBe('2026-12-02 18:40')
  expect(card.memo).toEqual({ type: 'doc', content: [paragraph('버스에서 떠오른 생각'), paragraph('둘째 줄')] })
  expect((await cardIds(page)).filter((cardId) => cardId === id)).toHaveLength(1)

  // 카드 목록에서 보인다.
  await page.getByRole('link', { name: ko.cardEdit.back }).click()
  const item = page.getByRole('link', { name: /2026-12-02 18:40/ })
  await expect(item).toContainText('버스에서 떠오른 생각')
})

test('아무것도 넣지 않으면 카드가 생기지 않는다', async ({ page }) => {
  await logIn(page)
  const before = await cardIds(page)
  await page.goto('/admin/cards/new')

  // 쳤다가 지워서 다시 비운다.
  await expect(memo(page)).toBeFocused()
  await page.keyboard.type('가')
  await page.keyboard.press('Backspace')
  // 지운 것이 메모에 보인 뒤에 제목 칸으로 간다. 휴대폰 Chrome에서 Backspace가 DOM을 바로 바꾸지 못하면
  // ProseMirror가 50ms 뒤에 직접 지우며 메모에 포커스를 다시 준다(prosemirror-view의 Android 처리).
  // 그 사이 제목 칸에 친 글자는 메모로 들어가 카드가 생긴다(사람은 그만큼 빨리 칸을 옮기지 못한다).
  await expect(memo(page)).toHaveText('')
  await title(page).fill('제목')
  await title(page).fill('')
  // 입력이 멈추고 1초가 지나도, 탭을 숨겨도, 화면을 떠나도 만들지 않는다.
  await page.waitForTimeout(1500)
  await hideTab(page)
  await page.getByRole('link', { name: ko.cardEdit.back }).click()
  await expect(page).toHaveURL(/\/admin\/cards$/)
  await page.waitForTimeout(500)

  expect(await cardIds(page)).toEqual(before)
  await expect(page.getByRole('link', { name: ko.cards.new })).toBeVisible()
})

test('주인은 카드를 열어 제목, 태그, 메모를 고치고, 확인을 거쳐 지운다', async ({ page }) => {
  await logIn(page)
  const created = await page.request.post('/api/cards', {
    headers: { 'X-Ferry': '1' },
    data: { title: '고칠 카드', tags: ['처음 태그'], memo: { type: 'doc', content: [paragraph('처음 메모')] } },
  })
  expect(created.status()).toBe(201)
  const { id } = (await created.json()) as Card

  await page.goto('/admin/cards')
  await page.getByRole('link', { name: /고칠 카드/ }).click()
  await expect(page).toHaveURL(new RegExp(`/admin/cards/${id}$`))
  await expect(title(page)).toHaveValue('고칠 카드')
  await expect(memo(page)).toHaveText('처음 메모')

  await title(page).fill('고친 카드')
  // 태그를 붙이고 뗀다. 겹치는 태그는 하나만 남는다.
  const tag = page.getByRole('textbox', { name: ko.cardEdit.tags.label })
  await tag.fill('rust')
  await tag.press('Enter')
  await tag.fill(' 블로그 ')
  await tag.press('Enter')
  await tag.fill('rust')
  await tag.press('Enter')
  await page.getByRole('button', { name: ko.cardEdit.tags.remove.replace('{{tag}}', '처음 태그') }).click()
  await expect(page.getByRole('list', { name: ko.cardEdit.tags.list }).getByRole('listitem')).toHaveText([
    'rust',
    '블로그',
  ])
  await memo(page).click()
  await page.keyboard.press('End')
  await page.keyboard.type('에 더한 글')
  await expect(page.getByRole('status')).toHaveText(ko.cardEdit.save.saved)

  const card = await savedCard(page, id)
  expect(card.title).toBe('고친 카드')
  expect(card.tags).toEqual(['rust', '블로그'])
  expect(card.memo).toEqual({ type: 'doc', content: [paragraph('처음 메모에 더한 글')] })

  // 지우기: 확인 창에서 되돌릴 수 없다고 알려 준다. 취소하면 그대로다.
  await page.getByRole('button', { name: ko.cardEdit.delete.button }).click()
  const dialog = page.getByRole('alertdialog')
  await expect(dialog).toContainText(ko.cardEdit.delete.description)
  await dialog.getByRole('button', { name: ko.cardEdit.delete.cancel }).click()
  await expect(dialog).toBeHidden()
  await expect(title(page)).toHaveValue('고친 카드')

  await page.getByRole('button', { name: ko.cardEdit.delete.button }).click()
  await dialog.getByRole('button', { name: ko.cardEdit.delete.confirm }).click()
  await expect(page).toHaveURL(/\/admin\/cards$/)
  await expect(page.getByRole('link', { name: /고친 카드/ })).toHaveCount(0)
  expect((await page.request.get(`/api/cards/${id}`)).status()).toBe(404)
})
