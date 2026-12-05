import { useInfiniteQuery, useQuery } from '@tanstack/react-query'
import { Link, getRouteApi } from '@tanstack/react-router'
import { ArrowLeft, Plus } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { cardsQuery, tagsQuery, type CardFilter } from '@/api/cards'
import type { CardSort } from '@/api/types/CardSort'
import type { CardSummary } from '@/api/types/CardSummary'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { errorMessage } from '@/lib/error-message'
import { formatDateTime } from '@/lib/format'
import { NEW_CARD } from '@/routes/card-edit'

const SORTS: CardSort[] = ['created_desc', 'updated_desc', 'created_asc']

/** 검색창에 치다 멈추면 이만큼 뒤에 찾는다(ms). */
const SEARCH_DELAY = 300

/**
 * 카드 목록 주소의 search(`?q=&tags=&sort=`). 고른 것을 주소에 두어, 카드를 열었다가 뒤로 와도 그대로다.
 * router.tsx의 cardsRoute가 validateSearch로 쓴다. 읽지 못하는 값은 버린다.
 */
export function cardsSearch(search: Record<string, unknown>): CardFilter {
  const q = typeof search.q === 'string' && search.q !== '' ? search.q : undefined
  const tags = Array.isArray(search.tags)
    ? search.tags.filter((tag): tag is string => typeof tag === 'string')
    : []
  const sort = SORTS.find((sort) => sort === search.sort)
  return { q, tags: tags.length > 0 ? tags : undefined, sort }
}

const route = getRouteApi('/owner/cards')

/**
 * 카드 목록: 영감 카드를 찾고(검색창), 태그로 거르고(여러 개 고르면 모두 가진 카드), 정렬을 바꾼다.
 * 50개씩 받고, 끝까지 스크롤하면 다음 쪽을 받는다. 새 카드를 연다.
 */
export function CardsPage() {
  const { t } = useTranslation()
  const search = route.useSearch()
  const navigate = route.useNavigate()
  const filter: CardFilter = { q: search.q, tags: search.tags, sort: search.sort }
  const cards = useInfiniteQuery(cardsQuery(filter))
  const items = cards.data?.pages.flatMap((page) => page.cards) ?? []
  const filtered = filter.q !== undefined || filter.tags !== undefined

  // 고를 때마다 방문 기록을 쌓지 않는다(뒤로 가기는 카드 목록 앞 화면으로).
  function change(next: Partial<CardFilter>) {
    void navigate({ search: (prev) => ({ ...prev, ...next }), replace: true })
  }

  // 검색창: 치는 대로 보이고, 멈추면 찾는다.
  const [text, setText] = useState(search.q ?? '')
  useEffect(() => {
    const q = text.trim() || undefined
    if (q === search.q) return
    const timer = setTimeout(
      () => void navigate({ search: (prev) => ({ ...prev, q }), replace: true }),
      SEARCH_DELAY,
    )
    return () => clearTimeout(timer)
  }, [text, search.q, navigate])

  function toggleTag(tag: string) {
    const tags = search.tags ?? []
    const next = tags.includes(tag) ? tags.filter((other) => other !== tag) : [...tags, tag]
    change({ tags: next.length > 0 ? next : undefined })
  }

  // "더 보기" 단추가 화면에 들어오면(끝까지 스크롤하면) 다음 쪽을 받는다. 단추는 눌러도 된다.
  const more = useRef<HTMLButtonElement>(null)
  const { hasNextPage, isFetchingNextPage, fetchNextPage } = cards
  useEffect(() => {
    const button = more.current
    if (!button || !hasNextPage || isFetchingNextPage) return
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) void fetchNextPage()
      },
      { rootMargin: '0px 0px 400px 0px' },
    )
    observer.observe(button)
    return () => observer.disconnect()
  }, [hasNextPage, isFetchingNextPage, fetchNextPage])

  return (
    <main className="mx-auto flex min-h-dvh w-full max-w-2xl flex-col gap-4 p-4 sm:p-6">
      <header className="flex items-center justify-between gap-4">
        <div className="flex items-center gap-2">
          <Button variant="ghost" size="icon-sm" asChild>
            <Link to="/" aria-label={t('app.name')}>
              <ArrowLeft />
            </Link>
          </Button>
          <h1 className="text-xl font-semibold">{t('cards.title')}</h1>
        </div>
        <Button asChild>
          <Link to="/cards/$cardId" params={{ cardId: NEW_CARD }}>
            <Plus data-icon="inline-start" />
            {t('cards.new')}
          </Link>
        </Button>
      </header>

      <div className="flex flex-col gap-2">
        <div className="flex gap-2">
          <Input
            type="search"
            aria-label={t('cards.search.label')}
            placeholder={t('cards.search.placeholder')}
            enterKeyHint="search"
            className="flex-1"
            value={text}
            onChange={(e) => setText(e.target.value)}
          />
          <select
            aria-label={t('cards.sort.label')}
            className="h-8 rounded-lg border border-input bg-transparent px-2 text-sm outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 dark:bg-input/30"
            value={search.sort ?? 'created_desc'}
            onChange={(e) => {
              const sort = e.target.value as CardSort
              change({ sort: sort === 'created_desc' ? undefined : sort })
            }}
          >
            {SORTS.map((sort) => (
              <option key={sort} value={sort}>
                {t(`cards.sort.${sort}`)}
              </option>
            ))}
          </select>
        </div>
        <TagFilter selected={search.tags ?? []} onToggle={toggleTag} />
      </div>

      {cards.isError && (
        <p role="alert" className="text-sm text-destructive">
          {errorMessage(cards.error)}
        </p>
      )}

      {cards.isSuccess && items.length === 0 && (
        <p className="text-sm text-muted-foreground">{filtered ? t('cards.noMatch') : t('cards.empty')}</p>
      )}

      {items.length > 0 && (
        <ul className="flex flex-col divide-y rounded-lg border">
          {items.map((card) => (
            <li key={card.id}>
              <CardItem card={card} sort={search.sort ?? 'created_desc'} />
            </li>
          ))}
        </ul>
      )}

      {cards.hasNextPage && (
        <Button
          ref={more}
          variant="outline"
          className="self-center"
          onClick={() => void cards.fetchNextPage()}
          disabled={cards.isFetchingNextPage}
        >
          {cards.isFetchingNextPage ? t('cards.loadingMore') : t('cards.more')}
        </Button>
      )}
    </main>
  )
}

