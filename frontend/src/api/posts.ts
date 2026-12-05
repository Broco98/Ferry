import { queryOptions } from '@tanstack/react-query'
import { api, type ApiOptions } from './client'
import type { Post } from './types/Post'
import type { PostList } from './types/PostList'
import type { PostState } from './types/PostState'
import type { PublishRequest } from './types/PublishRequest'
import type { UpdatePostRequest } from './types/UpdatePostRequest'

export const postsKey = ['posts'] as const

export function postsQuery(state?: PostState) {
  return queryOptions({
    queryKey: [...postsKey, 'list', state ?? 'all'],
    queryFn: () => api<PostList>('GET', state ? `/api/posts?state=${state}` : '/api/posts'),
  })
}

export function postQuery(id: string) {
  return queryOptions({
    queryKey: [...postsKey, 'one', id],
    queryFn: () => api<Post>('GET', `/api/posts/${encodeURIComponent(id)}`),
    retry: false,
  })
}

export function createPost(): Promise<Post> {
  return api<Post>('POST', '/api/posts')
}

export function updatePost(id: string, req: UpdatePostRequest, options?: ApiOptions): Promise<Post> {
  return api<Post>('PUT', `/api/posts/${encodeURIComponent(id)}`, req, options)
}

export function publishPost(id: string, req: PublishRequest): Promise<Post> {
  return api<Post>('POST', `/api/posts/${encodeURIComponent(id)}/publish`, req)
}

export function unpublishPost(id: string): Promise<Post> {
  return api<Post>('POST', `/api/posts/${encodeURIComponent(id)}/unpublish`)
}

export function postAddress(number: number): string {
  return `/posts/${number}`
}

export function deletePost(id: string): Promise<void> {
  return api<void>('DELETE', `/api/posts/${encodeURIComponent(id)}`)
}
