import { useInfiniteQuery } from '@tanstack/react-query'
import { Link } from '@tanstack/react-router'
import { ArrowLeft, Plus } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { cardsQuery } from '@/api/cards'
import type { CardSummary } from '@/api/types/CardSummary'
import { Button } from '@/components/ui/button'
import { formatDateTime } from '@/lib/format'
import { NEW_CARD } from '@/routes/card-edit'

/**
 * 카드 목록: 영감 카드를 최근 만든 순으로 본다(50개씩, "더 보기"로 다음 쪽). 새 카드를 연다.
 * 검색창, 태그 거르기, 정렬(#18)은 header 아래에 두고 cardsQuery에 넘긴다.
 */
export function CardsPage() {
  const { t } = useTranslation()
  const cards = useInfiniteQuery(cardsQuery())
  const items = cards.data?.pages.flatMap((page) => page.cards) ?? []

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

      {cards.isError && (
        <p role="alert" className="text-sm text-destructive">
          {t('common.networkError')}
        </p>
      )}

      {cards.isSuccess && items.length === 0 && <p className="text-sm text-muted-foreground">{t('cards.empty')}</p>}

      {items.length > 0 && (
        <ul className="flex flex-col divide-y rounded-lg border">
          {items.map((card) => (
            <li key={card.id}>
              <CardItem card={card} />
            </li>
          ))}
        </ul>
      )}

      {cards.hasNextPage && (
        <Button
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

/** 카드 목록의 한 줄: 제목, 메모 앞부분, 태그, 만든 때. */
function CardItem({ card }: { card: CardSummary }) {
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
        <span>{t('cards.createdAt', { at: formatDateTime(card.created_at) })}</span>
      </span>
    </Link>
  )
}
