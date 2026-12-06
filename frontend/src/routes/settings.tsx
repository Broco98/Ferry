import { useMutation, useQueryClient } from '@tanstack/react-query'
import { Link, useNavigate } from '@tanstack/react-router'
import { useTranslation } from 'react-i18next'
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
import { errorMessage } from '@/lib/error-message'

export function SettingsPage() {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const navigate = useNavigate()

  const logout = useMutation({
    mutationFn: logOutEverywhere,
    onSuccess: async () => {
      queryClient.clear()
      await navigate({ to: '/login' })
    },
  })

  const message = logout.error ? errorMessage(logout.error) : null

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
