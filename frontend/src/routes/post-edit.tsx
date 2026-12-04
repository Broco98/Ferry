import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { Link, getRouteApi, useNavigate } from '@tanstack/react-router'
import type { JSONContent } from '@tiptap/core'
import { ArrowLeft, Trash2 } from 'lucide-react'
import { useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { ApiError } from '@/api/client'
import { deletePost, postQuery, postsKey, updatePost } from '@/api/posts'
import type { Post } from '@/api/types/Post'
import { CategorySelect } from '@/components/category-select'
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
import { PostEditor } from '@/editor/PostEditor'
import { useAutosave } from '@/hooks/use-autosave'

const route = getRouteApi('/owner/posts/$postId')

/** 글쓰기 화면: 제목과 본문을 쓰면 저절로 저장된다. */
export function PostEditPage() {
  const { t } = useTranslation()
  const { postId } = route.useParams()
  // 늘 서버에서 새로 받아서 연다. 다른 기기나 전에 연 화면이 저장한 것을 놓치지 않으려는 것이다.
  const post = useQuery({ ...postQuery(postId), refetchOnMount: 'always', refetchOnWindowFocus: false })

  if (post.isError) {
    const notFound = post.error instanceof ApiError && post.error.code === 'not_found'
    return (
      <main className="mx-auto flex min-h-dvh w-full max-w-3xl flex-col gap-4 p-4 sm:p-6">
        <BackLink />
        <p role="alert" className="text-sm text-destructive">
          {notFound ? t('postEdit.notFound') : t('common.networkError')}
        </p>
      </main>
    )
  }
  if (!post.isFetchedAfterMount || !post.data) return null
  return <PostForm key={post.data.id} post={post.data} />
}

function BackLink() {
  const { t } = useTranslation()
  return (
    <Button variant="ghost" size="sm" className="self-start" asChild>
      <Link to="/posts">
        <ArrowLeft data-icon="inline-start" />
        {t('postEdit.back')}
      </Link>
    </Button>
  )
}

interface Draft {
  title: string
  body: JSONContent
  categoryId: string | null
}

/** 연 글 하나를 고친다. `post`는 처음 값으로만 쓴다(그 뒤로는 이 화면의 내용이 원본이다). */
function PostForm({ post }: { post: Post }) {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const navigate = useNavigate()
  const [title, setTitle] = useState(post.title)
  const [categoryId, setCategoryId] = useState(post.category_id)
  const draft = useRef<Draft>({ title: post.title, body: post.body as JSONContent, categoryId: post.category_id })
  // 마지막으로 받은 version. 저장할 때마다 응답의 새 값으로 바꾼다.
  const version = useRef(post.version)

  const save = useMutation({
    mutationFn: ({ value, keepalive }: { value: Draft; keepalive: boolean }) =>
      updatePost(
        post.id,
        { title: value.title, body: value.body, category_id: value.categoryId, version: version.current },
        { keepalive },
      ),
    onSuccess: (saved) => {
      version.current = saved.version
      queryClient.setQueryData(postQuery(post.id).queryKey, saved)
      void queryClient.invalidateQueries({ queryKey: [...postsKey, 'list'] })
    },
  })
  const autosave = useAutosave<Draft>({
    save: async (value, { keepalive }) => {
      await save.mutateAsync({ value, keepalive })
    },
  })

  const remove = useMutation({
    mutationFn: () => deletePost(post.id),
    onSuccess: async () => {
      queryClient.removeQueries({ queryKey: postQuery(post.id).queryKey })
      await queryClient.invalidateQueries({ queryKey: [...postsKey, 'list'] })
      await navigate({ to: '/posts' })
    },
  })

  function changeTitle(value: string) {
    setTitle(value)
    draft.current = { ...draft.current, title: value }
    autosave.change(draft.current)
  }

  function changeCategory(id: string | null) {
    setCategoryId(id)
    draft.current = { ...draft.current, categoryId: id }
    autosave.change(draft.current)
  }

  function changeBody(body: JSONContent) {
    draft.current = { ...draft.current, body }
    autosave.change(draft.current)
  }

  const status = autosave.status === 'idle' ? null : t(`postEdit.save.${autosave.status}`)

  return (
    <main className="mx-auto flex min-h-dvh w-full max-w-3xl flex-col gap-4 p-4 sm:p-6">
      <header className="flex items-center justify-between gap-2">
        <BackLink />
        <div className="flex items-center gap-3">
          <span
            role="status"
            className={autosave.status === 'error' ? 'text-sm text-destructive' : 'text-sm text-muted-foreground'}
          >
            {status}
          </span>
          <span className="rounded-md bg-secondary px-2 py-0.5 text-xs text-secondary-foreground">
            {t(`posts.state.${post.state}`)}
          </span>
          {post.state !== 'public' && (
            <AlertDialog>
              <AlertDialogTrigger asChild>
                <Button variant="ghost" size="sm" disabled={remove.isPending}>
                  <Trash2 data-icon="inline-start" />
                  {t('postEdit.delete.button')}
                </Button>
              </AlertDialogTrigger>
              <AlertDialogContent>
                <AlertDialogHeader>
                  <AlertDialogTitle>{t('postEdit.delete.title')}</AlertDialogTitle>
                  <AlertDialogDescription>{t('postEdit.delete.description')}</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                  <AlertDialogCancel>{t('postEdit.delete.cancel')}</AlertDialogCancel>
                  <AlertDialogAction
                    variant="destructive"
                    onClick={() => {
                      // 지울 글을 저장하지 않는다.
                      autosave.discard()
                      remove.mutate()
                    }}
                  >
                    {t('postEdit.delete.confirm')}
                  </AlertDialogAction>
                </AlertDialogFooter>
              </AlertDialogContent>
            </AlertDialog>
          )}
        </div>
      </header>

      {remove.isError && (
        <p role="alert" className="text-sm text-destructive">
          {remove.error instanceof ApiError ? t(`error.${remove.error.code}`) : t('common.networkError')}
        </p>
      )}

      <input
        aria-label={t('postEdit.titleLabel')}
        placeholder={t('postEdit.titlePlaceholder')}
        className="w-full bg-transparent text-2xl font-bold outline-none placeholder:text-muted-foreground"
        value={title}
        onChange={(e) => changeTitle(e.target.value)}
      />
      <CategorySelect value={categoryId} onChange={changeCategory} />
      <PostEditor initialContent={draft.current.body} onChange={changeBody} />
    </main>
  )
}
