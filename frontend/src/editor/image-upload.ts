import { Extension, type Editor, type JSONContent } from '@tiptap/core'
import type { EditorState } from '@tiptap/pm/state'
import { Plugin, PluginKey } from '@tiptap/pm/state'
import { Decoration, DecorationSet } from '@tiptap/pm/view'
import { uploadImage } from '@/api/images'
import type { UploadedImage } from '@/api/types/UploadedImage'
import { shrinkImage } from '@/lib/shrink-image'

// 에디터에 그림 넣기: 고른 파일을 브라우저에서 줄이고(lib/shrink-image.ts), 올리고(api/images.ts),
// 올리는 동안 문서의 그 자리에 자리 표시를 보이다가 받은 그림 노드로 바꾼다. 카드 메모(#20)와 글(#25)이 같이 쓴다.
//
// 자리 표시는 ProseMirror decoration이다. 문서(JSON)에 들어가지 않으므로 자동 저장이 자리 표시를 서버에 보내지 않는다.
// 올리는 동안 다른 곳을 고쳐도 자리 표시는 그 자리를 따라간다(트랜잭션마다 위치를 옮긴다). 자리 표시가 있던 곳을
// 지웠으면 그 그림은 넣지 않는다.

type Action = { add: { id: number; pos: number }[] } | { remove: number }

interface PlaceholderSpec {
  uploadId: number
}

const key = new PluginKey<DecorationSet>('imageUploads')

export interface ImageUploadsOptions {
  /** 자리 표시에 보일 글(예: "사진을 올리는 중…") */
  label: string
}

/** 그림을 올리는 동안의 자리 표시. 에디터 확장 목록에 넣어야 [uploadImages]를 쓸 수 있다. */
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

/**
 * 그림을 넣을 블록 사이의 자리. 그림은 블록이라 문단을 가르지 않고 문단 사이에 넣는다.
 *
 * - 커서가 있는 문단 바로 뒤. 커서가 빈 문단에 있으면 그 문단 자리(빈 문단은 그림 뒤에 남는다).
 * - 그림을 고른 상태(블록 사이)이면 그 뒤.
 * - `atEnd`이면 문서 끝. 한 번도 메모를 건드리지 않았으면 커서가 맨 앞에 있으므로 끝에 넣는다.
 */
export function imagePosition(state: EditorState, { atEnd }: { atEnd: boolean }): number {
  if (atEnd) return state.doc.content.size
  const { $from, to } = state.selection
  if ($from.depth === 0) return to
  return $from.node(1).content.size === 0 ? $from.before(1) : $from.after(1)
}

let nextUploadId = 0

export interface UploadImagesOptions {
  /** 넣을 자리([imagePosition]). 여러 장이면 고른 차례대로 이 자리부터 잇따라 넣는다. */
  at: number
  /** 올린 그림으로 넣을 노드(카드 메모는 `image`). */
  node: (image: UploadedImage) => JSONContent
  /** 한 장을 넣지 못했다: 브라우저가 읽지 못함(UnreadableImageError), 서버가 거절함(ApiError), 네트워크 오류. */
  onError: (error: unknown) => void
}

/** 고른 파일들을 줄이고 올려 `at` 자리에 차례로 넣는다. 올리는 동안 자리 표시가 보인다. */
export async function uploadImages(editor: Editor, files: File[], { at, node, onError }: UploadImagesOptions) {
  const ids = files.map(() => ++nextUploadId)
  editor.view.dispatch(editor.state.tr.setMeta(key, { add: ids.map((id) => ({ id, pos: at })) } satisfies Action))

  // 한 장씩 차례로 올린다. 같은 자리의 자리 표시는 앞 그림을 넣으면 그 뒤로 밀리므로 고른 차례가 지켜진다.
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
