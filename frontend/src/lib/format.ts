const dateTime = new Intl.DateTimeFormat('ko-KR', { dateStyle: 'medium', timeStyle: 'short' })

/** 서버가 준 시각(RFC 3339)을 이 기기의 시간대로 보인다. 예: 2026. 12. 4. 오전 10:00 */
export function formatDateTime(iso: string): string {
  return dateTime.format(new Date(iso))
}
