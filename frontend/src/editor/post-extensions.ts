import type { Attributes, Extensions } from '@tiptap/core'
import { Blockquote } from '@tiptap/extension-blockquote'
import { ListItem, OrderedList } from '@tiptap/extension-list'
import { Table, TableCell, TableHeader, TableRow } from '@tiptap/extension-table'
import { Placeholder } from '@tiptap/extensions'
import StarterKit from '@tiptap/starter-kit'
import { Callout } from './callout'
import { CodeBlockWithLanguage } from './code-block'
import { Figure } from './figure'
import { PostImages, type PostImagesOptions } from './post-images'
import { SlashCommand } from './slash-command'

// 글쓰기 화면의 Tiptap 확장 목록. 여기서 켠 노드와 마크가 곧 Ferry가 지원하는 블록 목록이다(ADR 0015).
//
// ⚠ 서버와 짝이다. 아래 "지금 켠 것"과 server/src/content/from_prosemirror.rs 머리의 표가 같아야 한다.
//   노드나 마크를 하나 켜려면 함께 고친다:
//   - 서버: content/ir.rs(IR), content/from_prosemirror.rs(match 팔과 표), 공개 페이지 렌더러(content/html.rs)와 그 모양(frontend/src/public.css)
//   - fixture: server/tests/fixtures/all-blocks.json(모든 블록이 든 글. e2e/blocks.spec.ts가 이 문서를 에디터로 열어
//     모양이 그대로인지 본다. 서버가 아는데 에디터가 모르는 노드·속성이 있으면 그 테스트가 깨진다)
//   - 에디터: 여기, / 메뉴(slash-command.tsx의 BLOCK_CHOICES), 문구(ko.postEdit.blocks)
//   서버가 모르는 노드가 든 글은 자동 저장이 validation으로 실패한다.
//
// 결정(#22): IR을 Tiptap 스키마만큼 넓히지 않고, 에디터 스키마를 IR에 맞춰 좁힌다.
//   - IR은 평평한 블록 목록이다(옛 IR과 같은 모양). 블록 안에 아무 블록이나 넣을 수 없다.
//   - 그래서 Tiptap이 블록 안에 블록을 허락하는 노드는 content를 좁혀서 켠다(#23):
//       listItem: 'paragraph (bulletList | orderedList)*'
//       blockquote, callout, tableHeader, tableCell: 'paragraph+'
//     StarterKit의 같은 확장은 false로 끈다.
//   - 그래서 그림(figure)도 맨 위 블록 사이에만 놓인다(#25).
//   - IR에 없는 속성은 에디터에서도 뺀다. 붙여 넣은 HTML이 공개 페이지에 없는 모양을 만들지 않게 한다.
//       orderedList의 type(a, i …), 표 칸의 align, 합친 칸(colspan·rowspan은 붙여 넣어도 1로 읽는다)
//   - 켜지 않은 노드는 붙여 넣을 때도 생기지 않는다. ProseMirror가 스키마에 맞춰 문단과 글자로 바꾼다.
//
// 지금 켠 것(서버 from_prosemirror.rs의 표와 같다)
//   블록: paragraph, heading(1~3), bulletList, orderedList(start), listItem, blockquote, callout(Ferry 노드),
//         codeBlock(language), horizontalRule, table, tableRow, tableHeader, tableCell,
//         figure(Ferry 노드: 캡션 있는 그림. src, width, height, caption. figure.tsx)
//   문단 안: text, hardBreak
//   마크: bold, italic, underline, strike, code, link(http, https, mailto)
//   기능(노드·마크가 아님): undoRedo, dropcursor, gapcursor, trailingNode, listKeymap, placeholder, / 메뉴,
//         그림 넣기(끌어다 놓기·붙여 넣기·올리는 동안 자리 표시·/ 메뉴의 그림 고르기, post-images.ts)
//   블록 끌기는 확장이 아니라 PostEditor.tsx의 <DragHandle>이다.

/** 본문에 걸 수 있는 링크인가. 서버의 content::is_allowed_link와 같다: http, https, mailto만. */
export function isAllowedLink(href: string): boolean {
  try {
    return ['http:', 'https:', 'mailto:'].includes(new URL(href).protocol)
  } catch {
    return false
  }
}

/** 목록 항목: 문단 하나 + 하위 목록만. */
const FerryListItem = ListItem.extend({ content: 'paragraph (bulletList | orderedList)*' })

/** 번호 목록: 첫 번호(start)만 둔다. 번호 모양(type)은 IR에 없다. */
const FerryOrderedList = OrderedList.extend({
  addAttributes() {
    const { type: _type, ...attributes } = (this.parent?.() ?? {}) as Attributes
    return attributes
  },
})

/** 인용: 문단만. */
const FerryBlockquote = Blockquote.extend({ content: 'paragraph+' })

/** 표 칸(머리글 칸도): 문단만. 칸을 합치지 않는다(IR에 없다). 칸 정렬(align)도 IR에 없어서 뺀다. */
function cellAttributes(parent: Attributes): Attributes {
  const { align: _align, ...attributes } = parent
  return {
    ...attributes,
    colspan: { ...attributes.colspan, parseHTML: () => 1 },
    rowspan: { ...attributes.rowspan, parseHTML: () => 1 },
  }
}
const FerryTableHeader = TableHeader.extend({
  content: 'paragraph+',
  addAttributes() {
    return cellAttributes((this.parent?.() ?? {}) as Attributes)
  },
})
const FerryTableCell = TableCell.extend({
  content: 'paragraph+',
  addAttributes() {
    return cellAttributes((this.parent?.() ?? {}) as Attributes)
  },
})

export interface PostExtensionsOptions {
  /** 빈 본문의 자리 글 */
  placeholder: string
  /** 그림 넣기(post-images.ts): 자리 표시 글, 시작·실패 알림 */
  images: PostImagesOptions
}

export function postExtensions({ placeholder, images }: PostExtensionsOptions): Extensions {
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
      // 아래에서 content나 속성을 좁혀 다시 켠다.
      listItem: false,
      orderedList: false,
      blockquote: false,
      codeBlock: false,
    }),
    FerryListItem,
    FerryOrderedList,
    FerryBlockquote,
    Callout,
    CodeBlockWithLanguage,
    Table.configure({ resizable: false }),
    TableRow,
    FerryTableHeader,
    FerryTableCell,
    Figure,
    PostImages.configure(images),
    Placeholder.configure({ placeholder }),
    SlashCommand,
  ]
}
