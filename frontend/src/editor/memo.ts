import type { Extensions, JSONContent } from '@tiptap/core'
import Image from '@tiptap/extension-image'
import { Placeholder } from '@tiptap/extensions'
import StarterKit from '@tiptap/starter-kit'
import type { UploadedImage } from '@/api/types/UploadedImage'
import { ImageUploads } from './image-upload'
import { isWebLink, LinkPreview } from './link-preview'

const MemoImage = Image.extend({
  parseHTML() {
    return [{ tag: 'img[src^="/media/"]' }]
  },
}).configure({ inline: false })

export function memoExtensions({ placeholder, uploading }: { placeholder: string; uploading: string }): Extensions {
  return [
    StarterKit.configure({
      blockquote: false,
      bold: false,
      bulletList: false,
      code: false,
      codeBlock: false,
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
      underline: false,
    }),
    MemoImage,
    ImageUploads.configure({ label: uploading }),
    Placeholder.configure({ placeholder }),
    LinkPreview,
  ]
}

export function memoImage(image: UploadedImage): JSONContent {
  return { type: 'image', attrs: { src: image.url, width: image.width, height: image.height } }
}

export function emptyMemo(): JSONContent {
  return { type: 'doc', content: [{ type: 'paragraph' }] }
}

export function isMemoEmpty(doc: JSONContent): boolean {
  const hasContent = (node: JSONContent): boolean =>
    (node.type === 'text' && (node.text ?? '').trim() !== '') ||
    node.type === 'linkPreview' ||
    node.type === 'image' ||
    (node.content ?? []).some(hasContent)
  return !hasContent(doc)
}
