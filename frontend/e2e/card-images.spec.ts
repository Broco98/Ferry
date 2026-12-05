import { readFileSync } from 'node:fs'
import { expect, test, type Page } from '@playwright/test'
import type { Card } from '../src/api/types/Card.ts'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'
import { decodedSize, hasExif, photoWithLocation } from './photo.ts'

// 영감 카드에 그림 넣기(휴대폰 화면, Chromium: 브라우저가 WebP로 다시 인코딩하는 경로).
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

/** 메모의 그림 노드들(블록). */
function memoImages(card: Card): MemoNode[] {
  return ((card.memo as unknown as MemoNode).content ?? []).filter((node) => node.type === 'image')
}

const memo = (page: Page) => page.getByRole('textbox', { name: ko.cardEdit.memo })
const memoImagesOnScreen = (page: Page) => memo(page).locator('img[src^="/media/"]')
const uploading = (page: Page) => memo(page).getByText(ko.image.uploading)

/** "사진 넣기"를 눌러 이 파일들을 고른다(휴대폰의 사진 찍기·사진 보관함과 같은 파일 고르기). */
async function choosePhotos(page: Page, files: { name: string; mimeType: string; buffer: Buffer }[]) {
  const chooser = page.waitForEvent('filechooser')
  await page.getByRole('button', { name: ko.cardEdit.image.add }).click()
  await (await chooser).setFiles(files)
}

/** 그림 올리기 요청을 붙잡아 둔다. 돌려준 함수를 부르면 보낸다. */
async function holdUploads(page: Page): Promise<() => void> {
  let release!: () => void
  const released = new Promise<void>((resolve) => (release = resolve))
  await page.route('**/api/images', async (route) => {
    await released
    await route.continue()
  })
  return release
}

test('위치 정보가 든 4000px 사진을 카드에 넣으면, 보관된 그림의 긴 변이 2560px 이하이고 EXIF가 없다', async ({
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

  // 올리는 동안 메모의 그 자리에 자리 표시가 보인다.
  const release = await holdUploads(page)
  await choosePhotos(page, [{ name: 'IMG_0001.jpg', mimeType: 'image/jpeg', buffer: photo }])
  await expect(uploading(page)).toBeVisible()
  release()
  await expect(memoImagesOnScreen(page)).toHaveCount(1)
  await expect(uploading(page)).toHaveCount(0)
  await expect(page.getByRole('status')).toHaveText(ko.cardEdit.save.saved)

  // 카드에 저장된 그림 노드가 보관된 그림을 가리킨다.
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
  // 기기 시각: 한국 시간 2026-12-03 09:05(카드 E2E의 다른 카드 제목과 겹치지 않게)
  await page.clock.setFixedTime(new Date('2026-12-03T00:05:00Z'))
  await logIn(page)
  const gif = readFileSync(new URL('../../server/tests/fixtures/images/photo.gif', import.meta.url))
  const png = readFileSync(new URL('../../server/tests/fixtures/images/ownership.png', import.meta.url))

  await page.goto('/admin/cards/new')
  await choosePhotos(page, [
    { name: 'photo.png', mimeType: 'image/png', buffer: png },
    { name: 'moving.gif', mimeType: 'image/gif', buffer: gif },
  ])

  // 제목도 글자도 없지만 그림이 있으니 카드가 생긴다. 제목은 그 기기의 시각이다.
  await expect(memoImagesOnScreen(page)).toHaveCount(2)
  await expect(page).toHaveURL(/\/admin\/cards\/[0-9a-f-]{36}$/)
  await expect(page.getByRole('textbox', { name: ko.cardEdit.titleLabel })).toHaveValue('2026-12-03 09:05')
  await expect(page.getByRole('status')).toHaveText(ko.cardEdit.save.saved)

  const id = page.url().split('/').pop()!
  const [first, second] = memoImages(await savedCard(page, id)).map((node) => String(node.attrs?.src))
  // 고른 차례대로 들어간다. PNG는 다시 인코딩해 WebP가 되고, GIF는 받은 그대로다.
  expect(first).toMatch(/\.webp$/)
  expect(second).toMatch(/\.gif$/)
  const storedGif = await page.request.get(second)
  expect(Buffer.from(await storedGif.body()).equals(gif)).toBe(true)
})

test('그림으로 읽을 수 없는 파일을 고르면 알리고 메모는 그대로다', async ({ page }) => {
  await logIn(page)
  await page.goto('/admin/cards/new')
  // 메모 에디터가 포커스를 받은 뒤에 친다(그 전에 친 글자는 아무 데도 들어가지 않는다).
  await expect(memo(page)).toBeFocused()
  await page.keyboard.type('그림이 아닌 파일')
  await expect(page).toHaveURL(/\/admin\/cards\/[0-9a-f-]{36}$/)

  await choosePhotos(page, [{ name: 'notes.jpg', mimeType: 'image/jpeg', buffer: Buffer.from('그림이 아니다') }])

  await expect(page.getByRole('alert')).toHaveText(ko.image.unreadable)
  await expect(uploading(page)).toHaveCount(0)
  await expect(memoImagesOnScreen(page)).toHaveCount(0)
  await expect(memo(page)).toHaveText('그림이 아닌 파일')
})
