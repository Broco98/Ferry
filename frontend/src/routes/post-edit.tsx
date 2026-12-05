import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { getRouteApi } from '@tanstack/react-router'
import type { JSONContent } from '@tiptap/core'
import { EyeOff, Send, Trash2 } from 'lucide-react'
import { useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { categoriesQuery, flattenCategories } from '@/api/categories'
import { versionConflict } from '@/api/client'
import { deletePost, postAddress, postQuery, postsKey, publishPost, unpublishPost, updatePost } from '@/api/posts'
import type { Post } from '@/api/types/Post'
import type { PostState } from '@/api/types/PostState'
import { CategorySelect } from '@/components/category-select'
import { ConflictDialog } from '@/components/conflict-dialog'
import { BackLink, SaveStatus, useReload, useRemoveThenLeave, useSavingAutosave } from '@/components/edit-page'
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
import { errorMessage } from '@/lib/error-message'

const route = getRouteApi('/owner/posts/$postId')

const alwaysRefetchOnOpen = { refetchOnMount: 'always', refetchOnWindowFocus: false } as const

export function PostEditPage() {
  const { t } = useTranslation()
  const { postId } = route.useParams()
  const post = useQuery({ ...postQuery(postId), ...alwaysRefetchOnOpen })

  if (post.isError) {
    return (
      <main className="mx-auto flex min-h-dvh w-full max-w-3xl flex-col gap-4 p-4 sm:p-6">
        <PostsLink />
        <p role="alert" className="text-sm text-destructive">
          {errorMessage(post.error, { not_found: t('postEdit.notFound') })}
        </p>
      </main>
    )
  }
  if (!post.isFetchedAfterMount || !post.data) return null
  return <PostForm key={post.data.id} post={post.data} />
}

function PostsLink() {
  const { t } = useTranslation()
  return <BackLink to="/posts">{t('postEdit.back')}</BackLink>
}

interface Draft {
  title: string
  body: JSONContent
  categoryId: string | null
}

function PostForm({ post }: { post: Post }) {
  const reload = useReload(post)
  return <PostFields key={reload.key} initialPost={reload.value} onLoad={reload.load} />
}

function PostFields({
  initialPost,
  onLoad,
}: {
  initialPost: Post
  onLoad: (post: Post) => void
}) {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const [title, setTitle] = useState(initialPost.title)
  const [categoryId, setCategoryId] = useState(initialPost.category_id)
  const draft = useRef<Draft>({
    title: initialPost.title,
    body: initialPost.body as JSONContent,
    categoryId: initialPost.category_id,
  })
  const version = useRef(initialPost.version)
  const [serverPost, setServerPost] = useState(initialPost)

  function received(saved: Post) {
    version.current = saved.version
    setServerPost(saved)
    queryClient.setQueryData(postQuery(initialPost.id).queryKey, saved)
    void queryClient.invalidateQueries({ queryKey: [...postsKey, 'list'] })
  }

  const autosave = useSavingAutosave<Draft, Post>(
    (value, { keepalive }) =>
      updatePost(
        initialPost.id,
        { title: value.title, body: value.body, category_id: value.categoryId, version: version.current },
        { keepalive },
      ),
    received,
  )

  const [needCategory, setNeedCategory] = useState(false)
  const publish = useMutation({
    mutationFn: async () => {
      if (!(await autosave.flush())) throw new SaveBeforePublishFailed()
      return publishPost(initialPost.id, { version: version.current })
    },
    onSuccess: received,
    onError: (error) => {
      const theirs = versionConflict<Post>(error)
      if (theirs) autosave.reportConflict(theirs, draft.current)
    },
  })

  function startPublish() {
    unpublish.reset()
    if (draft.current.categoryId === null) {
      setNeedCategory(true)
      return
    }
    setNeedCategory(false)
    publish.mutate()
  }

  const unpublish = useMutation({
    mutationFn: async () => {
      await autosave.flush()
      return unpublishPost(initialPost.id)
    },
    onSuccess: received,
  })

  function startUnpublish() {
    publish.reset()
    setNeedCategory(false)
    unpublish.mutate()
  }

  const remove = useRemoveThenLeave({
    remove: () => deletePost(initialPost.id),
    queryKey: () => postQuery(initialPost.id).queryKey,
    listKey: [...postsKey, 'list'],
    to: '/posts',
  })

  function changeTitle(value: string) {
    setTitle(value)
    draft.current = { ...draft.current, title: value }
    autosave.change(draft.current)
  }

  function changeCategory(id: string | null) {
    setCategoryId(id)
    if (id !== null) setNeedCategory(false)
    draft.current = { ...draft.current, categoryId: id }
    autosave.change(draft.current)
  }

  function changeBody(body: JSONContent) {
    draft.current = { ...draft.current, body }
    autosave.change(draft.current)
  }

  async function overwrite(theirs: Post) {
    publish.reset()
    received(theirs)
    const mine = draft.current.categoryId
    const myCategoryWasDeletedElsewhere =
      mine !== null && mine !== theirs.category_id && (await isDeletedCategory(mine))
    if (myCategoryWasDeletedElsewhere) {
      changeCategory(theirs.category_id)
    }
    await autosave.overwrite()
  }

  async function isDeletedCategory(id: string): Promise<boolean> {
    try {
      const tree = await queryClient.fetchQuery({ ...categoriesQuery, staleTime: 0 })
      return !flattenCategories(tree.categories).some(({ category }) => category.id === id)
    } catch {
      return false
    }
  }

  function load(theirs: Post) {
    autosave.takeTheirs()
    received(theirs)
    onLoad(theirs)
  }

  const status = autosave.status === 'idle' ? null : t(`postEdit.save.${autosave.status}`)
  const publishProblem = needCategory
    ? t('postEdit.publish.needCategory')
    : !publish.isError
      ? null
      : publish.error instanceof SaveBeforePublishFailed
        ? t('postEdit.publish.saveFailed')
        : errorMessage(publish.error)
  const unpublishProblem = unpublish.isError ? errorMessage(unpublish.error) : null

  return (
    <main className="mx-auto flex min-h-dvh w-full max-w-3xl flex-col gap-4 p-4 sm:p-6">
      <header className="flex items-center justify-between gap-2">
        <PostsLink />
        <div className="flex items-center gap-3">
          <SaveStatus status={autosave.status} text={status} />
          <span className="rounded-md bg-secondary px-2 py-0.5 text-xs text-secondary-foreground">
            {t(`posts.state.${serverPost.state}`)}
          </span>
          <DeletePost
            state={serverPost.state}
            pending={remove.isPending}
            onConfirm={() => {
              autosave.discard()
              remove.mutate()
            }}
          />
        </div>
      </header>

      {remove.isError && (
        <p role="alert" className="text-sm text-destructive">
          {errorMessage(remove.error)}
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
      <PublishBar
        post={serverPost}
        publishingOrUnpublishing={publish.isPending || unpublish.isPending}
        unpublishing={unpublish.isPending}
        error={publishProblem ?? unpublishProblem}
        onPublish={startPublish}
        onUnpublish={startUnpublish}
      />
      <PostEditor initialContent={draft.current.body} onChange={changeBody} />
      <ConflictDialog
        open={autosave.conflict !== null}
        onOverwrite={() => {
          if (autosave.conflict) void overwrite(autosave.conflict)
        }}
        onLoad={() => {
          if (autosave.conflict) load(autosave.conflict)
        }}
      />
    </main>
  )
}

class SaveBeforePublishFailed extends Error {}

function PublishBar({
  post,
  publishingOrUnpublishing,
  unpublishing,
  error,
  onPublish,
  onUnpublish,
}: {
  post: Post
  publishingOrUnpublishing: boolean
  unpublishing: boolean
  error: string | null
  onPublish: () => void
  onUnpublish: () => void
}) {
  const { t } = useTranslation()
  const isPublic = post.state === 'public'
  const everPublished = post.number !== null
  const label =
    publishingOrUnpublishing && !unpublishing
      ? t('postEdit.publish.publishing')
      : everPublished
        ? t('postEdit.publish.republish')
        : t('postEdit.publish.button')

  return (
    <section className="flex flex-col gap-2">
      <div className="flex flex-wrap items-center gap-3">
        <Button size="sm" onClick={onPublish} disabled={publishingOrUnpublishing}>
          <Send data-icon="inline-start" />
          {label}
        </Button>
        {isPublic && (
          <Button size="sm" variant="outline" onClick={onUnpublish} disabled={publishingOrUnpublishing}>
            <EyeOff data-icon="inline-start" />
            {unpublishing ? t('postEdit.publish.unpublishing') : t('postEdit.publish.unpublish')}
          </Button>
        )}
        {post.has_changes && (
          <span
            className="rounded-md bg-amber-100 px-2 py-0.5 text-xs text-amber-900"
            title={t('postEdit.publish.changedHelp')}
          >
            {t('postEdit.publish.changed')}
          </span>
        )}
        {isPublic && post.number !== null && <PostAddress number={post.number} />}
      </div>
      {post.has_changes && <p className="text-xs text-muted-foreground">{t('postEdit.publish.changedHelp')}</p>}
      {post.state === 'private' && (
        <p className="text-xs break-keep text-muted-foreground">{t('postEdit.publish.privateHelp')}</p>
      )}
      {error && (
        <p role="alert" className="text-sm text-destructive">
          {error}
        </p>
      )}
    </section>
  )
}

function PostAddress({ number }: { number: number }) {
  const { t } = useTranslation()
  const address = postAddress(number)
  return (
    <p className="flex min-w-0 items-center gap-1.5 text-sm">
      <span className="shrink-0 text-muted-foreground">{t('postEdit.publish.address')}</span>
      <a
        href={address}
        target="_blank"
        rel="noopener"
        className="truncate text-primary underline underline-offset-4"
      >
        {window.location.origin}
        {address}
      </a>
    </p>
  )
}

function DeletePost({ state, pending, onConfirm }: { state: PostState; pending: boolean; onConfirm: () => void }) {
  const { t } = useTranslation()
  const isPublic = state === 'public'
  return (
    <AlertDialog>
      <AlertDialogTrigger asChild>
        <Button variant="ghost" size="sm" disabled={pending}>
          <Trash2 data-icon="inline-start" />
          {t('postEdit.delete.button')}
        </Button>
      </AlertDialogTrigger>
      <AlertDialogContent>
        {isPublic ? (
          <>
            <AlertDialogHeader>
              <AlertDialogTitle>{t('postEdit.delete.publicTitle')}</AlertDialogTitle>
              <AlertDialogDescription className="break-keep">
                {t('postEdit.delete.publicDescription')}
              </AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>{t('postEdit.delete.close')}</AlertDialogCancel>
            </AlertDialogFooter>
          </>
        ) : (
          <>
            <AlertDialogHeader>
              <AlertDialogTitle>
                {state === 'private' ? t('postEdit.delete.privateTitle') : t('postEdit.delete.title')}
              </AlertDialogTitle>
              <AlertDialogDescription>{t('postEdit.delete.description')}</AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
              <AlertDialogCancel>{t('postEdit.delete.cancel')}</AlertDialogCancel>
              <AlertDialogAction variant="destructive" onClick={onConfirm}>
                {t('postEdit.delete.confirm')}
              </AlertDialogAction>
            </AlertDialogFooter>
          </>
        )}
      </AlertDialogContent>
    </AlertDialog>
  )
}
