import { queryOptions } from '@tanstack/react-query'
import { api } from './client'
import type { Category } from './types/Category'
import type { CategoryTree } from './types/CategoryTree'
import type { CategoryTreeNode } from './types/CategoryTreeNode'

/** 카테고리는 이 단계까지 둔다. 서버(services/categories.rs의 MAX_DEPTH)와 같다. */
export const MAX_CATEGORY_DEPTH = 3

/** 카테고리 트리의 쿼리 키. 카테고리를 만들거나 고치거나 지우면 이것으로 다시 받는다. */
export const categoriesKey = ['categories'] as const

/** 카테고리 트리. 형제 사이는 만든 순이다. */
export const categoriesQuery = queryOptions({
  queryKey: categoriesKey,
  queryFn: () => api<CategoryTree>('GET', '/api/categories'),
})

/** 카테고리를 만든다. parentId가 있으면 그 아래에 만든다. */
export function createCategory(name: string, parentId?: string): Promise<Category> {
  return api<Category>('POST', '/api/categories', { name, parent_id: parentId ?? null })
}

/** 카테고리 이름을 바꾼다. 카테고리 번호(카테고리 주소)는 그대로다. */
export function renameCategory(id: string, name: string): Promise<Category> {
  return api<Category>('PATCH', `/api/categories/${encodeURIComponent(id)}`, { name })
}

/** 카테고리를 지운다. 그 카테고리에 있던 글은 카테고리가 빈다. 되돌릴 수 없다. */
export function deleteCategory(id: string): Promise<void> {
  return api<void>('DELETE', `/api/categories/${encodeURIComponent(id)}`)
}

/** 트리를 위에서부터 차례로 펼친다. path는 맨 위부터 이 카테고리까지의 이름들이다. */
export function flattenCategories(
  nodes: CategoryTreeNode[],
  parents: string[] = [],
): { category: CategoryTreeNode; path: string[] }[] {
  return nodes.flatMap((category) => {
    const path = [...parents, category.name]
    return [{ category, path }, ...flattenCategories(category.children, path)]
  })
}
