import { queryOptions } from '@tanstack/react-query'
import { api } from './client'
import type { Category } from './types/Category'
import type { CategoryTree } from './types/CategoryTree'
import type { CategoryTreeNode } from './types/CategoryTreeNode'

export const MAX_CATEGORY_DEPTH = 2

export const categoriesKey = ['categories'] as const

export const categoriesQuery = queryOptions({
  queryKey: categoriesKey,
  queryFn: () => api<CategoryTree>('GET', '/api/categories'),
})

export function createCategory(name: string, parentId?: string): Promise<Category> {
  return api<Category>('POST', '/api/categories', { name, parent_id: parentId ?? null })
}

export function renameCategory(id: string, name: string): Promise<Category> {
  return api<Category>('PATCH', `/api/categories/${encodeURIComponent(id)}`, { name })
}

export function deleteCategory(id: string): Promise<void> {
  return api<void>('DELETE', `/api/categories/${encodeURIComponent(id)}`)
}

export function flattenCategories(
  nodes: CategoryTreeNode[],
  parents: string[] = [],
): { category: CategoryTreeNode; path: string[] }[] {
  return nodes.flatMap((category) => {
    const path = [...parents, category.name]
    return [{ category, path }, ...flattenCategories(category.children, path)]
  })
}
