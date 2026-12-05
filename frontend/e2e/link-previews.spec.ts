import { createServer, type Server } from 'node:http'
import { expect, test, type Page } from '@playwright/test'
import type { Card } from '../src/api/types/Card.ts'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'

// 영감 카드 메모의 링크와 링크 미리보기(휴대폰 화면).
// 바깥 페이지는 이 파일이 띄우는 로컬 가짜 페이지다. 서버는 이 주소만 허락한다(start-server.sh).

const pagesPort = Number(process.env.FERRY_E2E_PAGES_PORT)
const pages = `http://127.0.0.1:${pagesPort}`
const articleUrl = `${pages}/article`
const missingUrl = `${pages}/missing`
const imageUrl = `${pages}/og.png`

/** 가짜 페이지 서버가 받은 요청의 경로들 */
const requested: string[] = []
let server: Server

// 1×1 PNG
const png = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==',
  'base64',
)

test.beforeAll(async () => {
  server = createServer((req, res) => {
    requested.push(req.url ?? '')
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
      res.end(png)
    } else {
      res.writeHead(404, { 'content-type': 'text/html; charset=utf-8' })
      res.end('<title>페이지 없음</title>')
    }
  })
  await new Promise<void>((resolve) => server.listen(pagesPort, '127.0.0.1', resolve))
})

test.afterAll(async () => {
  await new Promise((resolve) => server.close(resolve))
})

async function logIn(page: Page) {
  await page.goto('/admin/login')
  await page.getByLabel(ko.login.password).fill(E2E.password)
  await page.getByRole('button', { name: ko.login.submit }).click()
  await expect(page).toHaveURL(/\/admin\/$/)
}

const memo = (page: Page) => page.getByRole('textbox', { name: ko.cardEdit.memo })
/** 메모 문단 안의 링크(링크 미리보기 밖) */
const linkInText = (page: Page, url: string) =>
  memo(page).getByRole('paragraph').getByRole('link', { name: url, exact: true })
const previews = (page: Page) => memo(page).getByRole('group', { name: ko.cardEdit.linkPreview.label })

/** 메모에 글자를 붙여 넣는다(클립보드의 text/plain). */
async function paste(page: Page, text: string) {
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

/** 가져온 미리보기와 가져오지 못해 주소만 남은 미리보기를 차례로 본다. */
async function expectTwoPreviews(page: Page) {
  await expect(previews(page)).toHaveCount(2)
  const fetched = previews(page).nth(0)
  await expect(fetched.getByRole('link', { name: 'E2E 글 제목' })).toHaveAttribute('href', articleUrl)
  await expect(fetched).toContainText('E2E 사이트')
  await expect(fetched.locator('img')).toHaveAttribute('src', imageUrl)
  const bare = previews(page).nth(1)
  await expect(bare.getByRole('link', { name: missingUrl })).toHaveAttribute('href', missingUrl)
  await expect(bare.locator('img')).toHaveCount(0)
}

test('메모에 주소를 붙여 넣으면 링크와 링크 미리보기가 생기고, 다시 열어도 가져온 그대로다', async ({ page }) => {
  await logIn(page)
  await page.goto('/admin/cards/new')
  await expect(memo(page)).toBeFocused()

  // 첫째 주소: 그 자리에 링크가 들어가고, 아래에 제목·대표 그림·사이트 이름이 든 링크 미리보기가 생긴다.
  await page.keyboard.type('읽을 글 ')
  await paste(page, articleUrl)
  await expect(linkInText(page, articleUrl)).toHaveAttribute('href', articleUrl)
  await expect(previews(page).getByRole('link', { name: 'E2E 글 제목' })).toBeVisible()

  // 링크 뒤에 이어 친 글자는 링크가 아니다. 둘째 주소는 없는 페이지라 주소만 남는다.
  await page.keyboard.type(' 그리고 ')
  await paste(page, missingUrl)
  await expect(linkInText(page, articleUrl)).toHaveText(articleUrl)
  await expect(linkInText(page, missingUrl)).toHaveAttribute('href', missingUrl)
  await expectTwoPreviews(page)
  await expect(page.getByRole('status')).toHaveText(ko.cardEdit.save.saved)
  await expect(page).toHaveURL(/\/admin\/cards\/[0-9a-f-]{36}$/)

  // 서버에 메모의 노드 속성으로 남았다.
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

  // 다시 열면 카드에 남은 미리보기를 그대로 보여 준다. 페이지를 다시 가져오지 않는다.
  await page.reload()
  await expectTwoPreviews(page)
  expect(requested.filter((path) => path === '/article')).toHaveLength(1)
  expect(requested.filter((path) => path === '/missing')).toHaveLength(1)

  // 미리보기의 지우기 단추로 그 미리보기만 지운다. 문단의 링크는 남는다.
  await previews(page).nth(1).getByRole('button', { name: ko.cardEdit.linkPreview.remove }).click()
  await expect(previews(page)).toHaveCount(1)
  await expect(linkInText(page, missingUrl)).toBeVisible()
  await expect(page.getByRole('status')).toHaveText(ko.cardEdit.save.saved)
  await expect
    .poll(async () => (await savedCard(page, id)).memo.content as unknown[])
    .toHaveLength(3)
})
