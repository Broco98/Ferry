import { queryOptions } from '@tanstack/react-query'
import { api } from './client'
import type { LoginRequest } from './types/LoginRequest'
import type { Me } from './types/Me'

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

export function logOut(): Promise<void> {
  return api<void>('DELETE', '/api/session')
}

export function logOutEverywhere(): Promise<void> {
  return api<void>('DELETE', '/api/sessions')
}
