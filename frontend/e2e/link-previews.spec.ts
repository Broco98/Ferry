import { createServer, type Server } from 'node:http'
import { expect, test, type Page } from '@playwright/test'
import type { Card } from '../src/api/types/Card.ts'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'

const fakePagesPort = Number(process.env.FERRY_E2E_PAGES_PORT)
const fakePages = `http://127.0.0.1:${fakePagesPort}`
const articleUrl = `${fakePages}/article`
const missingUrl = `${fakePages}/missing`
const imageUrl = `${fakePages}/og.png`

const requestedPaths: string[] = []
let fakePagesServer: Server

const onePixelPng = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==',
  'base64',
)

test.beforeAll(async () => {
  fakePagesServer = createServer((req, res) => {
    requestedPaths.push(req.url ?? '')
    if (req.url === '/article') {
      res.writeHead(200, { 'content-type': 'text/html; charset=utf-8' })
      res.end(
        '<!doctype html><html><head><title>문서 제목</title>' +
          '<meta property="og:title" content="E2E 글 제목">' +
          '<meta property="og:image" content="/og.png">' +
          '<meta property="og:site_name" content="E2E 사이트">' +
          '</head><body></body></html>',
      )
    } else if (req.url === '/og.png') {
      res.writeHead(200, { 'content-type': 'image/png' })
      res.end(onePixelPng)
    } else {
      res.writeHead(404, { 'content-type': 'text/html; charset=utf-8' })
      res.end('<title>페이지 없음</title>')
    }
  })
  await new Promise<void>((resolve) => fakePagesServer.listen(fakePagesPort, '127.0.0.1', resolve))
})

test.afterAll(async () => {
  await new Promise((resolve) => fakePagesServer.close(resolve))
})

async function logIn(page: Page) {
  await page.goto('/admin/login')
  await page.getByLabel(ko.login.password).fill(E2E.password)
  await page.getByRole('button', { name: ko.login.submit }).click()
  await expect(page).toHaveURL(/\/admin\/$/)
}

const memo = (page: Page) => page.getByRole('textbox', { name: ko.cardEdit.memo })
const linkInParagraph = (page: Page, url: string) =>
  memo(page).getByRole('paragraph').getByRole('link', { name: url, exact: true })
const previews = (page: Page) => memo(page).getByRole('group', { name: ko.cardEdit.linkPreview.label })

async function pasteText(page: Page, text: string) {
  await memo(page).evaluate((el, value) => {
    const data = new DataTransfer()
    data.setData('text/plain', value)
    el.dispatchEvent(new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true }))
  }, text)
}

async function savedCard(page: Page, id: string): Promise<Card> {
  const reply = await page.request.get(`/api/cards/${id}`)
  expect(reply.status()).toBe(200)
  return (await reply.json()) as Card
}

async function expectFetchedThenBarePreview(page: Page) {
  await expect(previews(page)).toHaveCount(2)
  const fetched = previews(page).nth(0)
  await expect(fetched.getByRole('link', { name: 'E2E 글 제목' })).toHaveAttribute('href', articleUrl)
  await expect(fetched).toContainText('E2E 사이트')
  await expect(fetched.locator('img')).toHaveAttribute('src', imageUrl)
  const bare = previews(page).nth(1)
  await expect(bare.getByRole('link', { name: missingUrl })).toHaveAttribute('href', missingUrl)
  await expect(bare.locator('img')).toHaveCount(0)
}

test('메모에 주소를 붙여 넣으면 링크와 링크 미리보기가 생기고, 다시 열면 페이지를 다시 가져오지 않고 남겨 둔 미리보기를 보여 주며, 미리보기만 지울 수 있다', async ({
  page,
}) => {
  await logIn(page)
  await page.goto('/admin/cards/new')
  await expect(memo(page)).toBeFocused()

  await page.keyboard.type('읽을 글 ')
  await pasteText(page, articleUrl)
  await expect(linkInParagraph(page, articleUrl)).toHaveAttribute('href', articleUrl)
  await expect(previews(page).getByRole('link', { name: 'E2E 글 제목' })).toBeVisible()

  await page.keyboard.type(' 그리고 ')
  await pasteText(page, missingUrl)
  await expect(linkInParagraph(page, articleUrl)).toHaveText(articleUrl)
  await expect(linkInParagraph(page, missingUrl)).toHaveAttribute('href', missingUrl)
  await expectFetchedThenBarePreview(page)
  await expect(page.getByRole('status')).toHaveText(ko.cardEdit.save.saved)
  await expect(page).toHaveURL(/\/admin\/cards\/[0-9a-f-]{36}$/)

  const id = page.url().split('/').pop()!
  await expect
    .poll(async () => (await savedCard(page, id)).memo)
    .toEqual({
      type: 'doc',
      content: [
        {
          type: 'paragraph',
          content: [
            { type: 'text', text: '읽을 글 ' },
            {
              type: 'text',
              text: articleUrl,
              marks: [
                {
                  type: 'link',
                  attrs: { href: articleUrl, target: '_blank', rel: 'noopener noreferrer nofollow', class: null, title: null },
                },
              ],
            },
            { type: 'text', text: ' 그리고 ' },
            {
              type: 'text',
              text: missingUrl,
              marks: [
                {
                  type: 'link',
                  attrs: { href: missingUrl, target: '_blank', rel: 'noopener noreferrer nofollow', class: null, title: null },
                },
              ],
            },
          ],
        },
        {
          type: 'linkPreview',
          attrs: { url: articleUrl, title: 'E2E 글 제목', image_url: imageUrl, site_name: 'E2E 사이트' },
        },
        { type: 'linkPreview', attrs: { url: missingUrl, title: null, image_url: null, site_name: null } },
        { type: 'paragraph' },
      ],
    })

  await page.reload()
  await expectFetchedThenBarePreview(page)
  expect(requestedPaths.filter((path) => path === '/article')).toHaveLength(1)
  expect(requestedPaths.filter((path) => path === '/missing')).toHaveLength(1)

  await previews(page).nth(1).getByRole('button', { name: ko.cardEdit.linkPreview.remove }).click()
  await expect(previews(page)).toHaveCount(1)
  await expect(linkInParagraph(page, missingUrl)).toBeVisible()
  await expect(page.getByRole('status')).toHaveText(ko.cardEdit.save.saved)
  await expect
    .poll(async () => (await savedCard(page, id)).memo.content as unknown[])
    .toHaveLength(3)
})
