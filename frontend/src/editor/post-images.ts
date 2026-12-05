import { Extension, type Editor } from '@tiptap/core'
import { FileHandler } from '@tiptap/extension-file-handler'
import type { EditorState } from '@tiptap/pm/state'
import { figureNode } from './figure'
import { imagePosition, ImageUploads, uploadImages } from './image-upload'

declare module '@tiptap/core' {
  interface Commands<ReturnType> {
    postImages: {
      pickImages: () => ReturnType
    }
  }
}

export interface PostImagesOptions {
  uploading: string
  onStart: () => void
  onError: (error: unknown) => void
}

export const PostImages = Extension.create<PostImagesOptions>({
  name: 'postImages',

  addOptions() {
    return { uploading: '', onStart: () => {}, onError: () => {} }
  },

  addExtensions() {
    const { uploading } = this.options
    const insert = (editor: Editor, files: File[], at: number) => insertImages(editor, files, at, this.options)
    return [
      ImageUploads.configure({ label: uploading }),
      FileHandler.configure({
        onDrop: (editor, files, pos) => insert(editor, files, dropPosition(editor.state, pos)),
        onPaste: (editor, files, html) => {
          const filesAreSnapshotOfPastedText = hasText(html ?? '')
          if (filesAreSnapshotOfPastedText) return
          insert(editor, files, imagePosition(editor.state, { atEnd: false }))
        },
      }),
    ]
  },

  addCommands() {
    return {
      pickImages:
        () =>
        ({ editor, state, dispatch }) => {
          const cursorInsideNestedBlock = state.selection.$from.depth > 1
          if (cursorInsideNestedBlock) return false
          if (dispatch) {
            chooseImages((files) => {
              if (editor.isDestroyed) return
              insertImages(editor, files, imagePosition(editor.state, { atEnd: false }), this.options)
            })
          }
          return true
        },
    }
  },
})

function insertImages(editor: Editor, files: File[], at: number, { onStart, onError }: PostImagesOptions) {
  onStart()
  void uploadImages(editor, files, { at, node: figureNode, onError })
}

function dropPosition(state: EditorState, pos: number): number {
  const $pos = state.doc.resolve(pos)
  if ($pos.depth === 0) return pos
  const droppedAtStartOfTopBlock = $pos.start(1) === pos
  return droppedAtStartOfTopBlock ? $pos.before(1) : $pos.after(1)
}

function hasText(html: string): boolean {
  if (html.trim() === '') return false
  return (new DOMParser().parseFromString(html, 'text/html').body.textContent ?? '').trim() !== ''
}

let pickerAttachedToDocument: HTMLInputElement | null = null

function chooseImages(onChoose: (files: File[]) => void) {
  if (!pickerAttachedToDocument) {
    pickerAttachedToDocument = document.createElement('input')
    pickerAttachedToDocument.type = 'file'
    pickerAttachedToDocument.accept = 'image/*'
    pickerAttachedToDocument.multiple = true
    pickerAttachedToDocument.hidden = true
    document.body.append(pickerAttachedToDocument)
  }
  const input = pickerAttachedToDocument
  input.value = ''
  input.onchange = () => {
    const files = Array.from(input.files ?? [])
    input.value = ''
    if (files.length > 0) onChoose(files)
  }
  input.click()
}
