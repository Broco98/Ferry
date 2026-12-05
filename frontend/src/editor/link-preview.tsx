import { Node, mergeAttributes, type Editor } from '@tiptap/core'
import { Plugin, PluginKey } from '@tiptap/pm/state'
import { NodeViewWrapper, ReactNodeViewRenderer, type NodeViewProps } from '@tiptap/react'
import { XIcon } from 'lucide-react'
import { useTranslation } from 'react-i18next'
import { fetchLinkPreviewOrUrlOnly } from '@/api/link-previews'
import type { LinkPreview as Preview } from '@/api/types/LinkPreview'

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

function isUrlOnly(attrs: LinkPreviewAttrs): boolean {
  return attrs.title === null && attrs.image_url === null && attrs.site_name === null
}

function fillUrlOnlyPreviews(editor: Editor, preview: Preview) {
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
    if (attrs.url === preview.url && isUrlOnly(attrs)) tr.setNodeMarkup(pos, undefined, { ...attrs, ...found })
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
            const $linkEnd = tr.selection.$to
            let previewPos = $linkEnd.depth > 0 ? $linkEnd.after(1) : $linkEnd.pos
            for (
              let earlierPreview = tr.doc.nodeAt(previewPos);
              earlierPreview?.type.name === 'linkPreview';
              earlierPreview = tr.doc.nodeAt(previewPos)
            ) {
              previewPos += earlierPreview.nodeSize
            }
            const preview = schema.nodes.linkPreview.create({ url })
            tr.insert(previewPos, preview)
            const previewEnd = previewPos + preview.nodeSize
            const previewEndsMemo = previewEnd === tr.doc.content.size
            if (previewEndsMemo) {
              tr.insert(previewEnd, schema.nodes.paragraph.create())
            }
            view.dispatch(tr.scrollIntoView())
            void fetchLinkPreviewOrUrlOnly(url).then((found) => fillUrlOnlyPreviews(editor, { ...found, url }))
            return true
          },
        },
      }),
    ]
  },
})
