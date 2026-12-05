import { queryOptions } from '@tanstack/react-query'
import { api } from './client'
import type { LoginRequest } from './types/LoginRequest'
import type { Me } from './types/Me'

/** 로그인 확인. 로그인하지 않았으면 401 ApiError로 실패한다. */
export const meQuery = queryOptions({
  queryKey: ['me'],
  queryFn: () => api<Me>('GET', '/api/me'),
  retry: false,
  staleTime: 5 * 60 * 1000,
})

export function logIn(password: string): Promise<Me> {
  const body: LoginRequest = { password }
  return api<Me>('POST', '/api/session', body)
}

/** 이 기기를 로그아웃한다. */
export function logOut(): Promise<void> {
  return api<void>('DELETE', '/api/session')
}

/** 이 블로그에 로그인한 모든 기기(이 기기 포함)를 로그아웃한다. */
export function logOutEverywhere(): Promise<void> {
  return api<void>('DELETE', '/api/sessions')
}
