import { infiniteQueryOptions, queryOptions } from '@tanstack/react-query'
import { api, type ApiOptions } from './client'
import type { Card } from './types/Card'
import type { CardList } from './types/CardList'
import type { CreateCardRequest } from './types/CreateCardRequest'
import type { UpdateCardRequest } from './types/UpdateCardRequest'

/** 카드 쿼리 키의 앞부분. 카드를 만들거나 고치거나 지우면 [...cardsKey, 'list']로 목록을 다시 받는다. */
export const cardsKey = ['cards'] as const

/**
 * 카드 목록 한 쪽의 주소. cursor는 앞 쪽 응답의 next_cursor를 그대로 넣는다.
 * 검색(q), 태그(tags), 정렬(sort)은 카드 목록 티켓(#18)이 여기와 cardsQuery의 queryKey에 더한다.
 */
function cardsPath(cursor: string | null): string {
  const params = new URLSearchParams()
  if (cursor !== null) params.set('cursor', cursor)
  const query = params.toString()
  return query ? `/api/cards?${query}` : '/api/cards'
}

/** 카드 목록: 최근 만든 순으로 50개씩, 커서로 다음 쪽을 받는다(useInfiniteQuery). */
export function cardsQuery() {
  return infiniteQueryOptions({
    queryKey: [...cardsKey, 'list'],
    queryFn: ({ pageParam }) => api<CardList>('GET', cardsPath(pageParam)),
    initialPageParam: null as string | null,
    getNextPageParam: (page) => page.next_cursor,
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
