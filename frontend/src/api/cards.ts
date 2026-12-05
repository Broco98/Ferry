import { infiniteQueryOptions, queryOptions } from '@tanstack/react-query'
import { api, type ApiOptions } from './client'
import type { Card } from './types/Card'
import type { CardList } from './types/CardList'
import type { CardSort } from './types/CardSort'
import type { CreateCardRequest } from './types/CreateCardRequest'
import type { TagList } from './types/TagList'
import type { UpdateCardRequest } from './types/UpdateCardRequest'

export const cardsKey = ['cards'] as const

export interface CardFilter {
  q?: string
  tags?: string[]
  sort?: CardSort
}

function cardsPath(filter: CardFilter, cursor: string | null): string {
  const params = new URLSearchParams()
  if (filter.q) params.set('q', filter.q)
  for (const tag of filter.tags ?? []) params.append('tags', tag)
  if (filter.sort) params.set('sort', filter.sort)
  if (cursor !== null) params.set('cursor', cursor)
  const query = params.toString()
  return query ? `/api/cards?${query}` : '/api/cards'
}

export function cardsQuery(filter: CardFilter = {}) {
  return infiniteQueryOptions({
    queryKey: [...cardsKey, 'list', filter],
    queryFn: ({ pageParam }) => api<CardList>('GET', cardsPath(filter, pageParam)),
    initialPageParam: null as string | null,
    getNextPageParam: (page) => page.next_cursor,
  })
}

export function tagsQuery() {
  return queryOptions({
    queryKey: [...cardsKey, 'tags'],
    queryFn: async () => (await api<TagList>('GET', '/api/tags')).tags,
    staleTime: 0,
  })
}

export function cardQuery(id: string) {
  return queryOptions({
    queryKey: [...cardsKey, 'one', id],
    queryFn: () => api<Card>('GET', `/api/cards/${encodeURIComponent(id)}`),
    retry: false,
  })
}

export function createCard(req: CreateCardRequest, options?: ApiOptions): Promise<Card> {
  return api<Card>('POST', '/api/cards', req, options)
}

export function updateCard(id: string, req: UpdateCardRequest, options?: ApiOptions): Promise<Card> {
  return api<Card>('PUT', `/api/cards/${encodeURIComponent(id)}`, req, options)
}

export function deleteCard(id: string): Promise<void> {
  return api<void>('DELETE', `/api/cards/${encodeURIComponent(id)}`)
}
