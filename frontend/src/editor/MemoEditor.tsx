import type { JSONContent } from '@tiptap/core'
import { EditorContent, useEditor } from '@tiptap/react'
import { ImagePlus } from 'lucide-react'
import { useMemo, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { ApiError } from '@/api/client'
import { Button } from '@/components/ui/button'
import { UnreadableImageError } from '@/lib/shrink-image'
import { fitsExtensions } from './fits-extensions'
import { imagePosition, uploadImages } from './image-upload'
import './memo.css'
import { memoExtensions, memoImage } from './memo'

interface MemoEditorProps {
  /** 처음 보일 메모. 에디터를 만든 뒤에는 바꿔도 다시 읽지 않는다. */
  initialContent: JSONContent
  /** 메모가 바뀔 때마다 새 메모(ProseMirror JSON)를 준다. */
  onChange: (doc: JSONContent) => void
  /** 열자마자 메모 끝에 커서를 둔다(새 카드 화면). */
  autoFocus?: boolean
}

/**
 * 영감 카드의 메모 에디터(Tiptap). 메뉴도 `/` 명령도 없이 글자만 친다. 켠 확장은 memo.ts에 있다.
 * "사진 넣기"로 사진을 찍거나 골라 메모의 그 자리(커서가 있는 문단 뒤)에 넣는다. 여러 장을 한 번에 고를 수 있다.
 *
 * 메모를 치는 곳은 이 컴포넌트 하나다. 휴대폰 한글 입력(#16)이 안 되면 이것을 평범한 입력칸으로 바꾼다
 * (같은 props, 같은 문서 모양: memo.ts 머리 주석). 그때 그림은 입력칸 아래에 붙인다.
 *
 * 처음 메모에 이 에디터가 모르는 노드나 마크가 있으면(더 새 Ferry를 쓰는 다른 기기가 저장한 카드) 고치지 못하게 열고 알린다.
 * 글 에디터(PostEditor)와 같다(fits-extensions.ts). onChange도 부르지 않으므로 카드는 받은 메모 그대로 저장된다.
 */
export function MemoEditor({ initialContent, onChange, autoFocus = false }: MemoEditorProps) {
  const { t } = useTranslation()
  const placeholder = t('cardEdit.memoPlaceholder')
  const uploading = t('cardEdit.image.uploading')
  const label = t('cardEdit.memo')
  const extensions = useMemo(() => memoExtensions({ placeholder, uploading }), [placeholder, uploading])
  // 처음 메모만 본다(에디터도 처음 메모만 읽는다).
  const [known] = useState(() => fitsExtensions(extensions, initialContent))
  // 메모에 커서를 둔 적이 있는가. 없으면 그림을 메모 끝에 넣는다(커서가 맨 앞에 있으므로).
  const touched = useRef(autoFocus)
  const fileInput = useRef<HTMLInputElement>(null)
  const [imageError, setImageError] = useState<string | null>(null)
  const editor = useEditor({
    extensions,
    content: initialContent,
    editable: known,
    autofocus: autoFocus && known ? 'end' : false,
    onUpdate: ({ editor }) => {
      if (known) onChange(editor.getJSON())
    },
    onFocus: () => {
      touched.current = true
    },
    editorProps: { attributes: { 'aria-label': label, 'aria-multiline': 'true', role: 'textbox' } },
  })

  if (!known) {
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
      at: imagePosition(editor.state, { atEnd: !touched.current }),
      node: memoImage,
      onError: (e) => setImageError(imageErrorMessage(e)),
    })
  }

  function imageErrorMessage(e: unknown): string {
    if (e instanceof UnreadableImageError) return t('cardEdit.image.unreadable')
    const reason = e instanceof ApiError ? t(`error.${e.code}`) : t('common.networkError')
    return t('cardEdit.image.failed', { reason })
  }

  return (
    <div className="flex flex-col gap-2">
      <div>
        <Button type="button" variant="outline" size="sm" onClick={() => fileInput.current?.click()}>
          <ImagePlus data-icon="inline-start" />
          {t('cardEdit.image.add')}
        </Button>
        {/* capture를 두지 않는다: 휴대폰이 "사진 찍기"와 "사진 보관함"을 둘 다 보인다. */}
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
