import type { JSONContent } from '@tiptap/core'
import { EditorContent, useEditor } from '@tiptap/react'
import { ImagePlus } from 'lucide-react'
import { useMemo, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import { imageErrorMessage } from '@/lib/error-message'
import { fitsExtensions } from './fits-extensions'
import { imagePosition, uploadImages } from './image-upload'
import './memo.css'
import { memoExtensions, memoImage } from './memo'

interface MemoEditorProps {
  initialContent: JSONContent
  onChange: (doc: JSONContent) => void
  autoFocus?: boolean
}

export function MemoEditor({ initialContent, onChange, autoFocus = false }: MemoEditorProps) {
  const { t } = useTranslation()
  const placeholder = t('cardEdit.memoPlaceholder')
  const uploading = t('image.uploading')
  const label = t('cardEdit.memo')
  const extensions = useMemo(() => memoExtensions({ placeholder, uploading }), [placeholder, uploading])
  const [initialContentFits] = useState(() => fitsExtensions(extensions, initialContent))
  const everFocused = useRef(autoFocus)
  const fileInput = useRef<HTMLInputElement>(null)
  const [imageError, setImageError] = useState<string | null>(null)
  const editor = useEditor({
    extensions,
    content: initialContent,
    editable: initialContentFits,
    autofocus: autoFocus && initialContentFits ? 'end' : false,
    onUpdate: ({ editor }) => {
      if (initialContentFits) onChange(editor.getJSON())
    },
    onFocus: () => {
      everFocused.current = true
    },
    editorProps: { attributes: { 'aria-label': label, 'aria-multiline': 'true', role: 'textbox' } },
  })

  if (!initialContentFits) {
    return (
      <div className="flex flex-col gap-2">
        <p role="alert" className="text-sm break-keep text-destructive">
          {t('cardEdit.unknownContent')}
        </p>
        <EditorContent editor={editor} className="ferry-memo" />
      </div>
    )
  }

  function addImages(files: File[]) {
    if (files.length === 0) return
    setImageError(null)
    void uploadImages(editor, files, {
      at: imagePosition(editor.state, { atEnd: !everFocused.current }),
      node: memoImage,
      onError: (e) => setImageError(imageErrorMessage(e)),
    })
  }

  return (
    <div className="flex flex-col gap-2">
      <div>
        <Button type="button" variant="outline" size="sm" onClick={() => fileInput.current?.click()}>
          <ImagePlus data-icon="inline-start" />
          {t('cardEdit.image.add')}
        </Button>
        <input
          ref={fileInput}
          type="file"
          accept="image/*"
          multiple
          hidden
          onChange={(e) => {
            addImages(Array.from(e.target.files ?? []))
            e.target.value = ''
          }}
        />
      </div>
      {imageError && (
        <p role="alert" className="text-sm text-destructive">
          {imageError}
        </p>
      )}
      <EditorContent editor={editor} className="ferry-memo" />
    </div>
  )
}
