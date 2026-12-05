import type { ErrorBody } from './types/ErrorBody'
import type { ErrorCode } from './types/ErrorCode'

export class ApiError extends Error {
  readonly code: ErrorCode
  readonly status: number
  readonly body: unknown

  constructor(code: ErrorCode, status: number, message: string, body: unknown) {
    super(message)
    this.name = 'ApiError'
    this.code = code
    this.status = status
    this.body = body
  }
}

type Method = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE'

export interface ApiOptions {
  keepalive?: boolean
}

const CSRF_GUARD_HEADER = 'X-Ferry'

const KEEPALIVE_MAX_BODY_BYTES = 60 * 1024

export async function api<T>(
  method: Method,
  path: string,
  body?: unknown,
  options: ApiOptions = {},
): Promise<T> {
  const headers: Record<string, string> = {}
  if (method !== 'GET') headers[CSRF_GUARD_HEADER] = '1'
  let payload: BodyInit | undefined
  if (body instanceof FormData) {
    payload = body
  } else if (body !== undefined) {
    headers['Content-Type'] = 'application/json'
    payload = JSON.stringify(body)
  }

  const keepalive =
    options.keepalive === true &&
    (payload === undefined ||
      (typeof payload === 'string' && new TextEncoder().encode(payload).length <= KEEPALIVE_MAX_BODY_BYTES))

  const res = await fetch(path, {
    method,
    headers,
    body: payload,
    credentials: 'same-origin',
    keepalive,
  })
  if (!res.ok) {
    const data = (await res.json().catch(() => null)) as ErrorBody | null
    throw new ApiError(
      data?.error.code ?? 'internal',
      res.status,
      data?.error.message ?? res.statusText,
      data,
    )
  }
  if (res.status === 204) return undefined as T
  return (await res.json()) as T
}

export function isUnauthorized(error: unknown): boolean {
  return error instanceof ApiError && error.status === 401
}

export function versionConflict<T>(error: unknown): T | null {
  if (!(error instanceof ApiError) || error.code !== 'version_conflict') return null
  const current = (error.body as ErrorBody | null)?.error.current
  return current === undefined ? null : (current as T)
}
