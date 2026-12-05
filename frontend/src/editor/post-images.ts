import { Extension, type Editor } from '@tiptap/core'
import { FileHandler } from '@tiptap/extension-file-handler'
import type { EditorState } from '@tiptap/pm/state'
import { figureNode } from './figure'
import { imagePosition, ImageUploads, uploadImages } from './image-upload'

// 글에 그림 넣기(#25): 끌어다 놓기, 붙여 넣기(@tiptap/extension-file-handler), / 메뉴의 그림 고르기(pickImages).
// 줄이기·올리기·자리 표시는 카드 메모와 같다(image-upload.ts). 넣는 노드는 캡션 있는 그림(figure.tsx)이다.
//
// 그림은 맨 위 블록 사이에만 놓인다(figure.tsx). 그래서 넣는 자리는 언제나 맨 위 블록의 앞이나 뒤다.
//   - 끌어다 놓기: 놓은 블록의 맨 앞에 놓으면 그 블록 앞, 그 밖에는 그 블록 뒤
//   - 붙여 넣기, / 메뉴: 커서가 있는 블록 뒤(빈 문단이면 그 자리. imagePosition)

declare module '@tiptap/core' {
  interface Commands<ReturnType> {
    postImages: {
      /** 파일 고르기를 열고, 고른 사진을 커서가 있는 블록 뒤에 넣는다. 커서가 맨 위 블록 안에 있을 때만 된다. */
      pickImages: () => ReturnType
    }
  }
}

export interface PostImagesOptions {
  /** 올리는 동안 자리 표시에 보일 글(예: "사진을 올리는 중…") */
  uploading: string
  /** 사진을 넣기 시작했다(앞의 알림을 지울 때). */
  onStart: () => void
  /** 한 장을 넣지 못했다: 브라우저가 읽지 못함(UnreadableImageError), 서버가 거절함(ApiError), 네트워크 오류. */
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
          // 다른 프로그램(워드 등)에서 복사한 글은 그 모습을 찍은 그림을 함께 담아 온다. 글이 있으면 글만 붙여 넣는다
          // (FileHandler는 HTML이 있으면 ProseMirror가 HTML도 붙여 넣게 둔다).
          if (hasText(html ?? '')) return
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
          // 목록·인용·표 칸 안에서는 고르지 않는다(그곳에는 그림을 둘 수 없다).
          if (state.selection.$from.depth > 1) return false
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

/** 사진들을 줄이고 올려 `at` 자리에 캡션 없는 그림으로 넣는다. */
function insertImages(editor: Editor, files: File[], at: number, { onStart, onError }: PostImagesOptions) {
  onStart()
  void uploadImages(editor, files, { at, node: figureNode, onError })
}

/** 끌어다 놓은 자리(pos)에서 그림을 넣을 맨 위 블록 사이의 자리. */
function dropPosition(state: EditorState, pos: number): number {
  const $pos = state.doc.resolve(pos)
  if ($pos.depth === 0) return pos
  return $pos.start(1) === pos ? $pos.before(1) : $pos.after(1)
}

/** 붙여 넣은 HTML에 글자가 있는가(그림만 있거나 비었으면 false). */
function hasText(html: string): boolean {
  if (html.trim() === '') return false
  return (new DOMParser().parseFromString(html, 'text/html').body.textContent ?? '').trim() !== ''
}

let picker: HTMLInputElement | null = null

/** 사진 고르기(휴대폰은 사진 찍기·사진 보관함)를 연다. 사용자의 입력(키, 누르기)을 처리하는 중에 불러야 열린다. */
function chooseImages(onChoose: (files: File[]) => void) {
  // 문서에 붙어 있어야 iOS Safari가 change를 보낸다. 하나를 만들어 다시 쓴다.
  if (!picker) {
    picker = document.createElement('input')
    picker.type = 'file'
    picker.accept = 'image/*'
    picker.multiple = true
    picker.hidden = true
    document.body.append(picker)
  }
  const input = picker
  input.value = ''
  input.onchange = () => {
    const files = Array.from(input.files ?? [])
    input.value = ''
    if (files.length > 0) onChoose(files)
  }
  input.click()
}
