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

const SEARCH_DELAY_MS = 300

export function cardsSearch(search: Record<string, unknown>): CardFilter {
  const q = typeof search.q === 'string' && search.q !== '' ? search.q : undefined
  const tags = Array.isArray(search.tags)
    ? search.tags.filter((tag): tag is string => typeof tag === 'string')
    : []
  const sort = SORTS.find((sort) => sort === search.sort)
  return { q, tags: tags.length > 0 ? tags : undefined, sort }
}

const route = getRouteApi('/owner/cards')

export function CardsPage() {
  const { t } = useTranslation()
  const search = route.useSearch()
  const navigate = route.useNavigate()
  const filter: CardFilter = { q: search.q, tags: search.tags, sort: search.sort }
  const cards = useInfiniteQuery(cardsQuery(filter))
  const items = cards.data?.pages.flatMap((page) => page.cards) ?? []
  const filtered = filter.q !== undefined || filter.tags !== undefined

  function replaceFilterWithoutHistory(next: Partial<CardFilter>) {
    void navigate({ search: (prev) => ({ ...prev, ...next }), replace: true })
  }

  const [searchText, setSearchText] = useState(search.q ?? '')
  useEffect(() => {
    const q = searchText.trim() || undefined
    if (q === search.q) return
    const timer = setTimeout(
      () => void navigate({ search: (prev) => ({ ...prev, q }), replace: true }),
      SEARCH_DELAY_MS,
    )
    return () => clearTimeout(timer)
  }, [searchText, search.q, navigate])

  function toggleTag(tag: string) {
    const tags = search.tags ?? []
    const next = tags.includes(tag) ? tags.filter((other) => other !== tag) : [...tags, tag]
    replaceFilterWithoutHistory({ tags: next.length > 0 ? next : undefined })
  }

  const moreButton = useRef<HTMLButtonElement>(null)
  const { hasNextPage, isFetchingNextPage, fetchNextPage } = cards
  useEffect(() => {
    const button = moreButton.current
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
            value={searchText}
            onChange={(e) => setSearchText(e.target.value)}
          />
          <select
            aria-label={t('cards.sort.label')}
            className="h-8 rounded-lg border border-input bg-transparent px-2 text-sm outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 dark:bg-input/30"
            value={search.sort ?? 'created_desc'}
            onChange={(e) => {
              const sort = e.target.value as CardSort
              replaceFilterWithoutHistory({ sort: sort === 'created_desc' ? undefined : sort })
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
          ref={moreButton}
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

function TagFilter({ selected, onToggle }: { selected: string[]; onToggle: (tag: string) => void }) {
  const { t } = useTranslation()
  const tags = useQuery(tagsQuery()).data ?? []
  const selectedButOnNoCard = selected.filter((tag) => !tags.includes(tag))
  const shown = [...selectedButOnNoCard, ...tags]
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
