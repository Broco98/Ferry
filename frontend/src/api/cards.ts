import { infiniteQueryOptions, queryOptions } from '@tanstack/react-query'
import { api, type ApiOptions } from './client'
import type { Card } from './types/Card'
import type { CardList } from './types/CardList'
import type { CardSort } from './types/CardSort'
import type { CreateCardRequest } from './types/CreateCardRequest'
import type { TagList } from './types/TagList'
import type { UpdateCardRequest } from './types/UpdateCardRequest'

/** 카드 쿼리 키의 앞부분. 카드를 만들거나 고치거나 지우면 [...cardsKey, 'list']로 목록을 다시 받는다. */
export const cardsKey = ['cards'] as const

/** 카드 목록을 거르고 늘어놓는 법. 모두 비면 모든 카드를 최근 만든 순으로. */
export interface CardFilter {
  /** 검색어: 제목이나 메모에 이 글자가 든 카드만 */
  q?: string
  /** 이 태그를 모두 가진 카드만 */
  tags?: string[]
  sort?: CardSort
}

/** 카드 목록 한 쪽의 주소. cursor는 앞 쪽 응답의 next_cursor를 그대로 넣는다. 태그는 tags=a&tags=b로 보낸다. */
function cardsPath(filter: CardFilter, cursor: string | null): string {
  const params = new URLSearchParams()
  if (filter.q) params.set('q', filter.q)
  for (const tag of filter.tags ?? []) params.append('tags', tag)
  if (filter.sort) params.set('sort', filter.sort)
  if (cursor !== null) params.set('cursor', cursor)
  const query = params.toString()
  return query ? `/api/cards?${query}` : '/api/cards'
}

/** 카드 목록: 거른 카드를 고른 차례로 50개씩, 커서로 다음 쪽을 받는다(useInfiniteQuery). */
export function cardsQuery(filter: CardFilter = {}) {
  return infiniteQueryOptions({
    queryKey: [...cardsKey, 'list', filter],
    queryFn: ({ pageParam }) => api<CardList>('GET', cardsPath(filter, pageParam)),
    initialPageParam: null as string | null,
    getNextPageParam: (page) => page.next_cursor,
  })
}

/**
 * 태그 목록(전에 쓴 태그): 지금 카드들이 가진 태그, 많이 쓴 것부터.
 * 카드를 고쳐도 따로 무효화하지 않는다. 쓰는 화면이 열릴 때마다 다시 받는다(staleTime 0).
 */
export function tagsQuery() {
  return queryOptions({
    queryKey: [...cardsKey, 'tags'],
    queryFn: async () => (await api<TagList>('GET', '/api/tags')).tags,
  })
}

/** 카드 하나. */
export function cardQuery(id: string) {
  return queryOptions({
    queryKey: [...cardsKey, 'one', id],
    queryFn: () => api<Card>('GET', `/api/cards/${encodeURIComponent(id)}`),
    retry: false,
  })
}

/** 카드를 만든다(새 카드 화면에 첫 내용이 생길 때). 제목이 비면 validation으로 실패한다. */
export function createCard(req: CreateCardRequest, options?: ApiOptions): Promise<Card> {
  return api<Card>('POST', '/api/cards', req, options)
}

/** 카드를 저장한다(자동 저장). 저장한 카드(새 version)를 돌려준다. */
export function updateCard(id: string, req: UpdateCardRequest, options?: ApiOptions): Promise<Card> {
  return api<Card>('PUT', `/api/cards/${encodeURIComponent(id)}`, req, options)
}

/** 카드를 지운다. 되돌릴 수 없다. */
export function deleteCard(id: string): Promise<void> {
  return api<void>('DELETE', `/api/cards/${encodeURIComponent(id)}`)
}
