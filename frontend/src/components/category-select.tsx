import { useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { categoriesQuery, flattenCategories } from '@/api/categories'

/**
 * 글의 카테고리 고르기. 하위 카테고리는 "개발 / Rust"처럼 상위 카테고리 이름과 함께 보인다.
 * 쓰는 동안에는 비워 둘 수 있다("카테고리 없음" = null).
 */
export function CategorySelect({
  value,
  onChange,
}: {
  value: string | null
  onChange: (categoryId: string | null) => void
}) {
  const { t } = useTranslation()
  const categories = useQuery(categoriesQuery)
  const options = categories.data ? flattenCategories(categories.data.categories) : []

  return (
    <select
      aria-label={t('postEdit.category.label')}
      className="h-8 max-w-full self-start rounded-lg border border-input bg-transparent px-2 text-sm text-foreground outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:opacity-50"
      // 목록을 받기 전에는 고른 카테고리를 보일 수 없으므로 막아 둔다.
      disabled={!categories.data}
      value={value ?? ''}
      onChange={(e) => onChange(e.target.value === '' ? null : e.target.value)}
    >
      <option value="">{t('postEdit.category.none')}</option>
      {options.map(({ category, path }) => (
        <option key={category.id} value={category.id}>
          {path.join(' / ')}
        </option>
      ))}
    </select>
  )
}
