import { expect, test, type Page } from '@playwright/test'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'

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

test('주인은 새 글을 쓰고, 탭을 닫았다 열어도 쓰던 글이 남아 있다', async ({ page, context }) => {
  await logIn(page)
  await page.getByRole('link', { name: ko.admin.posts }).click()
  await page.getByRole('button', { name: ko.posts.new }).click()
  await expect(page).toHaveURL(/\/admin\/posts\/[0-9a-f-]{36}$/)
  const address = page.url()

  // 제목, 제목 2단계 블록, 굵은 글자를 쓰고 입력을 멈추면 저절로 저장된다.
  await page.getByRole('textbox', { name: ko.postEdit.titleLabel, exact: true }).fill('E2E 첫 글')
  const body = page.getByRole('textbox', { name: ko.postEdit.body })
  await body.click()
  await page.keyboard.type('소제목')
  await page.getByRole('button', { name: ko.postEdit.toolbar.heading2 }).click()
  await page.keyboard.press('End')
  await page.keyboard.press('Enter')
  await page.keyboard.type('보통 글 ')
  await page.getByRole('button', { name: ko.postEdit.toolbar.bold }).click()
  await page.keyboard.type('굵은 글')
  await expect(page.getByRole('status')).toHaveText(ko.postEdit.save.saved)

  // 1초를 기다리지 않고 탭을 숨기고 닫아도 마지막 글자까지 저장된다.
  await page.getByRole('button', { name: ko.postEdit.toolbar.bold }).click()
  await page.keyboard.type(' 끝')
  await hideTab(page)
  await page.close()

  const reopened = await context.newPage()
  await expect(async () => {
    await reopened.goto(address)
    const body = reopened.getByRole('textbox', { name: ko.postEdit.body })
    await expect(body).toContainText('끝', { timeout: 1000 })
  }).toPass()
  await expect(reopened.getByRole('textbox', { name: ko.postEdit.titleLabel, exact: true })).toHaveValue('E2E 첫 글')
  const reopenedBody = reopened.getByRole('textbox', { name: ko.postEdit.body })
  await expect(reopenedBody.locator('h2')).toHaveText('소제목')
  await expect(reopenedBody.locator('p strong')).toHaveText('굵은 글')
  await expect(reopenedBody.locator('p').first()).toHaveText('보통 글 굵은 글 끝')

  // 글 목록에서 상태와 함께 보인다.
  await reopened.getByRole('link', { name: ko.postEdit.back }).click()
  const item = reopened.getByRole('link', { name: /E2E 첫 글/ })
  await expect(item).toContainText(ko.posts.state.draft)
})

test('주인은 초안을 확인을 거쳐 지운다', async ({ page }) => {
  await logIn(page)
  await page.goto('/admin/posts')
  await page.getByRole('button', { name: ko.posts.new }).click()
  await page.getByRole('textbox', { name: ko.postEdit.titleLabel, exact: true }).fill('지울 초안')
  await expect(page.getByRole('status')).toHaveText(ko.postEdit.save.saved)

  // 확인 창에서 취소하면 그대로다.
  await page.getByRole('button', { name: ko.postEdit.delete.button }).click()
  const dialog = page.getByRole('alertdialog')
  await expect(dialog).toContainText(ko.postEdit.delete.description)
  await dialog.getByRole('button', { name: ko.postEdit.delete.cancel }).click()
  await expect(dialog).toBeHidden()
  await expect(page.getByRole('textbox', { name: ko.postEdit.titleLabel, exact: true })).toHaveValue('지울 초안')

  // 확인하면 지우고 글 목록으로 간다.
  await page.getByRole('button', { name: ko.postEdit.delete.button }).click()
  await page.getByRole('alertdialog').getByRole('button', { name: ko.postEdit.delete.confirm }).click()
  await expect(page).toHaveURL(/\/admin\/posts$/)
  await expect(page.getByRole('heading', { name: ko.posts.title })).toBeVisible()
  await expect(page.getByRole('link', { name: /지울 초안/ })).toHaveCount(0)
})
