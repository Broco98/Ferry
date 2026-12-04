import { Node, mergeAttributes, type Editor } from '@tiptap/core'
import { Plugin, PluginKey } from '@tiptap/pm/state'
import { NodeViewWrapper, ReactNodeViewRenderer, type NodeViewProps } from '@tiptap/react'
import { XIcon } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { fetchLinkPreview } from '@/api/link-previews'
import type { LinkPreview as Preview } from '@/api/types/LinkPreview'

// 링크 미리보기(메모의 블록 노드 linkPreview). 속성 이름은 서버 POST /api/link-previews의 응답과 같다.
// 서버 content/memo.rs가 같은 속성을 검사한다: url·image_url은 http·https 주소, title·site_name은 글자나 null.
//
// 메모에 주소 하나만 붙여 넣으면(붙여 넣은 글자 전체가 http·https 주소)
//   1. 그 자리에 주소를 링크로 넣고(글자를 골라 두었으면 그 글자에 링크를 건다),
//   2. 그 문단 바로 아래에 주소만 든 링크 미리보기를 넣고,
//   3. 서버에서 미리보기를 한 번 가져와 그 노드에 채운다. 가져오지 못하면 주소만 남는다.
// 미리보기는 카드에 남은 것을 보여 줄 뿐 다시 가져오지 않는다(원래 페이지가 바뀌거나 사라져도 그대로).

/** 메모의 링크로 둘 수 있는 주소인가: http, https만(서버 content/memo.rs와 같다). */
export function isWebLink(text: string): boolean {
  try {
    const url = new URL(text)
    return url.protocol === 'http:' || url.protocol === 'https:'
  } catch {
    return false
  }
}

type LinkPreviewAttrs = {
  url: string
  title: string | null
  image_url: string | null
  site_name: string | null
}

/** 아직 가져온 것이 없는(주소만 든) 미리보기인가 */
function isBare(attrs: LinkPreviewAttrs): boolean {
  return attrs.title === null && attrs.image_url === null && attrs.site_name === null
}

/** 가져온 미리보기를 이 주소의, 아직 주소만 든 미리보기 노드들에 채운다. 되돌리기(undo) 기록에는 넣지 않는다. */
function fill(editor: Editor, preview: Preview) {
  if (editor.isDestroyed) return
  const found = {
    title: preview.title ?? null,
    image_url: preview.image_url ?? null,
    site_name: preview.site_name ?? null,
  }
  if (found.title === null && found.image_url === null && found.site_name === null) return
  const { state } = editor
  const tr = state.tr
  state.doc.descendants((node, pos) => {
    if (node.type.name !== 'linkPreview') return true
    const attrs = node.attrs as LinkPreviewAttrs
    if (attrs.url === preview.url && isBare(attrs)) tr.setNodeMarkup(pos, undefined, { ...attrs, ...found })
    return false
  })
  if (tr.docChanged) editor.view.dispatch(tr.setMeta('addToHistory', false))
}

function LinkPreviewView({ node, selected, deleteNode }: NodeViewProps) {
  const { t } = useTranslation()
  const { url, title, image_url, site_name } = node.attrs as LinkPreviewAttrs
  return (
    <NodeViewWrapper
      role="group"
      aria-label={t('cardEdit.linkPreview.label')}
      className={selected ? 'ferry-link-preview is-selected' : 'ferry-link-preview'}
      contentEditable={false}
    >
      {image_url && (
        <img className="ferry-link-preview-image" src={image_url} alt="" loading="lazy" referrerPolicy="no-referrer" />
      )}
      <div className="ferry-link-preview-text">
        <a className="ferry-link-preview-title" href={url} target="_blank" rel="noopener noreferrer nofollow">
          {title ?? url}
        </a>
        {site_name && <span className="ferry-link-preview-site">{site_name}</span>}
        {title && <span className="ferry-link-preview-url">{url}</span>}
      </div>
      <button
        type="button"
        className="ferry-link-preview-remove"
        aria-label={t('cardEdit.linkPreview.remove')}
        onClick={deleteNode}
      >
        <XIcon aria-hidden />
      </button>
    </NodeViewWrapper>
  )
}

export const LinkPreview = Node.create({
  name: 'linkPreview',
  group: 'block',
  atom: true,
  selectable: true,
  draggable: false,

  addAttributes() {
    return {
      url: { default: '', rendered: false },
      title: { default: null, rendered: false },
      image_url: { default: null, rendered: false },
      site_name: { default: null, rendered: false },
    }
  },

  // 메모끼리 복사해 붙여 넣을 때 쓰는 HTML. 화면에는 아래 React 뷰가 쓰인다.
  parseHTML() {
    return [
      {
        tag: 'div[data-link-preview]',
        getAttrs: (el) => {
          const url = el.getAttribute('data-url') ?? ''
          if (!isWebLink(url)) return false
          const image = el.getAttribute('data-image-url')
          return {
            url,
            title: el.getAttribute('data-title'),
            image_url: image !== null && isWebLink(image) ? image : null,
            site_name: el.getAttribute('data-site-name'),
          }
        },
      },
    ]
  },

  renderHTML({ node, HTMLAttributes }) {
    const { url, title, image_url, site_name } = node.attrs as LinkPreviewAttrs
    return [
      'div',
      mergeAttributes(HTMLAttributes, {
        'data-link-preview': '',
        'data-url': url,
        'data-title': title,
        'data-image-url': image_url,
        'data-site-name': site_name,
      }),
      ['a', { href: url }, title ?? url],
    ]
  },

  addNodeView() {
    return ReactNodeViewRenderer(LinkPreviewView)
  },

  addProseMirrorPlugins() {
    const editor = this.editor
    return [
      new Plugin({
        key: new PluginKey('linkPreviewPaste'),
        props: {
          handlePaste: (view, event) => {
            const url = event.clipboardData?.getData('text/plain').trim() ?? ''
            if (!isWebLink(url) || /\s/.test(url)) return false
            const { schema } = view.state
            const link = schema.marks.link.create({ href: url })
            const tr = view.state.tr
            const { from, to, empty } = tr.selection
            if (empty) tr.replaceSelectionWith(schema.text(url, [link]), false)
            else tr.addMark(from, to, link)
            // 링크가 든 문단 아래(그 아래에 이미 있는 미리보기들 다음: 붙여 넣은 차례대로).
            // 미리보기가 메모 끝이면 그 아래에 이어 칠 빈 문단도 둔다.
            const $end = tr.selection.$to
            let at = $end.depth > 0 ? $end.after(1) : $end.pos
            for (let next = tr.doc.nodeAt(at); next?.type.name === 'linkPreview'; next = tr.doc.nodeAt(at)) {
              at += next.nodeSize
            }
            const preview = schema.nodes.linkPreview.create({ url })
            tr.insert(at, preview)
            if (at + preview.nodeSize === tr.doc.content.size) {
              tr.insert(at + preview.nodeSize, schema.nodes.paragraph.create())
            }
            view.dispatch(tr.scrollIntoView())
            void fetchLinkPreview(url).then((found) => fill(editor, { ...found, url }))
            return true
          },
        },
      }),
    ]
  },
})