/** 태그로 거르기: 전에 쓴 태그를 눌러 고르고 다시 눌러 뺀다. 고른 태그를 모두 가진 카드만 보인다. */
function TagFilter({ selected, onToggle }: { selected: string[]; onToggle: (tag: string) => void }) {
  const { t } = useTranslation()
  const tags = useQuery(tagsQuery()).data ?? []
  // 고른 태그가 어느 카드에도 없게 되었어도 뺄 수 있게 보인다.
  const shown = [...selected.filter((tag) => !tags.includes(tag)), ...tags]
  if (shown.length === 0) return null

  return (
    <div role="group" aria-label={t('cards.tagFilter')} className="flex flex-wrap gap-1.5">
      {shown.map((tag) => {
        const pressed = selected.includes(tag)
        return (
          <Button
            key={tag}
            size="xs"
            variant={pressed ? 'default' : 'outline'}
            aria-pressed={pressed}
            onClick={() => onToggle(tag)}
          >
            {tag}
          </Button>
        )
      })}
    </div>
  )
}

/** 카드 목록의 한 줄: 제목, 메모 앞부분, 태그, 만든 때(최근 고친 순이면 고친 때). */
function CardItem({ card, sort }: { card: CardSummary; sort: CardSort }) {
  const { t } = useTranslation()
  return (
    <Link to="/cards/$cardId" params={{ cardId: card.id }} className="flex flex-col gap-1 px-4 py-3 hover:bg-muted">
      <span className="truncate font-medium">{card.title}</span>
      {card.memo_preview && (
        <span className="line-clamp-2 text-sm break-keep whitespace-pre-line text-muted-foreground">
          {card.memo_preview}
        </span>
      )}
      <span className="flex flex-wrap items-center gap-1.5 text-xs text-muted-foreground">
        {card.tags.map((tag) => (
          <span key={tag} className="rounded-md bg-secondary px-1.5 py-0.5 text-secondary-foreground">
            {tag}
          </span>
        ))}
        <span>
          {sort === 'updated_desc'
            ? t('cards.updatedAt', { at: formatDateTime(card.updated_at) })
            : t('cards.createdAt', { at: formatDateTime(card.created_at) })}
        </span>
      </span>
    </Link>
  )
}
