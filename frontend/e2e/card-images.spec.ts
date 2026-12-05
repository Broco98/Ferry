import { readFileSync } from 'node:fs'
import { expect, test, type Page } from '@playwright/test'
import type { Card } from '../src/api/types/Card.ts'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'
import { decodedSize, hasExif, photoWithLocation } from './photo.ts'

test.use({ timezoneId: 'Asia/Seoul' })

async function logIn(page: Page) {
  await page.goto('/admin/login')
  await page.getByLabel(ko.login.password).fill(E2E.password)
  await page.getByRole('button', { name: ko.login.submit }).click()
  await expect(page).toHaveURL(/\/admin\/$/)
}

async function savedCard(page: Page, id: string): Promise<Card> {
  const reply = await page.request.get(`/api/cards/${id}`)
  expect(reply.status()).toBe(200)
  return (await reply.json()) as Card
}

interface MemoNode {
  type: string
  attrs?: Record<string, unknown>
  content?: MemoNode[]
}

function memoImages(card: Card): MemoNode[] {
  return ((card.memo as unknown as MemoNode).content ?? []).filter((node) => node.type === 'image')
}

const memo = (page: Page) => page.getByRole('textbox', { name: ko.cardEdit.memo })
const memoImagesOnScreen = (page: Page) => memo(page).locator('img[src^="/media/"]')
const uploadPlaceholder = (page: Page) => memo(page).getByText(ko.image.uploading)

async function choosePhotos(page: Page, files: { name: string; mimeType: string; buffer: Buffer }[]) {
  const chooser = page.waitForEvent('filechooser')
  await page.getByRole('button', { name: ko.cardEdit.image.add }).click()
  await (await chooser).setFiles(files)
}

async function holdUploads(page: Page): Promise<() => void> {
  let release!: () => void
  const released = new Promise<void>((resolve) => (release = resolve))
  await page.route('**/api/images', async (route) => {
    await released
    await route.continue()
  })
  return release
}

test('위치 정보가 든 4000px 사진을 카드에 넣으면 올리는 동안 자리 표시가 보이고, 보관된 그림의 긴 변이 2560px 이하이고 EXIF가 없다', async ({
  page,
}) => {
  await logIn(page)
  const photo = await photoWithLocation(page, 4000, 3000)
  expect(hasExif(photo)).toBe(true)

  await page.goto('/admin/cards/new')
  await expect(memo(page)).toBeFocused()
  await page.keyboard.type('바다 사진')
  await expect(page).toHaveURL(/\/admin\/cards\/[0-9a-f-]{36}$/)
  const id = page.url().split('/').pop()!

  const release = await holdUploads(page)
  await choosePhotos(page, [{ name: 'IMG_0001.jpg', mimeType: 'image/jpeg', buffer: photo }])
  await expect(uploadPlaceholder(page)).toBeVisible()
  release()
  await expect(memoImagesOnScreen(page)).toHaveCount(1)
  await expect(uploadPlaceholder(page)).toHaveCount(0)
  await expect(page.getByRole('status')).toHaveText(ko.cardEdit.save.saved)

  const [image] = memoImages(await savedCard(page, id))
  const src = String(image.attrs?.src)
  expect(src).toMatch(/^\/media\/[0-9a-f]{64}\.(webp|jpg)$/)
  expect(image.attrs).toMatchObject({ width: 2560, height: 1920 })

  const stored = await page.request.get(src)
  expect(stored.status()).toBe(200)
  expect(hasExif(await stored.body())).toBe(false)
  const [width, height] = await decodedSize(page, src)
  expect(Math.max(width, height)).toBeLessThanOrEqual(2560)
  expect([width, height]).toEqual([2560, 1920])
})

test('메모만 비어 있어도 사진을 여러 장 넣으면 카드가 생기고, GIF는 줄이지 않고 그대로 올린다', async ({ page }) => {
  await page.clock.setFixedTime(new Date('2026-12-03T00:05:00Z'))
  await logIn(page)
  const gif = readFileSync(new URL('../../server/tests/fixtures/images/photo.gif', import.meta.url))
  const png = readFileSync(new URL('../../server/tests/fixtures/images/ownership.png', import.meta.url))

  await page.goto('/admin/cards/new')
  await choosePhotos(page, [
    { name: 'photo.png', mimeType: 'image/png', buffer: png },
    { name: 'moving.gif', mimeType: 'image/gif', buffer: gif },
  ])

  await expect(memoImagesOnScreen(page)).toHaveCount(2)
  await expect(page).toHaveURL(/\/admin\/cards\/[0-9a-f-]{36}$/)
  await expect(page.getByRole('textbox', { name: ko.cardEdit.titleLabel })).toHaveValue('2026-12-03 09:05')
  await expect(page.getByRole('status')).toHaveText(ko.cardEdit.save.saved)

  const id = page.url().split('/').pop()!
  const [pngSrc, gifSrc] = memoImages(await savedCard(page, id)).map((node) => String(node.attrs?.src))
  expect(pngSrc).toMatch(/\.webp$/)
  expect(gifSrc).toMatch(/\.gif$/)
  const storedGif = await page.request.get(gifSrc)
  expect(Buffer.from(await storedGif.body()).equals(gif)).toBe(true)
})

test('그림으로 읽을 수 없는 파일을 고르면 알리고 메모는 그대로다', async ({ page }) => {
  await logIn(page)
  await page.goto('/admin/cards/new')
  await expect(memo(page)).toBeFocused()
  await page.keyboard.type('그림이 아닌 파일')
  await expect(page).toHaveURL(/\/admin\/cards\/[0-9a-f-]{36}$/)

  await choosePhotos(page, [{ name: 'notes.jpg', mimeType: 'image/jpeg', buffer: Buffer.from('그림이 아니다') }])

  await expect(page.getByRole('alert')).toHaveText(ko.image.unreadable)
  await expect(uploadPlaceholder(page)).toHaveCount(0)
  await expect(memoImagesOnScreen(page)).toHaveCount(0)
  await expect(memo(page)).toHaveText('그림이 아닌 파일')
})
