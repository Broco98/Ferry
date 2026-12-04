import type { Extensions } from '@tiptap/core'
import { Placeholder } from '@tiptap/extensions'
import StarterKit from '@tiptap/starter-kit'

// 글쓰기 화면의 Tiptap 확장 목록. 여기서 켠 노드와 마크가 곧 Ferry가 지원하는 블록 목록이다(ADR 0015).
//
// ⚠ 서버와 짝이다. 노드나 마크를 하나 켜려면 서버가 먼저 알아야 한다.
//   server/src/content/ir.rs(IR)와 server/src/content/from_prosemirror.rs(변환의 match 팔)에 먼저 더하고 여기서 켠다.
//   서버가 모르는 노드가 든 글은 자동 저장이 validation으로 실패한다.
//
// 결정(#22): IR을 Tiptap 스키마만큼 넓히지 않고, 에디터 스키마를 IR에 맞춰 좁힌다.
//   - IR은 평평한 블록 목록이다(옛 IR과 같은 모양). 블록 안에 아무 블록이나 넣을 수 없다.
//   - 그래서 Tiptap이 블록 안에 블록을 허락하는 노드는 content를 좁혀서 켠다(#23):
//       ListItem.extend({ content: 'paragraph (bulletList | orderedList)*' })
//       Blockquote.extend({ content: 'paragraph+' })
//       TableCell / TableHeader.extend({ content: 'paragraph+' })
//     그리고 StarterKit의 같은 확장은 false로 끈다.
//   - 켜지 않은 노드는 붙여 넣을 때도 생기지 않는다. ProseMirror가 스키마에 맞춰 문단과 글자로 바꾼다.
//
// 지금 켠 것(서버 from_prosemirror.rs의 표와 같다)
//   블록: paragraph, heading(1~3)
//   문단 안: text, hardBreak
//   마크: bold, italic, underline, strike, code, link(http, https, mailto)
//   기능(노드·마크가 아님): undoRedo, dropcursor, gapcursor, trailingNode, placeholder

/** 본문에 걸 수 있는 링크인가. 서버의 content::is_allowed_link와 같다: http, https, mailto만. */
export function isAllowedLink(href: string): boolean {
  try {
    return ['http:', 'https:', 'mailto:'].includes(new URL(href).protocol)
  } catch {
    return false
  }
}

export function postExtensions({ placeholder }: { placeholder: string }): Extensions {
  return [
    StarterKit.configure({
      heading: { levels: [1, 2, 3] },
      link: {
        openOnClick: false,
        autolink: true,
        linkOnPaste: true,
        defaultProtocol: 'https',
        isAllowedUri: (url) => isAllowedLink(url),
      },
      // 아직 서버 IR이 모르는 블록. 모든 블록 티켓(#23)이 서버에 더하고 좁혀서 켠다.
      blockquote: false,
      bulletList: false,
      orderedList: false,
      listItem: false,
      listKeymap: false,
      codeBlock: false,
      horizontalRule: false,
    }),
    Placeholder.configure({ placeholder }),
  ]
}
