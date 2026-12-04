import { getSchema, type Editor, type Extensions, type JSONContent } from '@tiptap/core'
import { DragHandle } from '@tiptap/extension-drag-handle-react'
import { EditorContent, useEditor, useEditorState } from '@tiptap/react'
import {
  BetweenHorizontalEnd,
  BetweenVerticalEnd,
  Bold,
  Code,
  Columns3,
  Grid2x2X,
  GripVertical,
  Heading1,
  Heading2,
  Heading3,
  Italic,
  Link,
  PanelLeft,
  PanelTop,
  Pilcrow,
  Rows3,
  Strikethrough,
  Underline,
  Unlink,
} from 'lucide-react'
import { useMemo, useState, type FormEvent, type ReactNode } from 'react'
import { useTranslation } from 'react-i18next'
import { ApiError } from '@/api/client'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { UnreadableImageError } from '@/lib/shrink-image'
import './editor.css'
import { isAllowedLink, postExtensions } from './post-extensions'

interface PostEditorProps {
  /** 처음 보일 문서. 에디터를 만든 뒤에는 바꿔도 다시 읽지 않는다. */
  initialContent: JSONContent
  /** 문서가 바뀔 때마다 새 문서(ProseMirror JSON)를 준다. */
  onChange: (doc: JSONContent) => void
}

/**
 * 글 본문 에디터(Tiptap). 켠 확장은 post-extensions.ts에 있다. `/` 메뉴로 블록을 고르고, 손잡이로 블록을 끌어 옮긴다.
 * 사진은 끌어다 놓거나, 붙여 넣거나, `/` 메뉴의 그림으로 골라 넣는다(post-images.ts). 넣지 못한 사진은 알린다.
 *
 * 처음 문서에 이 에디터가 모르는 노드나 마크가 있으면(더 새 Ferry를 쓰는 다른 기기가 저장한 글) 고치지 못하게 열고 알린다.
 * Tiptap은 그런 문서를 빈 문서로 여는데, 그대로 고치면 자동 저장이 본문 전체를 덮어쓰기 때문이다. onChange도 부르지 않는다.
 */
export function PostEditor({ initialContent, onChange }: PostEditorProps) {
  const { t } = useTranslation()
  const placeholder = t('postEdit.bodyPlaceholder')
  const uploading = t('postEdit.image.uploading')
  const label = t('postEdit.body')
  // 넣지 못한 사진(마지막 것). 새 사진을 넣기 시작하면 지운다. setImageError는 바뀌지 않으므로 확장 목록을 다시 만들지 않는다.
  const [imageError, setImageError] = useState<unknown>(null)
  const extensions = useMemo(
    () =>
      postExtensions({
        placeholder,
        images: { uploading, onStart: () => setImageError(null), onError: setImageError },
      }),
    [placeholder, uploading],
  )
  // 처음 문서만 본다(에디터도 처음 문서만 읽는다).
  const [known] = useState(() => fitsExtensions(extensions, initialContent))
  const editor = useEditor({
    extensions,
    content: initialContent,
    editable: known,
    onUpdate: ({ editor }) => {
      if (known) onChange(editor.getJSON())
    },
    editorProps: { attributes: { 'aria-label': label, 'aria-multiline': 'true', role: 'textbox' } },
  })

  if (!known) {
    return (
      <div className="ferry-editor flex flex-col gap-3">
        <p role="alert" className="text-sm break-keep text-destructive">
          {t('postEdit.unknownContent')}
        </p>
        <EditorContent editor={editor} className="relative" />
      </div>
    )
  }

  return (
    <div className="ferry-editor flex flex-col gap-3">
      <Toolbar editor={editor} />
      {/* 블록 끌기: 마우스를 올린 블록 왼쪽에 손잡이가 보인다. 손잡이는 EditorContent 안에 붙는다. */}
      <DragHandle editor={editor}>
        <div role="button" aria-label={t('postEdit.dragHandle')} title={t('postEdit.dragHandle')} className="drag-handle-grip">
          <GripVertical aria-hidden />
        </div>
      </DragHandle>
      {imageError !== null && (
        <p role="alert" className="text-sm text-destructive">
          {imageErrorMessage(imageError)}
        </p>
      )}
      <EditorContent editor={editor} className="relative" />
    </div>
  )

  function imageErrorMessage(e: unknown): string {
    if (e instanceof UnreadableImageError) return t('postEdit.image.unreadable')
    const reason = e instanceof ApiError ? t(`error.${e.code}`) : t('common.networkError')
    return t('postEdit.image.failed', { reason })
  }
}

