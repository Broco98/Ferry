import { queryOptions } from '@tanstack/react-query'
import { api, type ApiOptions } from './client'
import type { Post } from './types/Post'
import type { PostList } from './types/PostList'
import type { PostState } from './types/PostState'
import type { PublishRequest } from './types/PublishRequest'
import type { UpdatePostRequest } from './types/UpdatePostRequest'

/** 글 목록의 쿼리 키 앞부분. 글을 만들거나 고치거나 지우면 이것으로 목록을 다시 받는다. */
export const postsKey = ['posts'] as const

/** 글 목록: 최근 고친 순. state를 주면 그 상태의 글만. */
export function postsQuery(state?: PostState) {
  return queryOptions({
    queryKey: [...postsKey, 'list', state ?? 'all'],
    queryFn: () => api<PostList>('GET', state ? `/api/posts?state=${state}` : '/api/posts'),
  })
}

/** 글 하나. */
export function postQuery(id: string) {
  return queryOptions({
    queryKey: [...postsKey, 'one', id],
    queryFn: () => api<Post>('GET', `/api/posts/${encodeURIComponent(id)}`),
    retry: false,
  })
}

/** 빈 초안을 만든다. */
export function createPost(): Promise<Post> {
  return api<Post>('POST', '/api/posts')
}

/** 제목과 본문을 저장한다(자동 저장). 저장한 글(새 version)을 돌려준다. */
export function updatePost(id: string, req: UpdatePostRequest, options?: ApiOptions): Promise<Post> {
  return api<Post>('PUT', `/api/posts/${encodeURIComponent(id)}`, req, options)
}

/**
 * 글을 발행한다. 마지막으로 받은 version을 보낸다(주인이 본 것과 다른 내용이 발행되지 않게).
 * 발행한 글(글 번호, 발행일)을 돌려준다. 카테고리가 없으면 category_required로 실패한다.
 */
export function publishPost(id: string, req: PublishRequest): Promise<Post> {
  return api<Post>('POST', `/api/posts/${encodeURIComponent(id)}/publish`, req)
}

/**
 * 공개 글을 비공개로 바꾼다: 독자에게서 사라진다. 글 번호와 발행일은 남아서, 다시 발행하면 같은 글 주소로 돌아온다.
 * 공개 글이 아니면 validation으로 실패한다.
 */
export function unpublishPost(id: string): Promise<Post> {
  return api<Post>('POST', `/api/posts/${encodeURIComponent(id)}/unpublish`)
}

/** 글 주소: 독자가 글을 여는 주소(`/posts/<글 번호>`). */
export function postAddress(number: number): string {
  return `/posts/${number}`
}

/** 글을 지운다. 되돌릴 수 없다. */
export function deletePost(id: string): Promise<void> {
  return api<void>('DELETE', `/api/posts/${encodeURIComponent(id)}`)
}
