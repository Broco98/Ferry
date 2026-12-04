import { useCallback, useEffect, useRef, useState } from 'react'
import { versionConflict } from '@/api/client'

// 자동 저장. 글쓰기 화면이 쓰고, 영감 카드 화면도 같이 쓴다.
//
// - 고칠 때마다 change(value)를 부른다. 입력이 멈추고 delay(기본 1초) 뒤에 마지막 값만 저장한다.
// - 탭이 숨겨질 때(다른 앱으로 가거나 탭을 닫을 때)와 화면을 떠날 때 기다리지 않고 바로 저장한다.
//   탭이 숨겨질 때는 save에 keepalive: true를 넘긴다. 탭이 닫혀도 요청이 끝까지 가게 한다.
// - 저장은 한 번에 하나만 한다. 저장하는 동안 또 고치면, 그 저장이 끝난 뒤 이어서 저장한다.
//   그래서 save 안에서 응답의 새 version을 다음 저장에 넘겨도 차례가 어긋나지 않는다.
// - 저장이 실패하면 그 값을 버리지 않고 남겨 둔다. 다음에 고치거나 탭이 숨겨질 때 다시 저장한다.
// - 저장이 버전 충돌(409 version_conflict)로 실패하면 자동 저장을 멈춘다(status 'conflict', conflict에 서버의 지금 내용).
//   고친 값은 남겨 두고, 고쳐도·탭이 숨겨져도·화면을 떠나도 저장하지 않는다. 주인이 고를 때까지 기다린다.
//   - 이 기기 내용으로 덮어쓰기: save가 보낼 version을 conflict의 것으로 바꾼 뒤 overwrite()
//   - 다른 기기 내용 불러오기: takeTheirs()로 남은 값을 버리고, 화면을 conflict의 내용으로 바꾼다
//   충돌 창은 components/conflict-dialog.tsx다. 영감 카드(card-edit.tsx)가 쓰는 법을 본보기로 한다.

export type AutosaveStatus =
  /** 연 뒤로 고친 것이 없다 */
  | 'idle'
  /** 고쳤고, 입력이 멈추기를 기다린다 */
  | 'pending'
  | 'saving'
  | 'saved'
  /** 마지막 저장이 실패했다. 고친 내용은 아직 이 기기에만 있다 */
  | 'error'
  /** 다른 기기가 먼저 고쳐 저장하지 않았다(버전 충돌). 고를 때까지 자동 저장을 멈춘다 */
  | 'conflict'

export interface AutosaveOptions<T> {
  /** 값을 저장한다. 실패하면 던진다. */
  save: (value: T, how: { keepalive: boolean }) => Promise<void>
  /** 입력이 멈추고 저장하기까지 기다리는 시간(ms) */
  delay?: number
}

/** T: 저장하는 값. C: 버전 충돌일 때 서버가 돌려준 지금 내용(카드면 Card, 글이면 Post). */
export interface Autosave<T, C = unknown> {
  status: AutosaveStatus
  /** 버전 충돌이면 서버의 지금 내용(409의 error.current). 충돌이 아니면 null. */
  conflict: C | null
  /** 고친 값을 알린다. */
  change: (value: T) => void
  /**
   * 기다리지 않고 지금 저장한다. 저장할 것이 없으면 아무것도 하지 않는다.
   * 고친 것을 모두 저장했으면(저장할 것이 없었어도) true, 저장이 실패했으면 false다(발행 전에 본다).
   */
  flush: (how?: { keepalive: boolean }) => Promise<boolean>
  /** 아직 저장하지 않은 값을 버린다(지우기 전에). */
  discard: () => void
  /**
   * 충돌을 끝내고 이 기기의 값을 바로 다시 저장한다("이 기기 내용으로 덮어쓰기").
   * 부르기 전에 save가 보낼 version을 conflict의 version으로 바꿔 둔다. 그 사이 또 고친 기기가 있으면 다시 충돌한다.
   */
  overwrite: () => Promise<boolean>
  /** 충돌을 끝내고 이 기기에서 저장하지 않은 값을 버린다("다른 기기 내용 불러오기"). 화면은 부르는 쪽이 conflict로 바꾼다. */
  takeTheirs: () => void
  /**
   * 저장이 아닌 요청(글의 발행)이 버전 충돌로 거절됐다. 저장이 충돌한 것처럼 자동 저장을 멈춘다.
   * value는 이 기기의 지금 값이다. 덮어쓰기를 고르면 이것을 저장한다(아직 저장하지 않은 값이 있으면 그것을).
   */
  reportConflict: (current: C, value: T) => void
}

export function useAutosave<T, C = unknown>({ save, delay = 1000 }: AutosaveOptions<T>): Autosave<T, C> {
  const [status, setStatus] = useState<AutosaveStatus>('idle')
  const [conflict, setConflict] = useState<C | null>(null)
  // 충돌 중인가. 저장을 멈추는 판정은 이것으로 한다(타이머와 이벤트 처리기가 최신 값을 보게).
  const conflicted = useRef(false)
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
    if (conflicted.current) return false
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
      } catch (error) {
        // 저장하는 동안 더 고친 값이 있으면 그것이 더 새것이다.
        pending.current ??= next
        const current = versionConflict<C>(error)
        if (current === null) {
          setStatus('error')
        } else {
          clearTimeout(timer.current)
          conflicted.current = true
          setConflict(current)
          setStatus('conflict')
        }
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
      if (conflicted.current) return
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

  const overwrite = useCallback(() => {
    conflicted.current = false
    setConflict(null)
    setStatus(pending.current ? 'pending' : 'saved')
    return flush()
  }, [flush])

  const takeTheirs = useCallback(() => {
    clearTimeout(timer.current)
    pending.current = null
    conflicted.current = false
    setConflict(null)
    setStatus('saved')
  }, [])

  const reportConflict = useCallback((current: C, value: T) => {
    clearTimeout(timer.current)
    pending.current ??= { value }
    conflicted.current = true
    setConflict(current)
    setStatus('conflict')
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

  return { status, conflict, change, flush, discard, overwrite, takeTheirs, reportConflict }
}
