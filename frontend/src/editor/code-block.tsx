import { CodeBlock } from '@tiptap/extension-code-block'
import { NodeViewContent, NodeViewWrapper, ReactNodeViewRenderer, type ReactNodeViewProps } from '@tiptap/react'
import { useTranslation } from 'react-i18next'

/**
 * 코드 블록에서 고를 수 있는 언어 이름. 첫 버전은 색칠하지 않으므로 이름만 붙는다(글쓰기 화면과 공개 페이지 모두).
 * 서버는 언어 이름을 글자로만 받는다. 여기에 더하거나 빼도 서버를 고칠 일은 없다.
 */
export const CODE_LANGUAGES = [
  'bash',
  'c',
  'cpp',
  'csharp',
  'css',
  'diff',
  'go',
  'html',
  'java',
  'javascript',
  'json',
  'kotlin',
  'markdown',
  'python',
  'ruby',
  'rust',
  'sql',
  'swift',
  'toml',
  'typescript',
  'yaml',
] as const

/** 코드 블록 + 언어 고르기. JSON은 Tiptap codeBlock 그대로다(`language` attr, 서식 없는 글자). */
export const CodeBlockWithLanguage = CodeBlock.extend({
  addNodeView() {
    return ReactNodeViewRenderer(CodeBlockView)
  },
})

function CodeBlockView({ node, updateAttributes, editor }: ReactNodeViewProps) {
  const { t } = useTranslation()
  const language = typeof node.attrs.language === 'string' ? node.attrs.language : ''
  // 붙여 넣은 코드(<code class="language-…">)가 목록 밖의 이름을 가져올 수 있다. 그것도 고른 값으로 보인다.
  const known = (CODE_LANGUAGES as readonly string[]).includes(language)

  return (
    <NodeViewWrapper className="code-block">
      <div contentEditable={false} className="code-block-language">
        <select
          aria-label={t('postEdit.code.language')}
          value={language}
          disabled={!editor.isEditable}
          onChange={(e) => updateAttributes({ language: e.target.value || null })}
        >
          <option value="">{t('postEdit.code.plain')}</option>
          {CODE_LANGUAGES.map((name) => (
            <option key={name} value={name}>
              {name}
            </option>
          ))}
          {language && !known && <option value={language}>{language}</option>}
        </select>
      </div>
      <pre>
        <NodeViewContent<'code'> as="code" />
      </pre>
    </NodeViewWrapper>
  )
}
