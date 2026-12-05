import { expect, test, type Page } from '@playwright/test'
import { ko } from '../src/i18n/ko.ts'
import { E2E } from './env.ts'

async function logIn(page: Page) {
  await page.goto('/admin/login')
  await page.getByLabel(ko.login.password).fill(E2E.password)
  await page.getByRole('button', { name: ko.login.submit }).click()
  await expect(page).toHaveURL(/\/admin\/$/)
}

async function publishedPost(page: Page, title: string): Promise<{ id: string; number: number }> {
  const headers = { 'X-Ferry': '1' }
  const category = await page.request.post('/api/categories', { headers, data: { name: `${title} 카테고리` } })
  expect(category.status(), await category.text()).toBe(201)
  const created = await page.request.post('/api/posts', { headers })
  expect(created.status()).toBe(201)
  const post = (await created.json()) as { id: string; version: number }
  const body = { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: `${title}의 본문` }] }] }
  const saved = await page.request.put(`/api/posts/${post.id}`, {
    headers,
    data: { title, body, category_id: ((await category.json()) as { id: string }).id, version: post.version },
  })
  expect(saved.status(), await saved.text()).toBe(200)
  const published = await page.request.post(`/api/posts/${post.id}/publish`, {
    headers,
    data: { version: ((await saved.json()) as { version: number }).version },
  })
  expect(published.status(), await published.text()).toBe(200)
  return (await published.json()) as { id: string; number: number }
}

async function readerStatus(page: Page, number: number): Promise<number> {
  return (await page.request.get(`/posts/${number}`)).status()
}

test('주인은 공개 글을 비공개로 바꿨다가 같은 글 주소로 다시 발행하고, 비공개 글은 확인을 거쳐 지운다', async ({
  page,
}) => {
  await logIn(page)
  const post = await publishedPost(page, '숨겼다 지울 글')
  await page.goto(`/admin/posts/${post.id}`)
  const stateBadge = (name: string) => page.getByText(name, { exact: true })
  const address = page.getByRole('link', { name: `/posts/${post.number}` })
  await expect(stateBadge(ko.posts.state.public)).toBeVisible()
  await expect(address).toBeVisible()

  await page.getByRole('button', { name: ko.postEdit.delete.button }).click()
  const refusal = page.getByRole('alertdialog')
  await expect(refusal).toContainText(ko.postEdit.delete.publicDescription)
  await expect(refusal.getByRole('button', { name: ko.postEdit.delete.confirm })).toHaveCount(0)
  await refusal.getByRole('button', { name: ko.postEdit.delete.close }).click()
  await expect(refusal).toBeHidden()
  expect(await readerStatus(page, post.number)).toBe(200)

  await page.getByRole('button', { name: ko.postEdit.publish.unpublish }).click()
  await expect(stateBadge(ko.posts.state.private)).toBeVisible()
  await expect(page.getByText(ko.postEdit.publish.privateHelp)).toBeVisible()
  await expect(address).toHaveCount(0)
  expect(await readerStatus(page, post.number)).toBe(404)

  await page.getByRole('button', { name: ko.postEdit.publish.republish }).click()
  await expect(stateBadge(ko.posts.state.public)).toBeVisible()
  await expect(address).toBeVisible()
  expect(await readerStatus(page, post.number)).toBe(200)

  await page.getByRole('button', { name: ko.postEdit.publish.unpublish }).click()
  await expect(stateBadge(ko.posts.state.private)).toBeVisible()
  await page.getByRole('button', { name: ko.postEdit.delete.button }).click()
  const confirm = page.getByRole('alertdialog')
  await expect(confirm).toContainText(ko.postEdit.delete.privateTitle)
  await expect(confirm).toContainText(ko.postEdit.delete.description)
  await confirm.getByRole('button', { name: ko.postEdit.delete.confirm }).click()
  await expect(page).toHaveURL(/\/admin\/posts$/)
  await expect(page.getByRole('heading', { name: ko.posts.title })).toBeVisible()
  await expect(page.getByRole('link', { name: /숨겼다 지울 글/ })).toHaveCount(0)
  expect(await readerStatus(page, post.number)).toBe(404)
})
