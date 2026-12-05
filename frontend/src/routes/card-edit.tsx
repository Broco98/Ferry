import { useQuery, useQueryClient } from '@tanstack/react-query'
import { getRouteApi, useNavigate } from '@tanstack/react-router'
import type { JSONContent } from '@tiptap/core'
import { Trash2 } from 'lucide-react'
import { useEffect, useRef, useState, type ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { cardQuery, cardsKey, createCard, deleteCard, updateCard } from '@/api/cards'
import type { Card } from '@/api/types/Card'
import { ConflictDialog } from '@/components/conflict-dialog'
import { BackLink, SaveStatus, useReload, useRemoveThenLeave, useSavingAutosave } from '@/components/edit-page'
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
import { errorMessage } from '@/lib/error-message'
import { deviceTimeTitle } from '@/lib/format'

const route = getRouteApi('/owner/cards/$cardId')

export const NEW_CARD = 'new'

const alwaysRefetchOnOpen = { refetchOnMount: 'always', refetchOnWindowFocus: false } as const

export function CardEditPage() {
  const { cardId } = route.useParams()
  const navigate = useNavigate()
  const [createdOnThisScreen, setCreatedOnThisScreen] = useState<string | null>(null)
  const keepNewCardFormMounted = cardId === NEW_CARD || cardId === createdOnThisScreen

  if (keepNewCardFormMounted) {
    return (
      <CardForm
        key={NEW_CARD}
        card={null}
        onCreated={(id) => {
          setCreatedOnThisScreen(id)
          void navigate({ to: '/cards/$cardId', params: { cardId: id }, replace: true })
        }}
      />
    )
  }
  return <ExistingCard key={cardId} id={cardId} />
}

function ExistingCard({ id }: { id: string }) {
  const { t } = useTranslation()
  const card = useQuery({ ...cardQuery(id), ...alwaysRefetchOnOpen })

  if (card.isError) {
    return (
      <Page>
        <CardsLink />
        <p role="alert" className="text-sm text-destructive">
          {errorMessage(card.error, { not_found: t('cardEdit.notFound') })}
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

function CardsLink() {
  const { t } = useTranslation()
  return <BackLink to="/cards">{t('cardEdit.back')}</BackLink>
}

interface Draft {
  title: string
  tags: string[]
  memo: JSONContent
}

function CardForm({ card, onCreated }: { card: Card | null; onCreated?: (id: string) => void }) {
  const reload = useReload(card)
  return <CardFields key={reload.key} initialCard={reload.value} onCreated={onCreated} onLoad={reload.load} />
}

function CardFields({
  initialCard,
  onCreated,
  onLoad,
}: {
  initialCard: Card | null
  onCreated?: (id: string) => void
  onLoad: (card: Card) => void
}) {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const [title, setTitle] = useState(initialCard?.title ?? '')
  const [tags, setTags] = useState(initialCard?.tags ?? [])
  const draft = useRef<Draft>({
    title: initialCard?.title ?? '',
    tags: initialCard?.tags ?? [],
    memo: initialCard?.memo ?? emptyMemo(),
  })
  const id = useRef(initialCard?.id ?? null)
  const version = useRef(initialCard?.version ?? 0)
  const savedTitle = useRef(initialCard?.title ?? null)
  const [hasCard, setHasCard] = useState(initialCard !== null)
  const stillOnThisScreen = useRef(true)
  useEffect(() => {
    stillOnThisScreen.current = true
    return () => {
      stillOnThisScreen.current = false
    }
  }, [])

  function received(saved: Card) {
    version.current = saved.version
    savedTitle.current = saved.title
    queryClient.setQueryData(cardQuery(saved.id).queryKey, saved)
    void queryClient.invalidateQueries({ queryKey: [...cardsKey, 'list'] })
  }

  async function store(value: Draft, keepalive: boolean): Promise<Card | null> {
    const blankTitle = value.title.trim() === ''
    if (id.current === null) {
      if (blankTitle && isMemoEmpty(value.memo)) return null
      const title = blankTitle ? deviceTimeTitle() : value.title
      if (blankTitle) fillBlankTitle(title)
      const created = await createCard({ title, tags: value.tags, memo: value.memo }, { keepalive })
      id.current = created.id
      setHasCard(true)
      if (stillOnThisScreen.current) onCreated?.(created.id)
      return created
    }
    const title = blankTitle ? (savedTitle.current ?? deviceTimeTitle()) : value.title
    return updateCard(
      id.current,
      { title, tags: value.tags, memo: value.memo, version: version.current },
      { keepalive },
    )
  }

  const autosave = useSavingAutosave<Draft, Card>((value, { keepalive }) => store(value, keepalive), received)

  const remove = useRemoveThenLeave({
    remove: () => deleteCard(id.current!),
    queryKey: () => cardQuery(id.current!).queryKey,
    listKey: [...cardsKey, 'list'],
    to: '/cards',
  })

  function fillBlankTitle(value: string) {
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

  function restoreSavedTitleIfBlank() {
    if (title.trim() === '' && savedTitle.current !== null) {
      draft.current = { ...draft.current, title: savedTitle.current }
      setTitle(savedTitle.current)
    }
  }

  const statusShownBeforeCreate = autosave.status === 'saving' || autosave.status === 'error'
  const status =
    autosave.status === 'idle' || (!hasCard && !statusShownBeforeCreate)
      ? null
      : t(`cardEdit.save.${autosave.status}`)

  return (
    <Page>
      <header className="flex items-center justify-between gap-2">
        <CardsLink />
        <div className="flex items-center gap-3">
          <SaveStatus status={autosave.status} text={status} />
          {hasCard && (
            <DeleteCard
              pending={remove.isPending}
              onConfirm={() => {
                autosave.discard()
                remove.mutate()
              }}
            />
          )}
        </div>
      </header>

      {remove.isError && (
        <p role="alert" className="text-sm text-destructive">
          {errorMessage(remove.error)}
        </p>
      )}

      <input
        aria-label={t('cardEdit.titleLabel')}
        placeholder={t('cardEdit.titlePlaceholder')}
        className="w-full bg-transparent text-xl font-bold outline-none placeholder:text-muted-foreground"
        value={title}
        onChange={(e) => changeTitle(e.target.value)}
        onBlur={restoreSavedTitleIfBlank}
      />
      <TagInput tags={tags} onChange={changeTags} />
      <MemoEditor
        initialContent={draft.current.memo}
        onChange={(memo) => change({ memo })}
        autoFocus={initialCard === null}
      />
      <ConflictDialog
        open={autosave.conflict !== null}
        onOverwrite={() => {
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
