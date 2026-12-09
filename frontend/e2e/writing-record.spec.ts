import { devices, expect, test, type Locator, type Page } from '@playwright/test'

const DARK_ACCENT = 'rgb(52, 211, 153)'
const LIGHT_ACCENT = 'rgb(15, 159, 110)'
const DARK_DOT = 'rgb(11, 11, 12)'
const LIGHT_DOT = 'rgb(255, 255, 255)'

async function pageOverflow(page: Page): Promise<number> {
  return page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth)
}

async function scrollState(scroller: Locator) {
  return scroller.evaluate((element) => ({
    left: element.scrollLeft,
    hidden: element.scrollWidth - element.clientWidth,
  }))
}

async function legendColors(page: Page) {
  const legend = page.locator('.record-legend')
  return {
    cell: await legend.locator('.level-4').evaluate((cell) => getComputedStyle(cell).backgroundColor),
    dot: await legend.locator('.published').evaluate((cell) => getComputedStyle(cell, '::after').backgroundColor),
  }
}

test('휴대폰에서는 글쓰기 기록만 옆으로 밀리고 페이지는 넘치지 않으며 처음에는 오늘 쪽이 보인다', async ({ page }) => {
  await page.goto('/')
  const scroller = page.locator('[data-record-scroll]')
  await expect(page.locator('main .blog-info dd')).toHaveCount(6)

  const state = await scrollState(scroller)
  expect(state.hidden).toBeGreaterThan(0)
  expect(state.left).toBeGreaterThanOrEqual(state.hidden - 1)
  expect(await pageOverflow(page)).toBe(0)
  await expect(page.locator('.record-cells i').last()).toBeInViewport()
  await expect(page.locator('.record-cells i').first()).not.toBeInViewport()
})

test('자바스크립트를 끈 브라우저에서도 숫자와 칸이 다 있고 기록은 왼쪽부터 보인다', async ({ browser, baseURL }) => {
  const noScript = await browser.newContext({ ...devices['Pixel 7'], baseURL, javaScriptEnabled: false })
  const reader = await noScript.newPage()

  await reader.goto('/')

  await expect(reader.locator('main .blog-info dd')).toHaveCount(6)
  expect(await reader.locator('.record-cells i').count()).toBeGreaterThanOrEqual(365)
  expect((await scrollState(reader.locator('[data-record-scroll]'))).left).toBe(0)
  expect(await pageOverflow(reader)).toBe(0)
  await noScript.close()
})

test('어두운 테마에서는 칸과 발행한 날의 점이 어두운 바탕에 맞는 색이 된다', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'light' })
  await page.goto('/')
  const light = await legendColors(page)
  expect(light).toEqual({ cell: LIGHT_ACCENT, dot: LIGHT_DOT })

  await page.emulateMedia({ colorScheme: 'dark' })
  await page.goto('/')
  expect(await legendColors(page)).toEqual({ cell: DARK_ACCENT, dot: DARK_DOT })
})
