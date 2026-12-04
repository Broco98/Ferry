import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { Link, getRouteApi, useNavigate } from '@tanstack/react-router'
import type { JSONContent } from '@tiptap/core'
import { ArrowLeft, Trash2 } from 'lucide-react'
import { useEffect, useRef, useState, type ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { cardQuery, cardsKey, createCard, deleteCard, updateCard } from '@/api/cards'
import { ApiError } from '@/api/client'
import type { Card } from '@/api/types/Card'
import { ConflictDialog } from '@/components/conflict-dialog'
import { TagInput } from '@/components/tag-input'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from '@/components/ui/alert-dialog'
import { Button } from '@/components/ui/button'
import { MemoEditor } from '@/editor/MemoEditor'
import { emptyMemo, isMemoEmpty } from '@/editor/memo'
import { useAutosave } from '@/hooks/use-autosave'
import { deviceTimeTitle } from '@/lib/format'

const route = getRouteApi('/owner/cards/$cardId')

/** 새 카드 화면의 주소 값: `/admin/cards/new` */
export const NEW_CARD = 'new'

/**
 * 카드 화면: 새 카드(`/cards/new`)와 카드 열기(`/cards/<id>`). 제목, 태그, 메모를 적으면 저절로 저장된다.
 *
 * 새 카드는 첫 내용이 생길 때 만들고, 주소를 그 카드로 바꾼다. 같은 라우트라 화면(에디터와 커서)은 그대로 남는다.
 */
export function CardEditPage() {
  const { cardId } = route.useParams()
  const navigate = useNavigate()
  // 이 화면에서 새로 만든 카드. 주소가 그 카드로 바뀌어도 새 카드 화면을 그대로 둔다.
  const [createdId, setCreatedId] = useState<string | null>(null)

  if (cardId === NEW_CARD || cardId === createdId) {
    return (
      <CardForm
        key={NEW_CARD}
        card={null}
        onCreated={(id) => {
          setCreatedId(id)
          void navigate({ to: '/cards/$cardId', params: { cardId: id }, replace: true })
        }}
      />
    )
  }
  return <ExistingCard key={cardId} id={cardId} />
}

/** 있는 카드를 연다. 늘 서버에서 새로 받는다(다른 기기가 저장한 것을 놓치지 않으려는 것이다). */
function ExistingCard({ id }: { id: string }) {
  const { t } = useTranslation()
  const card = useQuery({ ...cardQuery(id), refetchOnMount: 'always', refetchOnWindowFocus: false })

  if (card.isError) {
    const notFound = card.error instanceof ApiError && card.error.code === 'not_found'
    return (
      <Page>
        <BackLink />
        <p role="alert" className="text-sm text-destructive">
          {notFound ? t('cardEdit.notFound') : t('common.networkError')}
        </p>
      </Page>
    )
  }
  if (!card.isFetchedAfterMount || !card.data) return null
  return <CardForm card={card.data} />
}

function Page({ children }: { children: ReactNode }) {
  return <main className="mx-auto flex min-h-dvh w-full max-w-2xl flex-col gap-3 p-4 sm:p-6">{children}</main>
}

function BackLink() {
  const { t } = useTranslation()
  return (
    <Button variant="ghost" size="sm" className="self-start" asChild>
      <Link to="/cards">
        <ArrowLeft data-icon="inline-start" />
        {t('cardEdit.back')}
      </Link>
    </Button>
  )
}

interface Draft {
  title: string
  tags: string[]
  memo: JSONContent
}

/**
 * 카드 하나를 적는다. `card`가 없으면 새 카드다.
 *
 * 버전 충돌에서 "다른 기기 내용 불러오기"를 고르면 받은 카드로 입력 칸을 새로 만든다(메모 에디터는 처음 내용만 읽는다).
 */
function CardForm({ card, onCreated }: { card: Card | null; onCreated?: (id: string) => void }) {
  const [loaded, setLoaded] = useState<{ card: Card; count: number } | null>(null)
  return (
    <CardFields
      key={loaded?.count ?? 0}
      card={loaded?.card ?? card}
      onCreated={onCreated}
      onLoad={(theirs) => setLoaded((prev) => ({ card: theirs, count: (prev?.count ?? 0) + 1 }))}
    />
  )
}

/**
 * 카드의 입력 칸들. `card`는 처음 값으로만 쓴다(그 뒤로는 이 화면의 내용이 원본이다).
 *
 * - 새 카드는 제목과 메모가 모두 비어 있으면 만들지 않는다. 제목 칸이 빈 채로 처음 저장하면 이 기기의 시각이 제목이 된다.
 * - 만든 뒤에 제목 칸을 비우면 서버의 제목을 그대로 두고(제목은 비면 안 된다), 칸을 떠날 때 그 제목을 다시 보인다.
 */
function CardFields({
  card,
  onCreated,
  onLoad,
}: {
  card: Card | null
  onCreated?: (id: string) => void
  /** 다른 기기 내용 불러오기: 이 카드로 화면을 다시 만든다. */
  onLoad: (card: Card) => void
}) {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const navigate = useNavigate()
  const [title, setTitle] = useState(card?.title ?? '')
  const [tags, setTags] = useState(card?.tags ?? [])
  const draft = useRef<Draft>({ title: card?.title ?? '', tags: card?.tags ?? [], memo: card?.memo ?? emptyMemo() })
  // 서버의 카드: id, 마지막으로 받은 version과 제목. 새 카드는 만들 때 생긴다.
  const id = useRef(card?.id ?? null)
  const version = useRef(card?.version ?? 0)
  const savedTitle = useRef(card?.title ?? null)
  const [hasCard, setHasCard] = useState(card !== null)
  // 화면을 떠난 뒤에 끝난 저장(언마운트 때의 저장)은 주소를 바꾸지 않는다.
  const mounted = useRef(true)
  useEffect(() => {
    mounted.current = true
    return () => {
      mounted.current = false
    }
  }, [])

  function received(saved: Card) {
    version.current = saved.version
    savedTitle.current = saved.title
    queryClient.setQueryData(cardQuery(saved.id).queryKey, saved)
    void queryClient.invalidateQueries({ queryKey: [...cardsKey, 'list'] })
  }

  /** 저장한다. 새 카드인데 아무것도 없으면 만들지 않고 null. */
  async function store(value: Draft, keepalive: boolean): Promise<Card | null> {
    const blankTitle = value.title.trim() === ''
    if (id.current === null) {
      if (blankTitle && isMemoEmpty(value.memo)) return null
      const title = blankTitle ? deviceTimeTitle() : value.title
      if (blankTitle) fillTitle(title)
      const created = await createCard({ title, tags: value.tags, memo: value.memo }, { keepalive })
      id.current = created.id
      setHasCard(true)
      if (mounted.current) onCreated?.(created.id)
      return created
    }
    const title = blankTitle ? (savedTitle.current ?? deviceTimeTitle()) : value.title
    return updateCard(
      id.current,
      { title, tags: value.tags, memo: value.memo, version: version.current },
      { keepalive },
    )
  }

  const save = useMutation({
    mutationFn: ({ value, keepalive }: { value: Draft; keepalive: boolean }) => store(value, keepalive),
    onSuccess: (saved) => {
      if (saved) received(saved)
    },
  })
  const autosave = useAutosave<Draft, Card>({
    save: async (value, { keepalive }) => {
      await save.mutateAsync({ value, keepalive })
    },
  })

  const remove = useMutation({
    mutationFn: () => deleteCard(id.current!),
    onSuccess: async () => {
      queryClient.removeQueries({ queryKey: cardQuery(id.current!).queryKey })
      await queryClient.invalidateQueries({ queryKey: [...cardsKey, 'list'] })
      await navigate({ to: '/cards' })
    },
  })

  /** 제목 칸이 아직 비어 있으면 이 제목을 넣는다(카드를 만들 때 이 기기의 시각). */
  function fillTitle(value: string) {
    if (draft.current.title.trim() !== '') return
    draft.current = { ...draft.current, title: value }
    setTitle(value)
  }

  function change(next: Partial<Draft>) {
    draft.current = { ...draft.current, ...next }
    autosave.change(draft.current)
  }

  function changeTitle(value: string) {
    setTitle(value)
    change({ title: value })
  }

  function changeTags(value: string[]) {
    setTags(value)
    change({ tags: value })
  }

  // 만든 카드의 제목 칸을 비운 채 떠나면 서버의 제목을 다시 보인다.
  function leaveTitle() {
    if (title.trim() === '' && savedTitle.current !== null) {
      draft.current = { ...draft.current, title: savedTitle.current }
      setTitle(savedTitle.current)
    }
  }

  // 새 카드는 만들기 전에는 저장 상태를 보이지 않는다(비어 있으면 저장하지 않으므로). 저장 중과 실패만 보인다.
  const status =
    autosave.status === 'idle' || (!hasCard && autosave.status !== 'saving' && autosave.status !== 'error')
      ? null
      : t(`cardEdit.save.${autosave.status}`)

  return (
    <Page>
      <header className="flex items-center justify-between gap-2">
        <BackLink />
        <div className="flex items-center gap-3">
          <span
            role="status"
            className={
              autosave.status === 'error' || autosave.status === 'conflict'
                ? 'text-sm text-destructive'
                : 'text-sm text-muted-foreground'
            }
          >
            {status}
          </span>
          {hasCard && (
            <DeleteCard
              pending={remove.isPending}
              onConfirm={() => {
                // 지울 카드를 저장하지 않는다.
                autosave.discard()
                remove.mutate()
              }}
            />
          )}
        </div>
      </header>

      {remove.isError && (
        <p role="alert" className="text-sm text-destructive">
          {remove.error instanceof ApiError ? t(`error.${remove.error.code}`) : t('common.networkError')}
        </p>
      )}

      <input
        aria-label={t('cardEdit.titleLabel')}
        placeholder={t('cardEdit.titlePlaceholder')}
        className="w-full bg-transparent text-xl font-bold outline-none placeholder:text-muted-foreground"
        value={title}
        onChange={(e) => changeTitle(e.target.value)}
        onBlur={leaveTitle}
      />
      <TagInput tags={tags} onChange={changeTags} />
      <MemoEditor
        initialContent={draft.current.memo}
        onChange={(memo) => change({ memo })}
        autoFocus={card === null}
      />
      <ConflictDialog
        open={autosave.conflict !== null}
        onOverwrite={() => {
          // 서버의 지금 version으로 이 기기 내용을 다시 보낸다.
          if (autosave.conflict) received(autosave.conflict)
          void autosave.overwrite()
        }}
        onLoad={() => {
          const theirs = autosave.conflict
          if (!theirs) return
          autosave.takeTheirs()
          received(theirs)
          onLoad(theirs)
        }}
      />
    </Page>
  )
}

/** 지우기 단추. 확인을 거쳐 지운다(되돌릴 수 없다). */
function DeleteCard({ pending, onConfirm }: { pending: boolean; onConfirm: () => void }) {
  const { t } = useTranslation()
  return (
    <AlertDialog>
      <AlertDialogTrigger asChild>
        <Button variant="ghost" size="sm" disabled={pending}>
          <Trash2 data-icon="inline-start" />
          {t('cardEdit.delete.button')}
        </Button>
      </AlertDialogTrigger>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t('cardEdit.delete.title')}</AlertDialogTitle>
          <AlertDialogDescription>{t('cardEdit.delete.description')}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>{t('cardEdit.delete.cancel')}</AlertDialogCancel>
          <AlertDialogAction variant="destructive" onClick={onConfirm}>
            {t('cardEdit.delete.confirm')}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  )
}
