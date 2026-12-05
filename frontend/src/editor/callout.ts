import { mergeAttributes, Node } from '@tiptap/core'

declare module '@tiptap/core' {
  interface Commands<ReturnType> {
    callout: {
      /** 고른 블록을 콜아웃으로 감싼다. */
      setCallout: () => ReturnType
    }
  }
}

/**
 * 콜아웃: 눈에 띄게 둔 상자. Tiptap에 없어서 Ferry가 만든 노드다.
 * 서버 IR의 `Block::Callout`(JSON 이름 `callout`)과 짝이다. 문단만 담는다(인용과 같다).
 */
export const Callout = Node.create({
  name: 'callout',
  group: 'block',
  content: 'paragraph+',
  defining: true,

  parseHTML() {
    return [{ tag: 'aside[data-callout]' }]
  },

  renderHTML({ HTMLAttributes }) {
    return ['aside', mergeAttributes({ 'data-callout': '' }, HTMLAttributes), 0]
  },

  addCommands() {
    return {
      setCallout:
        () =>
        ({ commands }) =>
          commands.wrapIn(this.name),
    }
  },
})
