import { useMutation, useQueryClient, type QueryKey } from '@tanstack/react-query'
import { Link, useNavigate } from '@tanstack/react-router'
import { ArrowLeft } from 'lucide-react'
import { useState, type ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { useAutosave, type Autosave, type AutosaveStatus } from '@/hooks/use-autosave'

// 영감 카드 화면(routes/card-edit.tsx)과 글쓰기 화면(routes/post-edit.tsx)이 같이 쓰는 조각.

/** 고치는 화면이 돌아가는 목록. */
type ListPath = '/cards' | '/posts'

/** 목록으로 돌아가는 링크(화면 맨 위 왼쪽). */
export function BackLink({ to, children }: { to: ListPath; children: ReactNode }) {
  return (
    <Button variant="ghost" size="sm" className="self-start" asChild>
      <Link to={to}>
        <ArrowLeft data-icon="inline-start" />
        {children}
      </Link>
    </Button>
  )
}

/** 자동 저장 상태. 실패와 충돌은 빨간색이다. `text`가 null이면 비워 둔다. */
export function SaveStatus({ status, text }: { status: AutosaveStatus; text: string | null }) {
  const failed = status === 'error' || status === 'conflict'
  return (
    <span role="status" className={failed ? 'text-sm text-destructive' : 'text-sm text-muted-foreground'}>
      {text}
    </span>
  )
}

/**
 * 다른 기기 내용 불러오기: 버전 충돌에서 "다른 기기 내용 불러오기"를 고르면 받은 것으로 입력 칸을 새로 만든다
 * (에디터는 처음 문서만 읽는다). 입력 칸에 `key`를 주면 `load`할 때마다 `value`로 새로 만들어진다.
 */
export function useReload<T>(initial: T): { value: T; key: number; load: (theirs: T) => void } {
  const [loaded, setLoaded] = useState<{ value: T; count: number } | null>(null)
  return {
    value: loaded ? loaded.value : initial,
    key: loaded?.count ?? 0,
    load: (theirs) => setLoaded((prev) => ({ value: theirs, count: (prev?.count ?? 0) + 1 })),
  }
}

/**
 * 자동 저장(hooks/use-autosave.ts). 저장은 mutation으로 보낸다(401이면 router.tsx의 전역 처리기가 로그인 화면으로 보낸다).
 * `save`가 저장한 것을 `onSaved`로 받는다. `save`가 null이면 저장하지 않은 것이다(아무것도 없는 새 카드).
 * D: 저장하는 값. C: 저장한 것이자 버전 충돌일 때 서버의 지금 내용(카드면 Card, 글이면 Post).
 */
export function useSavingAutosave<D, C>(
  save: (value: D, how: { keepalive: boolean }) => Promise<C | null>,
  onSaved: (saved: C) => void,
): Autosave<D, C> {
  const mutation = useMutation({
    mutationFn: ({ value, keepalive }: { value: D; keepalive: boolean }) => save(value, { keepalive }),
    onSuccess: (saved) => {
      if (saved !== null) onSaved(saved)
    },
  })
  return useAutosave<D, C>({
    save: async (value, how) => {
      await mutation.mutateAsync({ value, ...how })
    },
  })
}

/** 지우고 목록으로 간다. 지운 것을 캐시에서 버리고 목록을 다시 받게 한다. */
export function useRemoveThenLeave({
  remove,
  queryKey,
  listKey,
  to,
}: {
  remove: () => Promise<void>
  /** 지운 것의 쿼리 키(지운 뒤에 부른다) */
  queryKey: () => QueryKey
  listKey: QueryKey
  to: ListPath
}) {
  const queryClient = useQueryClient()
  const navigate = useNavigate()
  return useMutation({
    mutationFn: remove,
    onSuccess: async () => {
      queryClient.removeQueries({ queryKey: queryKey() })
      await queryClient.invalidateQueries({ queryKey: listKey })
      await navigate({ to })
    },
  })
}