/** 문서가 이 확장 목록의 노드와 마크만으로 되어 있고 모양도 맞는가. */
function fitsExtensions(extensions: Extensions, doc: JSONContent): boolean {
  try {
    getSchema(extensions).nodeFromJSON(doc).check()
    return true
  } catch {
    return false
  }
}

/** 블록(문단, 제목)과 글자 서식 단추. 그 밖의 블록은 `/` 메뉴(slash-command.tsx)로 넣는다. 표 안에서는 표 단추가 더 보인다. */
function Toolbar({ editor }: { editor: Editor }) {
  const { t } = useTranslation()
  const [linkOpen, setLinkOpen] = useState(false)
  const active = useEditorState({
    editor,
    selector: ({ editor }) => ({
      paragraph: editor.isActive('paragraph'),
      heading1: editor.isActive('heading', { level: 1 }),
      heading2: editor.isActive('heading', { level: 2 }),
      heading3: editor.isActive('heading', { level: 3 }),
      bold: editor.isActive('bold'),
      italic: editor.isActive('italic'),
      underline: editor.isActive('underline'),
      strike: editor.isActive('strike'),
      code: editor.isActive('code'),
      link: editor.isActive('link'),
      table: editor.isActive('table'),
    }),
  })

  const chain = () => editor.chain().focus()

  return (
    <div className="sticky top-0 z-10 flex flex-col gap-2 border-b bg-background/95 py-2 backdrop-blur">
      <div role="toolbar" aria-label={t('postEdit.toolbar.label')} className="flex flex-wrap gap-1">
        <ToolButton label={t('postEdit.toolbar.paragraph')} pressed={active.paragraph} onClick={() => chain().setParagraph().run()}>
          <Pilcrow />
        </ToolButton>
        <ToolButton label={t('postEdit.toolbar.heading1')} pressed={active.heading1} onClick={() => chain().toggleHeading({ level: 1 }).run()}>
          <Heading1 />
        </ToolButton>
        <ToolButton label={t('postEdit.toolbar.heading2')} pressed={active.heading2} onClick={() => chain().toggleHeading({ level: 2 }).run()}>
          <Heading2 />
        </ToolButton>
        <ToolButton label={t('postEdit.toolbar.heading3')} pressed={active.heading3} onClick={() => chain().toggleHeading({ level: 3 }).run()}>
          <Heading3 />
        </ToolButton>
        <span aria-hidden className="mx-1 w-px self-stretch bg-border" />
        <ToolButton label={t('postEdit.toolbar.bold')} pressed={active.bold} onClick={() => chain().toggleBold().run()}>
          <Bold />
        </ToolButton>
        <ToolButton label={t('postEdit.toolbar.italic')} pressed={active.italic} onClick={() => chain().toggleItalic().run()}>
          <Italic />
        </ToolButton>
        <ToolButton label={t('postEdit.toolbar.underline')} pressed={active.underline} onClick={() => chain().toggleUnderline().run()}>
          <Underline />
        </ToolButton>
        <ToolButton label={t('postEdit.toolbar.strike')} pressed={active.strike} onClick={() => chain().toggleStrike().run()}>
          <Strikethrough />
        </ToolButton>
        <ToolButton label={t('postEdit.toolbar.code')} pressed={active.code} onClick={() => chain().toggleCode().run()}>
          <Code />
        </ToolButton>
        <ToolButton label={t('postEdit.toolbar.link')} pressed={active.link || linkOpen} onClick={() => setLinkOpen((open) => !open)}>
          <Link />
        </ToolButton>
      </div>
      {active.table && <TableTools editor={editor} />}
      {linkOpen && <LinkForm editor={editor} onDone={() => setLinkOpen(false)} />}
    </div>
  )
}

