import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { Link } from '@tanstack/react-router'
import { ArrowLeft, Pencil, Plus, Trash2 } from 'lucide-react'
import { useState, type FormEvent } from 'react'
import { useTranslation } from 'react-i18next'
import {
  MAX_CATEGORY_DEPTH,
  categoriesKey,
  categoriesQuery,
  createCategory,
  deleteCategory,
  renameCategory,
} from '@/api/categories'
import { ApiError } from '@/api/client'
import type { CategoryTreeNode } from '@/api/types/CategoryTreeNode'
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
import { Input } from '@/components/ui/input'

/** 카테고리 관리: 트리를 보고, 만들고, 이름을 바꾸고, 확인을 거쳐 지운다. */
export function CategoriesPage() {
  const { t } = useTranslation()
  const categories = useQuery(categoriesQuery)

  return (
    <main className="mx-auto flex min-h-dvh w-full max-w-2xl flex-col gap-6 p-4 sm:p-6">
      <header className="flex flex-col gap-2">
        <div className="flex items-center gap-2">
          <Button variant="ghost" size="icon-sm" asChild>
            <Link to="/" aria-label={t('app.name')}>
              <ArrowLeft />
            </Link>
          </Button>
          <h1 className="text-xl font-semibold">{t('categories.title')}</h1>
        </div>
        <p className="text-sm break-keep text-muted-foreground">{t('categories.help')}</p>
      </header>

      <NameForm
        label={t('categories.newLabel')}
        submitLabel={t('categories.create')}
        submit={(name) => createCategory(name)}
      />

      {categories.isError && (
        <p role="alert" className="text-sm text-destructive">
          {t('common.networkError')}
        </p>
      )}
      {categories.data && categories.data.categories.length === 0 && (
        <p className="text-sm text-muted-foreground">{t('categories.empty')}</p>
      )}
      {categories.data && categories.data.categories.length > 0 && (
        <ul aria-label={t('categories.title')} className="flex flex-col rounded-lg border px-3 py-2">
          {categories.data.categories.map((node) => (
            <CategoryItem key={node.id} node={node} depth={1} />
          ))}
        </ul>
      )}
    </main>
  )
}

/** 트리의 카테고리 하나. 하위 카테고리 만들기, 이름 바꾸기, 지우기 단추를 가진다. */
function CategoryItem({ node, depth }: { node: CategoryTreeNode; depth: number }) {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const [editing, setEditing] = useState<'rename' | 'child' | null>(null)
  const name = { name: node.name }

  const remove = useMutation({
    mutationFn: () => deleteCategory(node.id),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: categoriesKey }),
  })

  return (
    <li className="flex flex-col">
      {editing === 'rename' ? (
        <NameForm
          label={t('categories.renameLabel', name)}
          initial={node.name}
          submitLabel={t('categories.save')}
          submit={(newName) => renameCategory(node.id, newName)}
          close={() => setEditing(null)}
        />
      ) : (
        <div className="flex min-h-9 items-center gap-1">
          <span className="min-w-0 flex-1 truncate">{node.name}</span>
          {depth < MAX_CATEGORY_DEPTH && (
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={t('categories.addChild', name)}
              onClick={() => setEditing('child')}
            >
              <Plus />
            </Button>
          )}
          <Button
            variant="ghost"
            size="icon-sm"
            aria-label={t('categories.rename', name)}
            onClick={() => setEditing('rename')}
          >
            <Pencil />
          </Button>
          <AlertDialog>
            <AlertDialogTrigger asChild>
              <Button
                variant="ghost"
                size="icon-sm"
                aria-label={t('categories.delete.button', name)}
                disabled={remove.isPending}
              >
                <Trash2 />
              </Button>
            </AlertDialogTrigger>
            <AlertDialogContent>
              <AlertDialogHeader>
                <AlertDialogTitle>{t('categories.delete.title', name)}</AlertDialogTitle>
                <AlertDialogDescription className="break-keep">
                  {t('categories.delete.description')}
                </AlertDialogDescription>
              </AlertDialogHeader>
              <AlertDialogFooter>
                <AlertDialogCancel>{t('categories.delete.cancel')}</AlertDialogCancel>
                <AlertDialogAction variant="destructive" onClick={() => remove.mutate()}>
                  {t('categories.delete.confirm')}
                </AlertDialogAction>
              </AlertDialogFooter>
            </AlertDialogContent>
          </AlertDialog>
        </div>
      )}

      {remove.isError && (
        <p role="alert" className="pb-1 text-sm break-keep text-destructive">
          {errorMessage(remove.error, t)}
        </p>
      )}

      {(node.children.length > 0 || editing === 'child') && (
        <ul className="ml-2 flex flex-col border-l pl-3">
          {node.children.map((child) => (
            <CategoryItem key={child.id} node={child} depth={depth + 1} />
          ))}
          {editing === 'child' && (
            <li className="py-1">
              <NameForm
                label={t('categories.childLabel', name)}
                submitLabel={t('categories.create')}
                submit={(childName) => createCategory(childName, node.id)}
                close={() => setEditing(null)}
              />
            </li>
          )}
        </ul>
      )}
    </li>
  )
}

/**
 * 이름 하나를 받는 칸. 맨 위 카테고리 만들기, 하위 카테고리 만들기, 이름 바꾸기가 같이 쓴다.
 * 저장하면 트리를 다시 받는다. `close`가 있으면 저장하거나 취소할 때 부르고, 없으면 칸을 비운다.
 */
function NameForm({
  label,
  initial = '',
  submitLabel,
  submit,
  close,
}: {
  label: string
  initial?: string
  submitLabel: string
  submit: (name: string) => Promise<unknown>
  close?: () => void
}) {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const [name, setName] = useState(initial)

  const save = useMutation({
    mutationFn: submit,
    onSuccess: async () => {
      await queryClient.invalidateQueries({ queryKey: categoriesKey })
      if (close) close()
      else setName('')
    },
  })

  function onSubmit(e: FormEvent) {
    e.preventDefault()
    if (name.trim() === '' || save.isPending) return
    save.mutate(name)
  }

  return (
    <form onSubmit={onSubmit} className="flex flex-col gap-1 py-1">
      <div className="flex items-center gap-2">
        <Input
          aria-label={label}
          placeholder={label}
          value={name}
          autoFocus={close !== undefined}
          onChange={(e) => {
            setName(e.target.value)
            save.reset()
          }}
          onKeyDown={(e) => {
            if (e.key === 'Escape' && close) close()
          }}
        />
        <Button type="submit" disabled={name.trim() === '' || save.isPending}>
          {submitLabel}
        </Button>
        {close && (
          <Button type="button" variant="ghost" onClick={close}>
            {t('categories.cancel')}
          </Button>
        )}
      </div>
      {save.isError && (
        <p role="alert" className="text-sm break-keep text-destructive">
          {errorMessage(save.error, t)}
        </p>
      )}
    </form>
  )
}

/** 카테고리 API 오류의 문구. 이름은 비우지 못하게 막으므로, validation은 이름이 겹친 것이다. */
function errorMessage(error: Error, t: ReturnType<typeof useTranslation>['t']): string {
  if (!(error instanceof ApiError)) return t('common.networkError')
  if (error.code === 'validation') return t('categories.nameTaken')
  return t(`error.${error.code}`)
}
