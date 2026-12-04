import type { JSONContent } from '@tiptap/core'
import { EditorContent, useEditor } from '@tiptap/react'
import { useMemo } from 'react'
import { useTranslation } from 'react-i18next'
import './memo.css'
import { memoExtensions } from './memo'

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
 *
 * 메모를 치는 곳은 이 컴포넌트 하나다. 휴대폰 한글 입력(#16)이 안 되면 이것을 평범한 입력칸으로 바꾼다
 * (같은 props, 같은 문서 모양: memo.ts 머리 주석).
 */
export function MemoEditor({ initialContent, onChange, autoFocus = false }: MemoEditorProps) {
  const { t } = useTranslation()
  const placeholder = t('cardEdit.memoPlaceholder')
  const label = t('cardEdit.memo')
  const extensions = useMemo(() => memoExtensions({ placeholder }), [placeholder])
  const editor = useEditor({
    extensions,
    content: initialContent,
    autofocus: autoFocus ? 'end' : false,
    onUpdate: ({ editor }) => onChange(editor.getJSON()),
    editorProps: { attributes: { 'aria-label': label, 'aria-multiline': 'true', role: 'textbox' } },
  })

  return <EditorContent editor={editor} className="ferry-memo" />
}
