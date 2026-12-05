import { expect, test, type Page } from '@playwright/test'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'

async function logIn(page: Page) {
  await page.goto('/admin/login')
  await page.getByLabel(ko.login.password).fill(E2E.password)
  await page.getByRole('button', { name: ko.login.submit }).click()
  await expect(page.getByRole('heading', { name: E2E.blogName })).toBeVisible()
}

test('주인은 휴대폰을 잃어버리면 설정에서 모든 기기를 로그아웃한다', async ({
  page: phone,
  browser,
  baseURL,
}) => {
  const laptopContext = await browser.newContext({ baseURL })
  const laptop = await laptopContext.newPage()
  await logIn(phone)
  await logIn(laptop)

  await phone.getByRole('link', { name: ko.admin.settings }).click()
  await expect(phone).toHaveURL(/\/admin\/settings$/)

  // 확인 창에서 취소하면 아무 일도 없다.
  await phone.getByRole('button', { name: ko.settings.logOutEverywhere }).click()
  const confirm = phone.getByRole('alertdialog', { name: ko.settings.confirmTitle })
  await expect(confirm).toBeVisible()
  await confirm.getByRole('button', { name: ko.settings.cancel }).click()
  await expect(confirm).toBeHidden()
  await expect(phone).toHaveURL(/\/admin\/settings$/)

  // 확인하면 이 기기는 로그인 화면으로 간다.
  await phone.getByRole('button', { name: ko.settings.logOutEverywhere }).click()
  await confirm.getByRole('button', { name: ko.settings.confirm }).click()
  await expect(phone).toHaveURL(/\/admin\/login$/)

  // 다른 기기도 로그아웃되었다.
  await laptop.goto('/admin/')
  await expect(laptop).toHaveURL(/\/admin\/login$/)
  await laptopContext.close()
})