/** 표 안에 있을 때: 행·열 더하기와 지우기, 머리글, 표 지우기. 칸 합치기는 없다(서버 IR에 없다). */
function TableTools({ editor }: { editor: Editor }) {
  const { t } = useTranslation()
  const chain = () => editor.chain().focus()
  return (
    <div role="toolbar" aria-label={t('postEdit.table.label')} className="flex flex-wrap gap-1">
      <ToolButton label={t('postEdit.table.addRowAfter')} onClick={() => chain().addRowAfter().run()}>
        <BetweenHorizontalEnd />
      </ToolButton>
      <ToolButton label={t('postEdit.table.addColumnAfter')} onClick={() => chain().addColumnAfter().run()}>
        <BetweenVerticalEnd />
      </ToolButton>
      <ToolButton label={t('postEdit.table.deleteRow')} onClick={() => chain().deleteRow().run()}>
        <Rows3 />
      </ToolButton>
      <ToolButton label={t('postEdit.table.deleteColumn')} onClick={() => chain().deleteColumn().run()}>
        <Columns3 />
      </ToolButton>
      <ToolButton label={t('postEdit.table.toggleHeaderRow')} onClick={() => chain().toggleHeaderRow().run()}>
        <PanelTop />
      </ToolButton>
      <ToolButton label={t('postEdit.table.toggleHeaderColumn')} onClick={() => chain().toggleHeaderColumn().run()}>
        <PanelLeft />
      </ToolButton>
      <ToolButton label={t('postEdit.table.delete')} onClick={() => chain().deleteTable().run()}>
        <Grid2x2X />
      </ToolButton>
    </div>
  )
}

/** 서식 단추. `pressed`를 주면 켜고 끄는 단추(aria-pressed)이고, 안 주면 한 번 하는 단추다. */
function ToolButton({
  label,
  pressed,
  onClick,
  children,
}: {
  label: string
  pressed?: boolean
  onClick: () => void
  children: ReactNode
}) {
  return (
    <Button
      type="button"
      variant={pressed ? 'secondary' : 'ghost'}
      size="icon-sm"
      aria-label={label}
      aria-pressed={pressed}
      title={label}
      onClick={onClick}
    >
      {children}
    </Button>
  )
}

/** 고른 글자에 링크를 걸거나 뺀다. 고른 글자가 없으면 주소를 링크로 넣는다. */
function LinkForm({ editor, onDone }: { editor: Editor; onDone: () => void }) {
  const { t } = useTranslation()
  const [href, setHref] = useState(() => (editor.getAttributes('link').href as string | undefined) ?? '')
  const [invalid, setInvalid] = useState(false)

  function apply(event: FormEvent) {
    event.preventDefault()
    const value = href.trim()
    // 주소에 스킴이 없으면(example.com) https로 본다.
    const url = /^[a-z][a-z0-9+.-]*:/i.test(value) ? value : `https://${value}`
    if (!isAllowedLink(url)) {
      setInvalid(true)
      return
    }
    if (editor.state.selection.empty && !editor.isActive('link')) {
      editor
        .chain()
        .focus()
        .insertContent({ type: 'text', text: value, marks: [{ type: 'link', attrs: { href: url } }] })
        .run()
    } else {
      editor.chain().focus().extendMarkRange('link').setLink({ href: url }).run()
    }
    onDone()
  }

  function remove() {
    editor.chain().focus().extendMarkRange('link').unsetLink().run()
    onDone()
  }

  return (
    <form className="flex flex-col gap-1" onSubmit={apply}>
      <div className="flex gap-2">
        <Input
          type="text"
          inputMode="url"
          autoFocus
          aria-label={t('postEdit.link.address')}
          placeholder="https://"
          value={href}
          aria-invalid={invalid}
          onChange={(e) => {
            setHref(e.target.value)
            setInvalid(false)
          }}
        />
        <Button type="submit" size="sm" disabled={href.trim() === ''}>
          {t('postEdit.link.apply')}
        </Button>
        {editor.isActive('link') && (
          <Button type="button" size="sm" variant="ghost" onClick={remove} aria-label={t('postEdit.link.remove')}>
            <Unlink />
          </Button>
        )}
      </div>
      {invalid && (
        <p role="alert" className="text-sm text-destructive">
          {t('postEdit.link.invalid')}
        </p>
      )}
    </form>
  )
}
