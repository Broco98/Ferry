import { useMutation, useQueryClient, useSuspenseQuery } from '@tanstack/react-query'
import { Link, useNavigate } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { logOut, meQuery } from '@/api/session'
import { Button } from '@/components/ui/button'

/** 로그인한 뒤의 첫 화면. 지금은 블로그 이름과 로그아웃뿐이다. */
export function HomePage() {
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
            <Link to="/settings">{t('home.settings')}</Link>
          </Button>
          <Button variant="outline" onClick={() => logout.mutate()} disabled={logout.isPending}>
            {t('home.logout')}
          </Button>
        </div>
      </header>
      <nav className="flex flex-col gap-2">
        <Button variant="outline" size="lg" className="justify-start" asChild>
          <Link to="/cards">{t('home.cards')}</Link>
        </Button>
        <Button variant="outline" size="lg" className="justify-start" asChild>
          <Link to="/posts">{t('home.posts')}</Link>
        </Button>
        <Button variant="outline" size="lg" className="justify-start" asChild>
          <Link to="/categories">{t('home.categories')}</Link>
        </Button>
      </nav>
    </main>
  )
}
