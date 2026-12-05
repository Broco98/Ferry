import { Node, type JSONContent } from '@tiptap/core'
import { TextSelection } from '@tiptap/pm/state'
import { NodeViewWrapper, ReactNodeViewRenderer, type ReactNodeViewProps } from '@tiptap/react'
import type { KeyboardEvent } from 'react'
import { useTranslation } from 'react-i18next'
import type { UploadedImage } from '@/api/types/UploadedImage'

interface FigureAttrs {
  src: string | null
  width: number | null
  height: number | null
  caption: string
}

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
    const attributeLeftToNodeHtml = (fallback: string | null) => ({
      default: fallback,
      parseHTML: () => null,
      rendered: false,
    })
    return {
      src: attributeLeftToNodeHtml(null),
      width: attributeLeftToNodeHtml(null),
      height: attributeLeftToNodeHtml(null),
      caption: attributeLeftToNodeHtml(''),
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

export function figureNode(image: UploadedImage): JSONContent {
  return { type: 'figure', attrs: { src: image.url, width: image.width, height: image.height, caption: '' } }
}

function FigureView({ node, editor, getPos, updateAttributes }: ReactNodeViewProps) {
  const { t } = useTranslation()
  const { src, width, height, caption } = node.attrs as FigureAttrs

  function moveToParagraphBelowOnEnter(event: KeyboardEvent<HTMLInputElement>) {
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
    editor.view.focus()
  }

  return (
    <NodeViewWrapper as="figure" className="ferry-figure">
      <img src={src ?? undefined} width={width ?? undefined} height={height ?? undefined} alt="" draggable={false} />
      <input
        type="text"
        className="ferry-figure-caption"
        aria-label={t('postEdit.figure.caption')}
        placeholder={t('postEdit.figure.captionPlaceholder')}
        value={caption}
        readOnly={!editor.isEditable}
        onChange={(e) => updateAttributes({ caption: e.target.value })}
        onKeyDown={moveToParagraphBelowOnEnter}
      />
    </NodeViewWrapper>
  )
}
