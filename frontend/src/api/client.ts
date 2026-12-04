import type { ErrorBody } from './types/ErrorBody'
import type { ErrorCode } from './types/ErrorCode'

// 서버 API를 부르는 곳은 이것 하나다. 요청·응답 타입은 ts-rs가 만든 ./types/*에서 가져온다(손으로 쓰지 않는다).
//
// - 상태를 바꾸는 요청(GET·HEAD가 아닌 것)에는 X-Ferry: 1을 붙인다. 없으면 서버가 거절한다(CSRF 막기).
// - 실패하면 서버의 { error: { code, message } }를 읽어 ApiError로 던진다. 화면 문구는 t(`error.${code}`)로 고른다.
// - 그림 올리기는 FormData를 body로 넘긴다. Content-Type은 브라우저가 넣는다.

export class ApiError extends Error {
  readonly code: ErrorCode
  readonly status: number
  /** 서버가 보낸 본문 전체. 409 version_conflict의 지금 내용 같은 것을 여기서 읽는다. */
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
  /**
   * 탭이 닫혀도 요청을 끝까지 보낸다(fetch keepalive). 자동 저장이 탭이 숨겨질 때 쓴다.
   * 브라우저가 keepalive 본문을 64KiB로 막으므로, 그보다 큰 본문은 보통 요청으로 보낸다.
   */
  keepalive?: boolean
}

/** keepalive로 보낼 본문의 한도. 브라우저 한도(64KiB)보다 조금 작게 둔다. */
const KEEPALIVE_LIMIT = 60 * 1024

export async function api<T>(
  method: Method,
  path: string,
  body?: unknown,
  options: ApiOptions = {},
): Promise<T> {
  const headers: Record<string, string> = {}
  if (method !== 'GET') headers['X-Ferry'] = '1'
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
      (typeof payload === 'string' && new TextEncoder().encode(payload).length <= KEEPALIVE_LIMIT))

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

/** 로그인이 필요하다는 오류(세션이 없거나 끝남)인가 */
export function isUnauthorized(error: unknown): boolean {
  return error instanceof ApiError && error.status === 401
}

/**
 * 409 version_conflict면 서버의 지금 내용(`error.current`: 카드면 Card, 글이면 Post), 아니면 null.
 * 다른 기기가 먼저 고쳐서 저장하지 않았다는 뜻이다. 자동 저장 훅(useAutosave)이 이것으로 충돌을 안다.
 */
export function versionConflict<T>(error: unknown): T | null {
  if (!(error instanceof ApiError) || error.code !== 'version_conflict') return null
  const current = (error.body as ErrorBody | null)?.error.current
  return current === undefined ? null : (current as T)
}
