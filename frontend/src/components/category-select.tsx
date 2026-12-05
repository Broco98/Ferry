import { useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { categoriesQuery, flattenCategories } from '@/api/categories'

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
  const cannotShowChosenCategoryYet = !categories.data

  return (
    <select
      aria-label={t('postEdit.category.label')}
      className="h-8 max-w-full self-start rounded-lg border border-input bg-transparent px-2 text-sm text-foreground outline-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:opacity-50"
      disabled={cannotShowChosenCategoryYet}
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
