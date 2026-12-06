const directives = [
  (comment) => /^\s*@ts-expect-error\b/.test(comment.value),
  (comment) => /^\s*eslint-(disable|enable)\b/.test(comment.value),
  (comment) => comment.type === 'Line' && /^\/\s*<reference\s/.test(comment.value),
]

const isDirective = (comment) => directives.some((matches) => matches(comment))

const noComments = {
  meta: {
    type: 'problem',
    messages: {
      comment:
        'Ferry 코드에는 주석을 두지 않는다. 남길 까닭은 이름, 테스트 이름, docs, 커밋 메시지로 옮긴다(docs/agents/checks.md).',
    },
    schema: [],
  },
  create(context) {
    return {
      Program() {
        for (const comment of context.sourceCode.getAllComments()) {
          if (!isDirective(comment)) {
            context.report({ loc: comment.loc, messageId: 'comment' })
          }
        }
      },
    }
  },
}

export default {
  meta: { name: 'ferry' },
  rules: { 'no-comments': noComments },
}
