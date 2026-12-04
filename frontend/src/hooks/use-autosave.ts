import { useCallback, useEffect, useRef, useState } from 'react'

// 자동 저장. 글쓰기 화면이 쓰고, 영감 카드 화면도 같이 쓴다.
//
// - 고칠 때마다 change(value)를 부른다. 입력이 멈추고 delay(기본 1초) 뒤에 마지막 값만 저장한다.
// - 탭이 숨겨질 때(다른 앱으로 가거나 탭을 닫을 때)와 화면을 떠날 때 기다리지 않고 바로 저장한다.
//   탭이 숨겨질 때는 save에 keepalive: true를 넘긴다. 탭이 닫혀도 요청이 끝까지 가게 한다.
// - 저장은 한 번에 하나만 한다. 저장하는 동안 또 고치면, 그 저장이 끝난 뒤 이어서 저장한다.
//   그래서 save 안에서 응답의 새 version을 다음 저장에 넘겨도 차례가 어긋나지 않는다.
// - 저장이 실패하면 그 값을 버리지 않고 남겨 둔다. 다음에 고치거나 탭이 숨겨질 때 다시 저장한다.
//
// 버전 충돌(409 version_conflict)에서 자동 저장을 멈추고 두 버튼을 보이는 일은 충돌 알림 티켓(#19·#24)이 더한다.

export type AutosaveStatus =
  /** 연 뒤로 고친 것이 없다 */
  | 'idle'
  /** 고쳤고, 입력이 멈추기를 기다린다 */
  | 'pending'
  | 'saving'
  | 'saved'
  /** 마지막 저장이 실패했다. 고친 내용은 아직 이 기기에만 있다 */
  | 'error'

export interface AutosaveOptions<T> {
  /** 값을 저장한다. 실패하면 던진다. */
  save: (value: T, how: { keepalive: boolean }) => Promise<void>
  /** 입력이 멈추고 저장하기까지 기다리는 시간(ms) */
  delay?: number
}

export interface Autosave<T> {
  status: AutosaveStatus
  /** 고친 값을 알린다. */
  change: (value: T) => void
  /**
   * 기다리지 않고 지금 저장한다. 저장할 것이 없으면 아무것도 하지 않는다.
   * 고친 것을 모두 저장했으면(저장할 것이 없었어도) true, 저장이 실패했으면 false다(발행 전에 본다).
   */
  flush: (how?: { keepalive: boolean }) => Promise<boolean>
  /** 아직 저장하지 않은 값을 버린다(지우기 전에). */
  discard: () => void
}

export function useAutosave<T>({ save, delay = 1000 }: AutosaveOptions<T>): Autosave<T> {
  const [status, setStatus] = useState<AutosaveStatus>('idle')
  // 아직 저장하지 않은 마지막 값. 상자에 넣어 두어 undefined도 값으로 다룬다.
  const pending = useRef<{ value: T } | null>(null)
  const running = useRef<Promise<void> | null>(null)
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined)
  const saveRef = useRef(save)
  useEffect(() => {
    saveRef.current = save
  })

  const flush = useCallback(async ({ keepalive } = { keepalive: false }): Promise<boolean> => {
    clearTimeout(timer.current)
    while (running.current) await running.current
    const next = pending.current
    if (!next) return true
    pending.current = null
    setStatus('saving')
    let saved = false
    const run = (async () => {
      try {
        await saveRef.current(next.value, { keepalive })
        saved = true
        setStatus(pending.current ? 'pending' : 'saved')
      } catch {
        // 저장하는 동안 더 고친 값이 있으면 그것이 더 새것이다.
        pending.current ??= next
        setStatus('error')
      } finally {
        running.current = null
      }
    })()
    running.current = run
    await run
    return saved
  }, [])

  const change = useCallback(
    (value: T) => {
      pending.current = { value }
      setStatus('pending')
      clearTimeout(timer.current)
      timer.current = setTimeout(() => void flush(), delay)
    },
    [delay, flush],
  )

  const discard = useCallback(() => {
    clearTimeout(timer.current)
    pending.current = null
  }, [])

  // 탭이 숨겨지면 바로 저장하고, 화면을 떠나면(언마운트) 남은 것을 저장한다.
  useEffect(() => {
    const onVisibilityChange = () => {
      if (document.visibilityState === 'hidden') void flush({ keepalive: true })
    }
    document.addEventListener('visibilitychange', onVisibilityChange)
    return () => {
      document.removeEventListener('visibilitychange', onVisibilityChange)
      void flush()
    }
  }, [flush])

  return { status, change, flush, discard }
}
