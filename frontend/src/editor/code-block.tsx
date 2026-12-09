import { CodeBlock } from '@tiptap/extension-code-block'
import { NodeViewContent, NodeViewWrapper, ReactNodeViewRenderer, type ReactNodeViewProps } from '@tiptap/react'
import { useTranslation } from 'react-i18next'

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

export const CodeBlockWithLanguage = CodeBlock.extend({
  addNodeView() {
    return ReactNodeViewRenderer(CodeBlockView)
  },
})

function CodeBlockView({ node, updateAttributes, editor }: ReactNodeViewProps) {
  const { t } = useTranslation()
  const language = typeof node.attrs.language === 'string' ? node.attrs.language : ''
  const unlistedLanguage = language !== '' && !(CODE_LANGUAGES as readonly string[]).includes(language)

  return (
    <NodeViewWrapper className="code-block" data-code-block="">
      <div contentEditable={false} className="code-block-language" data-code-head="">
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
          {unlistedLanguage && <option value={language}>{language}</option>}
        </select>
      </div>
      <pre>
        <NodeViewContent<'code'> as="code" />
      </pre>
    </NodeViewWrapper>
  )
}
