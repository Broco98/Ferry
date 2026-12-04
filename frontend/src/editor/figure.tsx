import { Node, type JSONContent } from '@tiptap/core'
import { TextSelection } from '@tiptap/pm/state'
import { NodeViewWrapper, ReactNodeViewRenderer, type ReactNodeViewProps } from '@tiptap/react'
import type { KeyboardEvent } from 'react'
import { useTranslation } from 'react-i18next'
import type { UploadedImage } from '@/api/types/UploadedImage'

// 캡션 있는 그림: Tiptap에 없어서 Ferry가 만든 노드(`figure`). 서버 IR의 Block::Image와 짝이다.
//
// 결정(#25): 캡션은 노드의 내용이 아니라 글자 속성(`caption`)이다.
//   - 그림 노드는 속성만 있는 블록(atom)이다: src(그림 주소 /media/…), width·height(올릴 때 받은 크기), caption(서식 없는 글자).
//   - 그래서 그림은 한 덩어리로 골라지고(누르면 고른 상태, Backspace로 지운다), 손잡이로 끌어 옮긴다.
//     캡션을 내용으로 두면 Enter가 그림을 둘로 가르거나 다음 문단이 캡션으로 붙는 일을 따로 막아야 한다.
//   - 캡션은 그림 아래의 입력칸에서 고친다. 서식과 링크는 없다(공개 페이지에서는 <figcaption> 글자).
//   - 그림은 맨 위 블록 사이에만 놓인다(목록·인용·표 칸은 문단만 담는다). 문단 안(글자 사이)에도 두지 않는다.

/** 그림 노드의 속성. */
interface FigureAttrs {
  src: string | null
  width: number | null
  height: number | null
  caption: string
}

/** 붙여 넣은 HTML에서 그림 노드를 읽는다. 그림 주소(/media/…)와 크기가 있는 그림만 읽는다. */
function figureAttrs(img: Element | null, caption: string): FigureAttrs | false {
  const src = img?.getAttribute('src') ?? ''
  const width = Number(img?.getAttribute('width'))
  const height = Number(img?.getAttribute('height'))
  if (!src.startsWith('/media/') || !(Number.isInteger(width) && width > 0) || !(Number.isInteger(height) && height > 0)) {
    return false
  }
  return { src, width, height, caption }
}

export const Figure = Node.create({
  name: 'figure',
  group: 'block',
  atom: true,
  selectable: true,

  addAttributes() {
    // 붙여 넣을 때는 아래 parseHTML 규칙이 속성을 모두 읽는다. 렌더도 renderHTML이 직접 한다.
    const attribute = (fallback: string | null) => ({ default: fallback, parseHTML: () => null, rendered: false })
    return {
      src: attribute(null),
      width: attribute(null),
      height: attribute(null),
      caption: attribute(''),
    }
  },

  parseHTML() {
    return [
      {
        tag: 'figure',
        getAttrs: (element) =>
          figureAttrs(element.querySelector('img'), element.querySelector('figcaption')?.textContent ?? ''),
      },
      { tag: 'img[src^="/media/"]', getAttrs: (element) => figureAttrs(element, '') },
    ]
  },

  renderHTML({ node }) {
    const { src, width, height, caption } = node.attrs as FigureAttrs
    const img = ['img', { src, width, height, alt: '' }] as const
    return caption ? ['figure', {}, img, ['figcaption', {}, caption]] : ['figure', {}, img]
  },

  addNodeView() {
    return ReactNodeViewRenderer(FigureView)
  },
})

/** 올린 그림으로 넣을 그림 노드(캡션은 비어 있다). */
export function figureNode(image: UploadedImage): JSONContent {
  return { type: 'figure', attrs: { src: image.url, width: image.width, height: image.height, caption: '' } }
}

function FigureView({ node, editor, getPos, updateAttributes }: ReactNodeViewProps) {
  const { t } = useTranslation()
  const { src, width, height, caption } = node.attrs as FigureAttrs

  /** 캡션 칸의 Enter: 그림 바로 아래 문단으로 간다(없으면 만든다). */
  function onKeyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (event.key !== 'Enter' || event.nativeEvent.isComposing) return
    event.preventDefault()
    const pos = getPos()
    if (pos === undefined) return
    const after = pos + node.nodeSize
    editor.commands.command(({ tr, state }) => {
      if (tr.doc.nodeAt(after)?.type !== state.schema.nodes.paragraph) {
        tr.insert(after, state.schema.nodes.paragraph.create())
      }
      tr.setSelection(TextSelection.create(tr.doc, after + 1))
      return true
    })
    // focus 명령은 휴대폰에서 에디터에 먼저 포커스를 주어, 브라우저가 커서를 본문 맨 앞에 두는 틈이 생긴다.
    // view.focus()는 포커스를 주면서 고른 자리를 바로 DOM에 옮긴다.
    editor.view.focus()
  }

  return (
    <NodeViewWrapper as="figure" className="ferry-figure">
      {/* 끌어 옮기기는 블록 손잡이로 한다. 그림 자체를 끌면 브라우저가 그림 주소를 끌어 나간다. */}
      <img src={src ?? undefined} width={width ?? undefined} height={height ?? undefined} alt="" draggable={false} />
      <input
        type="text"
        className="ferry-figure-caption"
        aria-label={t('postEdit.figure.caption')}
        placeholder={t('postEdit.figure.captionPlaceholder')}
        value={caption}
        readOnly={!editor.isEditable}
        onChange={(e) => updateAttributes({ caption: e.target.value })}
        onKeyDown={onKeyDown}
      />
    </NodeViewWrapper>
  )
}
