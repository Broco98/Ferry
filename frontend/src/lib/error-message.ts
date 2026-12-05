import { ApiError } from '@/api/client'
import type { ErrorCode } from '@/api/types/ErrorCode'
import i18n from '@/i18n'

/**
 * API를 부르다 난 오류의 화면 문구. 서버가 답한 오류는 그 코드의 문구(`ko.error`), 서버에 닿지 못한 오류
 * (ApiError가 아닌 것)는 `common.networkError`다. `overrides`로 그 화면에서만 코드의 문구를 바꾼다.
 */
export function errorMessage(error: unknown, overrides: Partial<Record<ErrorCode, string>> = {}): string {
  if (!(error instanceof ApiError)) return i18n.t('common.networkError')
  return overrides[error.code] ?? i18n.t(`error.${error.code}`)
}
