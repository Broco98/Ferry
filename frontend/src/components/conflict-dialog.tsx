import { useTranslation } from 'react-i18next'
import {
  AlertDialog,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog'
import { Button } from '@/components/ui/button'

/**
 * 버전 충돌 창: 다른 기기가 먼저 고쳐서 이 기기의 저장을 멈췄을 때, 어느 쪽 내용을 남길지 고르게 한다.
 * 영감 카드와 글쓰기 화면이 같이 쓴다. 자동 저장 훅의 conflict와 함께 쓴다(hooks/use-autosave.ts).
 *
 * 닫기 단추가 없고 Esc나 바깥을 눌러도 닫히지 않는다. 둘 중 하나를 골라야 자동 저장이 다시 돈다.
 */
export function ConflictDialog({
  open,
  onOverwrite,
  onLoad,
}: {
  open: boolean
  /** 이 기기 내용으로 덮어쓰기 */
  onOverwrite: () => void
  /** 다른 기기 내용 불러오기 */
  onLoad: () => void
}) {
  const { t } = useTranslation()
  return (
    <AlertDialog open={open}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t('conflict.title')}</AlertDialogTitle>
          <AlertDialogDescription>{t('conflict.description')}</AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <Button variant="outline" onClick={onLoad}>
            {t('conflict.load')}
          </Button>
          <Button onClick={onOverwrite}>{t('conflict.overwrite')}</Button>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  )
}
