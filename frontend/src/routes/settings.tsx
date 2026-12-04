import { useMutation, useQueryClient } from '@tanstack/react-query'
import { Link, useNavigate } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
import { ApiError } from '@/api/client'
import { logOutEverywhere } from '@/api/session'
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

/** 설정. 지금은 모든 기기 로그아웃뿐이다. */
export function SettingsPage() {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const navigate = useNavigate()

  const logout = useMutation({
    mutationFn: logOutEverywhere,
    onSuccess: async () => {
      // 이 주인의 데이터를 화면에 남기지 않는다.
      queryClient.clear()
      await navigate({ to: '/login' })
    },
  })

  // 다른 기기가 로그아웃되지 않았을 수 있으니, 실패하면 이 화면에 남아 알린다.
  // 401(이미 로그아웃됨)은 router.tsx의 전역 처리기가 로그인 화면으로 보낸다.
  let message: string | null = null
  if (logout.error instanceof ApiError) {
    message = t(`error.${logout.error.code}`)
  } else if (logout.error) {
    message = t('common.networkError')
  }

  return (
    <main className="mx-auto flex min-h-dvh w-full max-w-2xl flex-col gap-6 p-6">
      <header className="flex flex-col gap-2">
        <Link to="/" className="text-sm text-muted-foreground hover:text-foreground">
          {t('settings.back')}
        </Link>
        <h1 className="text-xl font-semibold">{t('settings.title')}</h1>
      </header>

      <section className="flex flex-col gap-3">
        <h2 className="font-medium">{t('settings.devices')}</h2>
        <p className="text-sm break-keep text-muted-foreground">{t('settings.devicesHelp')}</p>
        <AlertDialog>
          <AlertDialogTrigger asChild>
            <Button variant="destructive" className="self-start" disabled={logout.isPending}>
              {t('settings.logOutEverywhere')}
            </Button>
          </AlertDialogTrigger>
          <AlertDialogContent>
            <AlertDialogHeader>
              <AlertDialogTitle>{t('settings.confirmTitle')}</AlertDialogTitle>
              <AlertDialogDescription className="break-keep">
                {t('settings.confirmBody')}
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>{t('settings.cancel')}</AlertDialogCancel>
              <AlertDialogAction variant="destructive" onClick={() => logout.mutate()}>
                {t('settings.confirm')}
              </AlertDialogAction>
            </AlertDialogFooter>
          </AlertDialogContent>
        </AlertDialog>
        {message && (
          <p role="alert" className="text-sm break-keep text-destructive">
            {message}
          </p>
        )}
        <p className="text-sm break-keep text-muted-foreground">{t('settings.passwordHelp')}</p>
      </section>
    </main>
  )
}
