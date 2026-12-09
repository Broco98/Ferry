import type { Editor, JSONContent } from '@tiptap/core'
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
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { imageErrorMessage } from '@/lib/error-message'
import './editor.css'
import { fitsExtensions } from './fits-extensions'
import { isAllowedLink, postExtensions } from './post-extensions'

interface PostEditorProps {
  initialContent: JSONContent
  onChange: (doc: JSONContent) => void
}

export function PostEditor({ initialContent, onChange }: PostEditorProps) {
  const { t } = useTranslation()
  const placeholder = t('postEdit.bodyPlaceholder')
  const uploading = t('image.uploading')
  const label = t('postEdit.body')
  const [lastImageError, setLastImageError] = useState<unknown>(null)
  const extensions = useMemo(
    () =>
      postExtensions({
        placeholder,
        images: { uploading, onStart: () => setLastImageError(null), onError: setLastImageError },
      }),
    [placeholder, uploading],
  )
  const [initialContentFits] = useState(() => fitsExtensions(extensions, initialContent))
  const editor = useEditor({
    extensions,
    content: initialContent,
    editable: initialContentFits,
    onUpdate: ({ editor }) => {
      if (initialContentFits) onChange(editor.getJSON())
    },
    editorProps: { attributes: { 'aria-label': label, 'aria-multiline': 'true', role: 'textbox', class: 'post-body' } },
  })

  if (!initialContentFits) {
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
      <DragHandle editor={editor}>
        <div role="button" aria-label={t('postEdit.dragHandle')} title={t('postEdit.dragHandle')} className="drag-handle-grip">
          <GripVertical aria-hidden />
        </div>
      </DragHandle>
      {lastImageError !== null && (
        <p role="alert" className="text-sm text-destructive">
          {imageErrorMessage(lastImageError)}
        </p>
      )}
      <EditorContent editor={editor} className="relative" />
    </div>
  )
}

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

function LinkForm({ editor, onDone }: { editor: Editor; onDone: () => void }) {
  const { t } = useTranslation()
  const [href, setHref] = useState(() => (editor.getAttributes('link').href as string | undefined) ?? '')
  const [invalid, setInvalid] = useState(false)

  function apply(event: FormEvent) {
    event.preventDefault()
    const value = href.trim()
    const hasScheme = /^[a-z][a-z0-9+.-]*:/i.test(value)
    const url = hasScheme ? value : `https://${value}`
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
