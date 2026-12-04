const dateTime = new Intl.DateTimeFormat('ko-KR', { dateStyle: 'medium', timeStyle: 'short' })

/** 서버가 준 시각(RFC 3339)을 이 기기의 시간대로 보인다. 예: 2026. 12. 4. 오전 10:00 */
export function formatDateTime(iso: string): string {
  return dateTime.format(new Date(iso))
}

/**
 * 이 기기의 시각을 `YYYY-MM-DD HH:mm`로(기기 시간대). 예: 2026-12-02 18:40
 * 제목 칸이 빈 채로 영감 카드를 처음 저장할 때 이것이 제목이 된다.
 */
export function deviceTimeTitle(now: Date = new Date()): string {
  const pad = (n: number) => String(n).padStart(2, '0')
  const date = `${now.getFullYear()}-${pad(now.getMonth() + 1)}-${pad(now.getDate())}`
  return `${date} ${pad(now.getHours())}:${pad(now.getMinutes())}`
}
