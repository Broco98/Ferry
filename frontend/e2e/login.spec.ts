import { expect, test } from '@playwright/test'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'

test('주인은 휴대폰에서 로그인했다가 로그아웃한다', async ({ page }) => {
  await page.goto('/admin/')
  await expect(page).toHaveURL(/\/admin\/login$/)

  const password = page.getByLabel(ko.login.password)
  await password.fill('틀린 비밀번호')
  await page.getByRole('button', { name: ko.login.submit }).click()
  await expect(page.getByRole('alert')).toHaveText(ko.login.wrongPassword)

  await password.fill(E2E.password)
  await page.getByRole('button', { name: ko.login.submit }).click()

  await expect(page).toHaveURL(/\/admin\/$/)
  await expect(page.getByRole('heading', { name: E2E.blogName })).toBeVisible()

  await page.getByRole('button', { name: ko.admin.logout }).click()
  await expect(page).toHaveURL(/\/admin\/login$/)

  await page.goto('/admin/')
  await expect(page).toHaveURL(/\/admin\/login$/)
})
