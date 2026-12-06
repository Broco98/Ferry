import { Extension, type Editor, type JSONContent } from '@tiptap/core'
import type { EditorState } from '@tiptap/pm/state'
import { Plugin, PluginKey } from '@tiptap/pm/state'
import { Decoration, DecorationSet } from '@tiptap/pm/view'
import { uploadImage } from '@/api/images'
import type { UploadedImage } from '@/api/types/UploadedImage'
import { shrinkImage } from '@/lib/shrink-image'

type Action = { add: { id: number; pos: number }[] } | { remove: number }

interface PlaceholderSpec {
  uploadId: number
}

const key = new PluginKey<DecorationSet>('imageUploads')

export interface ImageUploadsOptions {
  label: string
}

export const ImageUploads = Extension.create<ImageUploadsOptions>({
  name: 'imageUploads',

  addOptions() {
    return { label: '' }
  },

  addProseMirrorPlugins() {
    const label = this.options.label
    return [
      new Plugin<DecorationSet>({
        key,
        state: {
          init: () => DecorationSet.empty,
          apply(tr, set) {
            let next = set.map(tr.mapping, tr.doc)
            const action = tr.getMeta(key) as Action | undefined
            if (action && 'add' in action) {
              const widgets = action.add.map(({ id, pos }) =>
                Decoration.widget(pos, () => placeholder(label), { uploadId: id } satisfies PlaceholderSpec),
              )
              next = next.add(tr.doc, widgets)
            } else if (action && 'remove' in action) {
              next = next.remove(next.find(undefined, undefined, (spec) => spec.uploadId === action.remove))
            }
            return next
          },
        },
        props: {
          decorations: (state) => key.getState(state),
        },
      }),
    ]
  },
})

function placeholder(label: string): HTMLElement {
  const box = document.createElement('div')
  box.className = 'ferry-image-uploading'
  box.contentEditable = 'false'
  box.setAttribute('role', 'status')
  box.textContent = label
  return box
}

function placeholderPos(state: EditorState, id: number): number | null {
  const found = key.getState(state)?.find(undefined, undefined, (spec) => spec.uploadId === id) ?? []
  return found[0]?.from ?? null
}

export function imagePosition(state: EditorState, { atEnd }: { atEnd: boolean }): number {
  if (atEnd) return state.doc.content.size
  const { $from, to } = state.selection
  const selectionIsBetweenTopBlocks = $from.depth === 0
  if (selectionIsBetweenTopBlocks) return to
  const cursorInEmptyTopBlock = $from.node(1).content.size === 0
  return cursorInEmptyTopBlock ? $from.before(1) : $from.after(1)
}

let nextUploadId = 0

export interface UploadImagesOptions {
  at: number
  node: (image: UploadedImage) => JSONContent
  onError: (error: unknown) => void
}

export async function uploadImages(editor: Editor, files: File[], { at, node, onError }: UploadImagesOptions) {
  const ids = files.map(() => ++nextUploadId)
  editor.view.dispatch(editor.state.tr.setMeta(key, { add: ids.map((id) => ({ id, pos: at })) } satisfies Action))

  for (const [i, file] of files.entries()) {
    const id = ids[i]
    let image: UploadedImage | null = null
    try {
      image = await uploadImage(await shrinkImage(file))
    } catch (e) {
      onError(e)
    }
    if (editor.isDestroyed) return
    const pos = placeholderPos(editor.state, id)
    const tr = editor.state.tr.setMeta(key, { remove: id } satisfies Action)
    if (image && pos !== null) {
      tr.insert(pos, editor.schema.nodeFromJSON(node(image)))
    }
    editor.view.dispatch(tr)
  }
}
