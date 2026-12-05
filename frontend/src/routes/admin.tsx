import { useMutation, useQueryClient, useSuspenseQuery } from '@tanstack/react-query'
import { Link, useNavigate } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { logOut, meQuery } from '@/api/session'
import { Button } from '@/components/ui/button'

/**
 * 관리 화면(`/admin/`). 로그인하면 여기로 온다. 블로그 이름과 블로그 소개, 영감 카드·글·카테고리·설정으로 가는 길,
 * 로그아웃이 있다. (독자가 보는 블로그의 홈과 다르다.)
 */
export function AdminPage() {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const navigate = useNavigate()
  const { data: me } = useSuspenseQuery(meQuery)

  const logout = useMutation({
    mutationFn: logOut,
    onSettled: async () => {
      // 이 주인의 데이터를 화면에 남기지 않는다.
      queryClient.clear()
      await navigate({ to: '/login' })
    },
  })

  return (
    <main className="mx-auto flex min-h-dvh w-full max-w-2xl flex-col gap-6 p-6">
      <header className="flex items-start justify-between gap-4">
        <div className="flex flex-col gap-1">
          <h1 className="text-xl font-semibold">{me.blog_name}</h1>
          {me.blog_description && (
            <p className="text-sm text-muted-foreground">{me.blog_description}</p>
          )}
        </div>
        <div className="flex gap-2">
          <Button variant="ghost" asChild>
            <Link to="/settings">{t('admin.settings')}</Link>
          </Button>
          <Button variant="outline" onClick={() => logout.mutate()} disabled={logout.isPending}>
            {t('admin.logout')}
          </Button>
        </div>
      </header>
      <nav className="flex flex-col gap-2">
        <Button variant="outline" size="lg" className="justify-start" asChild>
          <Link to="/cards">{t('admin.cards')}</Link>
        </Button>
        <Button variant="outline" size="lg" className="justify-start" asChild>
          <Link to="/posts">{t('admin.posts')}</Link>
        </Button>
        <Button variant="outline" size="lg" className="justify-start" asChild>
          <Link to="/categories">{t('admin.categories')}</Link>
        </Button>
      </nav>
    </main>
  )
}
