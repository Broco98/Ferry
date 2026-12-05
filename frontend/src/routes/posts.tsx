import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { Link, useNavigate } from '@tanstack/react-router'
import { ArrowLeft, Plus } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { createPost, postQuery, postsQuery } from '@/api/posts'
import { Button } from '@/components/ui/button'
import { errorMessage } from '@/lib/error-message'
import { formatDateTime } from '@/lib/format'

/** 글 목록: 내 글을 최근 고친 순으로, 상태와 함께 본다. 새 글을 만든다. */
export function PostsPage() {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const navigate = useNavigate()
  const posts = useQuery(postsQuery())

  const create = useMutation({
    mutationFn: createPost,
    onSuccess: async (post) => {
      queryClient.setQueryData(postQuery(post.id).queryKey, post)
      await navigate({ to: '/posts/$postId', params: { postId: post.id } })
    },
  })

  return (
    <main className="mx-auto flex min-h-dvh w-full max-w-2xl flex-col gap-6 p-4 sm:p-6">
      <header className="flex items-center justify-between gap-4">
        <div className="flex items-center gap-2">
          <Button variant="ghost" size="icon-sm" asChild>
            <Link to="/" aria-label={t('app.name')}>
              <ArrowLeft />
            </Link>
          </Button>
          <h1 className="text-xl font-semibold">{t('posts.title')}</h1>
        </div>
        <Button onClick={() => create.mutate()} disabled={create.isPending}>
          <Plus data-icon="inline-start" />
          {create.isPending ? t('posts.creating') : t('posts.new')}
        </Button>
      </header>

      {create.isError && (
        <p role="alert" className="text-sm text-destructive">
          {errorMessage(create.error)}
        </p>
      )}

      {posts.isError && (
        <p role="alert" className="text-sm text-destructive">
          {errorMessage(posts.error)}
        </p>
      )}

      {posts.data && posts.data.posts.length === 0 && (
        <p className="text-sm text-muted-foreground">{t('posts.empty')}</p>
      )}

      {posts.data && posts.data.posts.length > 0 && (
        <ul className="flex flex-col divide-y rounded-lg border">
          {posts.data.posts.map((post) => (
            <li key={post.id}>
              <Link
                to="/posts/$postId"
                params={{ postId: post.id }}
                className="flex items-center justify-between gap-3 px-4 py-3 hover:bg-muted"
              >
                <div className="flex min-w-0 flex-col gap-0.5">
                  <span className={post.title ? 'truncate font-medium' : 'truncate font-medium text-muted-foreground'}>
                    {post.title || t('posts.untitled')}
                  </span>
                  <span className="text-xs text-muted-foreground">
                    {post.number !== null && <>{t('posts.number', { number: post.number })} · </>}
                    {t('posts.updatedAt', { at: formatDateTime(post.updated_at) })}
                  </span>
                </div>
                <div className="flex shrink-0 flex-col items-end gap-1">
                  <span className="rounded-md bg-secondary px-2 py-0.5 text-xs text-secondary-foreground">
                    {t(`posts.state.${post.state}`)}
                  </span>
                  {post.has_changes && (
                    <span className="rounded-md bg-amber-100 px-2 py-0.5 text-xs text-amber-900">
                      {t('posts.changed')}
                    </span>
                  )}
                </div>
              </Link>
            </li>
          ))}
        </ul>
      )}
    </main>
  )
}
