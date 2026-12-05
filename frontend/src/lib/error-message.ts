import { ApiError } from '@/api/client'
import type { ErrorCode } from '@/api/types/ErrorCode'
import i18n from '@/i18n'
import { UnreadableImageError } from '@/lib/shrink-image'

export function errorMessage(error: unknown, overrides: Partial<Record<ErrorCode, string>> = {}): string {
  if (!(error instanceof ApiError)) return i18n.t('common.networkError')
  return overrides[error.code] ?? i18n.t(`error.${error.code}`)
}

export function imageErrorMessage(error: unknown): string {
  if (error instanceof UnreadableImageError) return i18n.t('image.unreadable')
  return i18n.t('image.failed', { reason: errorMessage(error) })
}
