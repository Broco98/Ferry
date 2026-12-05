import { expect, test, type Page } from '@playwright/test'
import type { Card } from '../src/api/types/Card.ts'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'

const thisRun = Date.now().toString(36)
const CARDS_PER_PAGE = 50

async function logIn(page: Page) {
  await page.goto('/admin/login')
  await page.getByLabel(ko.login.password).fill(E2E.password)
  await page.getByRole('button', { name: ko.login.submit }).click()
  await expect(page).toHaveURL(/\/admin\/$/)
}

function memoOf(text: string) {
  return { type: 'doc', content: [text ? { type: 'paragraph', content: [{ type: 'text', text }] } : { type: 'paragraph' }] }
}

async function createCard(page: Page, title: string, tags: string[], memo = ''): Promise<Card> {
  const reply = await page.request.post('/api/cards', {
    headers: { 'X-Ferry': '1' },
    data: { title, tags, memo: memoOf(memo) },
  })
  expect(reply.status()).toBe(201)
  return (await reply.json()) as Card
}

async function savedCard(page: Page, id: string): Promise<Card> {
  const reply = await page.request.get(`/api/cards/${id}`)
  expect(reply.status()).toBe(200)
  return (await reply.json()) as Card
}

test('카드 목록에서 태그를 골라 거르고, 스크롤하면 이어 받고, 검색하고, 정렬을 바꾸며, 카드를 열었다가 돌아와도 고른 것이 남는다', async ({
  page,
}) => {
  await logIn(page)
  const many = `묶음${thisRun}`
  const pair = `둘${thisRun}`
  const memoWord = `바다${thisRun}`
  const cardCount = CARDS_PER_PAGE + 2
  let first: Card | undefined
  for (let n = 1; n <= cardCount; n++) {
    const card = await createCard(page, `${thisRun} 카드 ${n}`, n <= 2 ? [many, pair] : [many], n === 1 ? `${memoWord}를 보았다` : '')
    first ??= card
  }

  await page.goto('/admin/cards')
  const cards = page.getByRole('link', { name: new RegExp(`${thisRun} 카드 \\d+`) })
  const tagFilter = page.getByRole('group', { name: ko.cards.tagFilter })
  const title = (n: number) => new RegExp(`${thisRun} 카드 ${n}(?!\\d)`)

  await tagFilter.getByRole('button', { name: many, exact: true }).click()
  await expect(tagFilter.getByRole('button', { name: many, exact: true })).toHaveAttribute('aria-pressed', 'true')
  await expect(cards).toHaveCount(CARDS_PER_PAGE)
  await expect(cards.first()).toHaveAccessibleName(title(cardCount))

  await page.evaluate(() => window.scrollTo(0, document.documentElement.scrollHeight))
  await expect(cards).toHaveCount(cardCount)
  await expect(cards.last()).toHaveAccessibleName(title(1))

  const search = page.getByRole('searchbox', { name: ko.cards.search.label })
  await search.fill(memoWord)
  await expect(cards).toHaveCount(1)
  await expect(cards.first()).toHaveAccessibleName(title(1))

  await search.fill('')
  await tagFilter.getByRole('button', { name: pair, exact: true }).click()
  await expect(cards).toHaveCount(2)
  await expect(cards.nth(0)).toHaveAccessibleName(title(2))
  await expect(cards.nth(1)).toHaveAccessibleName(title(1))

  const sort = page.getByRole('combobox', { name: ko.cards.sort.label })
  await sort.selectOption({ label: ko.cards.sort.created_asc })
  await expect(cards.nth(0)).toHaveAccessibleName(title(1))
  await expect(cards.nth(1)).toHaveAccessibleName(title(2))

  const firstCardEdited = await page.request.put(`/api/cards/${first!.id}`, {
    headers: { 'X-Ferry': '1' },
    data: { title: first!.title, tags: first!.tags, memo: first!.memo, version: first!.version },
  })
  expect(firstCardEdited.status()).toBe(200)
  await sort.selectOption({ label: ko.cards.sort.updated_desc })
  await expect(cards.nth(0)).toHaveAccessibleName(title(1))
  await expect(cards.nth(1)).toHaveAccessibleName(title(2))
  await sort.selectOption({ label: ko.cards.sort.created_desc })
  await expect(cards.nth(0)).toHaveAccessibleName(title(2))
  await expect(cards.nth(1)).toHaveAccessibleName(title(1))

  await cards.nth(0).click()
  await expect(page).toHaveURL(/\/admin\/cards\/[0-9a-f-]{36}$/)
  await page.goBack()
  await expect(cards).toHaveCount(2)
  await expect(tagFilter.getByRole('button', { name: pair, exact: true })).toHaveAttribute('aria-pressed', 'true')
})

test('태그를 붙일 때 전에 쓴 태그를 고르면 그 태그가 붙고, 치던 글자는 태그가 되지 않는다', async ({ page }) => {
  await logIn(page)
  const used = `전에쓴${thisRun}`
  await createCard(page, `${thisRun} 태그 있는 카드`, [used, `다른${thisRun}`])
  const card = await createCard(page, `${thisRun} 태그 고를 카드`, [])

  await page.goto(`/admin/cards/${card.id}`)
  const input = page.getByRole('textbox', { name: ko.cardEdit.tags.label })
  await input.fill('전에쓴')
  const suggestions = page.getByRole('list', { name: ko.cardEdit.tags.used })
  await expect(suggestions.getByRole('button')).toHaveText([used])
  await suggestions.getByRole('button', { name: used }).click()

  const attached = page.getByRole('list', { name: ko.cardEdit.tags.list, exact: true }).getByRole('listitem')
  await expect(attached).toHaveText([used])
  await expect(input).toHaveValue('')
  await expect(input).toBeFocused()
  await expect(suggestions.getByRole('button', { name: used })).toHaveCount(0)
  await expect(page.getByRole('status')).toHaveText(ko.cardEdit.save.saved)
  expect((await savedCard(page, card.id)).tags).toEqual([used])
})
