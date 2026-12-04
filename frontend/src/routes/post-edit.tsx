import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { Link, getRouteApi, useNavigate } from '@tanstack/react-router'
import type { JSONContent } from '@tiptap/core'
import { ArrowLeft, EyeOff, Send, Trash2 } from 'lucide-react'
import { useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { categoriesQuery, flattenCategories } from '@/api/categories'
import { ApiError, versionConflict } from '@/api/client'
import { deletePost, postAddress, postQuery, postsKey, publishPost, unpublishPost, updatePost } from '@/api/posts'
import type { Post } from '@/api/types/Post'
import type { PostState } from '@/api/types/PostState'
import { CategorySelect } from '@/components/category-select'
import { ConflictDialog } from '@/components/conflict-dialog'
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

/**
 * 연 글 하나를 고친다.
 *
 * 버전 충돌에서 "다른 기기 내용 불러오기"를 고르면 받은 글로 입력 칸을 새로 만든다(에디터는 처음 문서만 읽는다).
 */
function PostForm({ post }: { post: Post }) {
  const [loaded, setLoaded] = useState<{ post: Post; count: number } | null>(null)
  return (
    <PostFields
      key={loaded?.count ?? 0}
      post={loaded?.post ?? post}
      onLoad={(theirs) => setLoaded((prev) => ({ post: theirs, count: (prev?.count ?? 0) + 1 }))}
    />
  )
}

/** 글의 입력 칸과 발행 막대. `post`는 처음 값으로만 쓴다(그 뒤로는 이 화면의 내용이 원본이다). */
function PostFields({
  post,
  onLoad,
}: {
  post: Post
  /** 다른 기기 내용 불러오기: 이 글로 화면을 다시 만든다. */
  onLoad: (post: Post) => void
}) {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const navigate = useNavigate()
  const [title, setTitle] = useState(post.title)
  const [categoryId, setCategoryId] = useState(post.category_id)
  const draft = useRef<Draft>({ title: post.title, body: post.body as JSONContent, categoryId: post.category_id })
  // 마지막으로 받은 version. 저장할 때마다 응답의 새 값으로 바꾼다.
  const version = useRef(post.version)
  // 서버가 마지막으로 알려 준 글: 상태, 글 번호, 고친 내용. 저장하거나 발행할 때마다 바꾼다.
  const [current, setCurrent] = useState(post)

  function received(saved: Post) {
    version.current = saved.version
    setCurrent(saved)
    queryClient.setQueryData(postQuery(post.id).queryKey, saved)
    void queryClient.invalidateQueries({ queryKey: [...postsKey, 'list'] })
  }

  const save = useMutation({
    mutationFn: ({ value, keepalive }: { value: Draft; keepalive: boolean }) =>
      updatePost(
        post.id,
        { title: value.title, body: value.body, category_id: value.categoryId, version: version.current },
        { keepalive },
      ),
    onSuccess: received,
  })
  const autosave = useAutosave<Draft, Post>({
    save: async (value, { keepalive }) => {
      await save.mutateAsync({ value, keepalive })
    },
  })

  // 발행: 화면의 내용을 먼저 저장하고, 그 version으로 발행한다. 그래야 화면에 보이는 글이 발행본이 된다.
  const [needCategory, setNeedCategory] = useState(false)
  const publish = useMutation({
    mutationFn: async () => {
      if (!(await autosave.flush())) throw new SaveFailed()
      return publishPost(post.id, { version: version.current })
    },
    onSuccess: received,
    onError: (error) => {
      // 그 사이 다른 기기가 고쳤다(주인이 보는 것과 다른 글이다). 저장이 충돌한 것처럼 고르게 한다.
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

  // 비공개로 바꾸기: 저장 중인 응답이 나중에 와서 화면의 상태를 공개로 되돌리지 않게, 고친 내용을 먼저 저장한다.
  // 비공개로 바꾸는 데 내용은 필요 없으므로 저장에 실패해도 바꾼다(고친 내용은 자동 저장이 다시 보낸다).
  const unpublish = useMutation({
    mutationFn: async () => {
      await autosave.flush()
      return unpublishPost(post.id)
    },
    onSuccess: received,
  })

  function startUnpublish() {
    publish.reset()
    setNeedCategory(false)
    unpublish.mutate()
  }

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
    if (id !== null) setNeedCategory(false)
    draft.current = { ...draft.current, categoryId: id }
    autosave.change(draft.current)
  }

  function changeBody(body: JSONContent) {
    draft.current = { ...draft.current, body }
    autosave.change(draft.current)
  }

  /** 이 기기 내용으로 덮어쓰기: 서버의 지금 version으로 이 기기 내용을 다시 보낸다. */
  async function overwrite(theirs: Post) {
    publish.reset()
    received(theirs)
    // 다른 기기가 이 기기에서 고른 카테고리를 지웠으면(그래서 version이 올라 충돌했으면) 그 카테고리로는 저장하지 못한다.
    // 서버의 지금 카테고리로 둔다(지운 카테고리의 글은 카테고리가 비어 있다).
    const mine = draft.current.categoryId
    if (mine !== null && mine !== theirs.category_id && (await isDeletedCategory(mine))) {
      changeCategory(theirs.category_id)
    }
    await autosave.overwrite()
  }

  /** 다른 기기에서 지운 카테고리인가. 카테고리 목록을 새로 받아 본다(받지 못하면 지우지 않은 것으로 본다). */
  async function isDeletedCategory(id: string): Promise<boolean> {
    try {
      const tree = await queryClient.fetchQuery({ ...categoriesQuery, staleTime: 0 })
      return !flattenCategories(tree.categories).some(({ category }) => category.id === id)
    } catch {
      return false
    }
  }

  /** 다른 기기 내용 불러오기: 이 기기에서 저장하지 않은 것을 버리고, 받은 글로 화면을 다시 만든다. */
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
      : publish.error instanceof SaveFailed
        ? t('postEdit.publish.saveFailed')
        : publish.error instanceof ApiError
          ? t(`error.${publish.error.code}`)
          : t('common.networkError')
  const unpublishProblem = !unpublish.isError
    ? null
    : unpublish.error instanceof ApiError
      ? t(`error.${unpublish.error.code}`)
      : t('common.networkError')

  return (
    <main className="mx-auto flex min-h-dvh w-full max-w-3xl flex-col gap-4 p-4 sm:p-6">
      <header className="flex items-center justify-between gap-2">
        <BackLink />
        <div className="flex items-center gap-3">
          <span
            role="status"
            className={
              autosave.status === 'error' || autosave.status === 'conflict'
                ? 'text-sm text-destructive'
                : 'text-sm text-muted-foreground'
            }
          >
            {status}
          </span>
          <span className="rounded-md bg-secondary px-2 py-0.5 text-xs text-secondary-foreground">
            {t(`posts.state.${current.state}`)}
          </span>
          <DeletePost
            state={current.state}
            pending={remove.isPending}
            onConfirm={() => {
              // 지울 글을 저장하지 않는다.
              autosave.discard()
              remove.mutate()
            }}
          />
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
      <PublishBar
        post={current}
        pending={publish.isPending || unpublish.isPending}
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

/** 발행하기 전에 고친 내용을 저장하지 못했다. */
class SaveFailed extends Error {}

/** 발행 단추, 비공개로 바꾸기, 고친 내용 표시, 글 주소. */
function PublishBar({
  post,
  pending,
  unpublishing,
  error,
  onPublish,
  onUnpublish,
}: {
  post: Post
  /** 발행이나 비공개로 바꾸기를 하는 중이다. */
  pending: boolean
  unpublishing: boolean
  error: string | null
  onPublish: () => void
  onUnpublish: () => void
}) {
  const { t } = useTranslation()
  const isPublic = post.state === 'public'
  // 한 번이라도 발행한 글(공개, 비공개)은 다시 발행한다. 비공개 글은 같은 글 주소로 돌아온다.
  const label =
    pending && !unpublishing
      ? t('postEdit.publish.publishing')
      : post.number !== null
        ? t('postEdit.publish.republish')
        : t('postEdit.publish.button')

  return (
    <section className="flex flex-col gap-2">
      <div className="flex flex-wrap items-center gap-3">
        <Button size="sm" onClick={onPublish} disabled={pending}>
          <Send data-icon="inline-start" />
          {label}
        </Button>
        {isPublic && (
          <Button size="sm" variant="outline" onClick={onUnpublish} disabled={pending}>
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

/** 글 주소. 누르면 독자가 보는 공개 페이지를 새 탭으로 연다. */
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

/**
 * 지우기 단추. 초안과 비공개 글은 확인을 거쳐 지운다(되돌릴 수 없다).
 * 공개 글은 지우지 않고, 먼저 비공개로 바꾸라고 알려 준다(서버도 post_is_public으로 거절한다).
 */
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
