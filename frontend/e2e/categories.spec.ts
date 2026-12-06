import { expect, test, type Page } from '@playwright/test'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'

async function logIn(page: Page) {
  await page.goto('/admin/login')
  await page.getByLabel(ko.login.password).fill(E2E.password)
  await page.getByRole('button', { name: ko.login.submit }).click()
  await expect(page).toHaveURL(/\/admin\/$/)
}

function named(template: string, name: string) {
  return template.replace('{{name}}', name)
}

async function createTopLevel(page: Page, name: string) {
  await page.getByLabel(ko.categories.newLabel).fill(name)
  await page.getByRole('button', { name: ko.categories.create, exact: true }).click()
  await expect(page.getByRole('button', { name: named(ko.categories.rename, name) })).toBeVisible()
}

async function createChild(page: Page, parent: string, name: string) {
  await page.getByRole('button', { name: named(ko.categories.addChild, parent) }).click()
  await page.getByLabel(named(ko.categories.childLabel, parent)).fill(name)
  await page.keyboard.press('Enter')
  await expect(page.getByRole('button', { name: named(ko.categories.rename, name) })).toBeVisible()
}

test('주인은 카테고리를 2단계까지 나누고, 이름을 바꾸고, 확인을 거쳐 지운다', async ({ page }) => {
  await logIn(page)
  await page.getByRole('link', { name: ko.admin.categories }).click()
  await expect(page).toHaveURL(/\/admin\/categories$/)
  await expect(page.getByRole('heading', { name: ko.categories.title })).toBeVisible()

  await createTopLevel(page, '개발')
  await createChild(page, '개발', 'Rust')
  await createChild(page, '개발', 'TypeScript')
  await expect(page.getByRole('button', { name: named(ko.categories.addChild, '개발') })).toBeVisible()
  await expect(page.getByRole('button', { name: named(ko.categories.addChild, 'Rust') })).toHaveCount(0)
  await expect(page.getByRole('button', { name: named(ko.categories.addChild, 'TypeScript') })).toHaveCount(0)

  await page.getByLabel(ko.categories.newLabel).fill('개발')
  await page.getByRole('button', { name: ko.categories.create, exact: true }).click()
  await expect(page.getByRole('alert')).toHaveText(ko.categories.nameTaken)
  await page.getByLabel(ko.categories.newLabel).fill('')
  await expect(page.getByRole('alert')).toHaveCount(0)

  await page.getByRole('button', { name: named(ko.categories.rename, 'Rust') }).click()
  const renameInput = page.getByLabel(named(ko.categories.renameLabel, 'Rust'))
  await expect(renameInput).toHaveValue('Rust')
  await renameInput.fill('러스트')
  await page.keyboard.press('Enter')
  await expect(page.getByRole('button', { name: named(ko.categories.rename, '러스트') })).toBeVisible()
  await expect(page.getByRole('button', { name: named(ko.categories.rename, 'Rust') })).toHaveCount(0)

  await page.getByRole('button', { name: named(ko.categories.delete.button, '개발') }).click()
  let dialog = page.getByRole('alertdialog')
  await expect(dialog).toContainText(named(ko.categories.delete.title, '개발'))
  await dialog.getByRole('button', { name: ko.categories.delete.confirm }).click()
  await expect(page.getByRole('alert')).toHaveText(ko.error.category_in_use)
  await expect(page.getByRole('button', { name: named(ko.categories.rename, '개발') })).toBeVisible()

  await page.getByRole('button', { name: named(ko.categories.delete.button, 'TypeScript') }).click()
  dialog = page.getByRole('alertdialog')
  await dialog.getByRole('button', { name: ko.categories.delete.cancel }).click()
  await expect(dialog).toBeHidden()
  await expect(page.getByRole('button', { name: named(ko.categories.rename, 'TypeScript') })).toBeVisible()
  await page.getByRole('button', { name: named(ko.categories.delete.button, 'TypeScript') }).click()
  await page.getByRole('alertdialog').getByRole('button', { name: ko.categories.delete.confirm }).click()
  await expect(page.getByRole('alertdialog')).toBeHidden()
  await expect(page.getByRole('button', { name: named(ko.categories.rename, 'TypeScript') })).toHaveCount(0)

  await page.reload()
  await expect(page.getByRole('button', { name: named(ko.categories.rename, '개발') })).toBeVisible()
  await expect(page.getByRole('button', { name: named(ko.categories.rename, '러스트') })).toBeVisible()
  await expect(page.getByRole('button', { name: named(ko.categories.rename, 'TypeScript') })).toHaveCount(0)
})

test('주인은 글쓰기 화면에서 글의 카테고리를 고르거나 비운다', async ({ page }) => {
  await logIn(page)
  await page.goto('/admin/categories')
  await createTopLevel(page, '일상')
  await createChild(page, '일상', '여행')

  await page.goto('/admin/posts')
  await page.getByRole('button', { name: ko.posts.new }).click()
  await expect(page).toHaveURL(/\/admin\/posts\/[0-9a-f-]{36}$/)
  const category = page.getByRole('combobox', { name: ko.postEdit.category.label })
  await expect(category).toHaveValue('')

  await category.selectOption({ label: '일상 / 여행' })
  await expect(page.getByRole('status')).toHaveText(ko.postEdit.save.saved)
  await page.reload()
  await expect(
    page.getByRole('combobox', { name: ko.postEdit.category.label }).locator('option:checked'),
  ).toHaveText('일상 / 여행')

  await page.getByRole('combobox', { name: ko.postEdit.category.label }).selectOption({ label: ko.postEdit.category.none })
  await expect(page.getByRole('status')).toHaveText(ko.postEdit.save.saved)
  await page.reload()
  await expect(page.getByRole('combobox', { name: ko.postEdit.category.label })).toHaveValue('')
})
