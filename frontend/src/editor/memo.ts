import type { Extensions, JSONContent } from '@tiptap/core'
import { Placeholder } from '@tiptap/extensions'
import StarterKit from '@tiptap/starter-kit'
import { isWebLink, LinkPreview } from './link-preview'

// 영감 카드의 메모: 메뉴나 `/` 명령 없이 글자만 치는 작은 에디터(MemoEditor.tsx)의 확장 목록과 문서 도우미.
//
// ⚠ 서버와 짝이다. 아래 "지금 켠 것"과 server/src/content/memo.rs 머리의 허락 목록이 같아야 한다.
//   서버가 모르는 노드나 마크가 든 메모는 자동 저장이 validation으로 실패한다.
//
// 지금 켠 것
//   노드: doc, paragraph, text, hardBreak(Shift+Enter), linkPreview(링크 미리보기 블록, link-preview.tsx)
//   마크: link(http, https만)(붙여 넣은 굵은 글자 등은 글자만 남는다. 목록·제목은 문단이 된다)
//   기능: undoRedo, placeholder. 주소 하나를 붙여 넣으면 링크와 링크 미리보기가 생긴다(link-preview.tsx)
//   링크의 autolink는 끈다: 켜면 링크 바로 뒤에 친 글자까지 링크가 된다(#16 프로토타입).
//   글자 사이의 주소를 붙여 넣으면 링크만 된다(Tiptap 붙여 넣기 규칙).
//
// 뒤 티켓이 켜는 것(서버 content/memo.rs의 허락 목록과 함께)
//   - 그림(#20): @tiptap/extension-image(inline)와 gapcursor·dropcursor. isMemoEmpty도 그림이 있으면 비지 않은 것으로 본다.
//
// #16(휴대폰 한글 입력)이 "안 된다"로 끝나면 MemoEditor.tsx를 평범한 입력칸으로 바꾼다. 그때도 메모는
// 이 파일의 문서 모양(문단마다 줄 하나)으로 서버에 보내면 서버와 카드 화면은 그대로다.

/** 메모 에디터의 확장 목록. StarterKit에서 문단과 글자와 줄바꿈만 남긴다. */
export function memoExtensions({ placeholder }: { placeholder: string }): Extensions {
  return [
    StarterKit.configure({
      // 남기는 것: document, paragraph, text, hardBreak, undoRedo
      blockquote: false,
      bold: false,
      bulletList: false,
      code: false,
      codeBlock: false,
      dropcursor: false,
      gapcursor: false,
      heading: false,
      horizontalRule: false,
      italic: false,
      link: {
        autolink: false,
        openOnClick: false,
        linkOnPaste: true,
        defaultProtocol: 'https',
        isAllowedUri: (url) => isWebLink(url),
      },
      listItem: false,
      listKeymap: false,
      orderedList: false,
      strike: false,
      trailingNode: false,
      underline: false,
    }),
    Placeholder.configure({ placeholder }),
    LinkPreview,
  ]
}

/** 빈 메모. Tiptap이 빈 에디터에서 내놓는 것과 같다. */
export function emptyMemo(): JSONContent {
  return { type: 'doc', content: [{ type: 'paragraph' }] }
}

/**
 * 메모가 비었는가: 공백 아닌 글자도 링크 미리보기도 없다. 제목과 메모가 모두 비면 카드를 만들지 않는다.
 * 그림(#20)이 생기면 그것이 있어도 비지 않은 것으로 본다.
 */
export function isMemoEmpty(doc: JSONContent): boolean {
  const hasContent = (node: JSONContent): boolean =>
    (node.type === 'text' && (node.text ?? '').trim() !== '') ||
    node.type === 'linkPreview' ||
    (node.content ?? []).some(hasContent)
  return !hasContent(doc)
}
