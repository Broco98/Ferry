import type { Node as ProseMirrorNode } from '@tiptap/pm/model'
import { Plugin, PluginKey } from '@tiptap/pm/state'
import { Decoration, DecorationSet } from '@tiptap/pm/view'
import type { LanguageFn } from 'highlight.js'
import bash from 'highlight.js/lib/languages/bash'
import c from 'highlight.js/lib/languages/c'
import cpp from 'highlight.js/lib/languages/cpp'
import csharp from 'highlight.js/lib/languages/csharp'
import css from 'highlight.js/lib/languages/css'
import diff from 'highlight.js/lib/languages/diff'
import go from 'highlight.js/lib/languages/go'
import ini from 'highlight.js/lib/languages/ini'
import java from 'highlight.js/lib/languages/java'
import javascript from 'highlight.js/lib/languages/javascript'
import json from 'highlight.js/lib/languages/json'
import kotlin from 'highlight.js/lib/languages/kotlin'
import markdown from 'highlight.js/lib/languages/markdown'
import python from 'highlight.js/lib/languages/python'
import ruby from 'highlight.js/lib/languages/ruby'
import rust from 'highlight.js/lib/languages/rust'
import sql from 'highlight.js/lib/languages/sql'
import swift from 'highlight.js/lib/languages/swift'
import typescript from 'highlight.js/lib/languages/typescript'
import xml from 'highlight.js/lib/languages/xml'
import yaml from 'highlight.js/lib/languages/yaml'
import { createLowlight } from 'lowlight'
import { CODE_LANGUAGES, type CodeLanguage } from './code-languages'

const GRAMMAR_BY_LANGUAGE: Record<CodeLanguage, LanguageFn> = {
  bash,
  c,
  cpp,
  csharp,
  css,
  diff,
  go,
  html: xml,
  java,
  javascript,
  json,
  kotlin,
  markdown,
  python,
  ruby,
  rust,
  sql,
  swift,
  toml: ini,
  typescript,
  yaml,
}

const lowlight = createLowlight(GRAMMAR_BY_LANGUAGE)

type TokenKind =
  | 'keyword'
  | 'string'
  | 'comment'
  | 'function'
  | 'type'
  | 'variable'
  | 'number'
  | 'constant'
  | 'property'
  | 'tag'
  | 'meta'
  | 'heading'
  | 'inserted'
  | 'deleted'

const PLAIN = 'plain'

const KIND_BY_SCOPE: Partial<Record<string, TokenKind | typeof PLAIN>> = {
  keyword: 'keyword',
  doctag: 'keyword',
  'template-tag': 'keyword',
  built_in: 'function',
  type: 'type',
  number: 'number',
  literal: 'constant',
  symbol: 'constant',
  string: 'string',
  regexp: 'string',
  code: 'string',
  subst: PLAIN,
  'template-variable': 'variable',
  attr: 'property',
  attribute: 'property',
  property: 'property',
  'selector-class': 'property',
  'selector-id': 'property',
  'selector-attr': 'property',
  'selector-pseudo': 'property',
  name: 'tag',
  'selector-tag': 'tag',
  meta: 'meta',
  section: 'heading',
  addition: 'inserted',
  deletion: 'deleted',
  comment: 'comment',
}

const SCOPE_PREFIX = 'hljs-'

type Highlighted = ReturnType<typeof lowlight.highlight>
type HighlightedNode = Highlighted['children'][number]
type Scope = { name: string; subScopes: string[] }

interface KindRange {
  from: number
  to: number
  kind: TokenKind
}

function isCodeLanguage(language: unknown): language is CodeLanguage {
  return (CODE_LANGUAGES as readonly unknown[]).includes(language)
}

function scopeOf(classes: unknown): Scope {
  const names = Array.isArray(classes) ? classes.map(String) : []
  const [first = '', ...subScopes] = names
  return { name: first.startsWith(SCOPE_PREFIX) ? first.slice(SCOPE_PREFIX.length) : '', subScopes }
}

function titleKind(scope: Scope, outer: Scope[]): TokenKind {
  if (scope.subScopes.includes('function_')) return 'function'
  if (scope.subScopes.includes('class_')) return 'type'
  return outer.some((s) => s.name === 'function') ? 'function' : 'type'
}

function variableKind(scope: Scope): TokenKind {
  if (scope.subScopes.includes('language_')) return 'keyword'
  if (scope.subScopes.includes('constant_')) return 'constant'
  return 'variable'
}

function kindOf(scopes: Scope[]): TokenKind | undefined {
  for (let depth = scopes.length - 1; depth >= 0; depth--) {
    const scope = scopes[depth]
    const outer = scopes.slice(0, depth)
    if (scope.name === 'title') return titleKind(scope, outer)
    if (scope.name === 'variable') return variableKind(scope)
    const kind = KIND_BY_SCOPE[scope.name]
    if (kind === PLAIN) return undefined
    if (kind === 'keyword' && outer.some((s) => s.name === 'literal')) return 'constant'
    if (kind) return kind
  }
  return undefined
}

function kindRanges(language: CodeLanguage, text: string): KindRange[] {
  const ranges: KindRange[] = []
  let offset = 0
  const visit = (nodes: HighlightedNode[], scopes: Scope[]) => {
    for (const node of nodes) {
      if (node.type === 'text') {
        const from = offset
        offset += node.value.length
        const kind = kindOf(scopes)
        if (!kind) continue
        const last = ranges.at(-1)
        if (last && last.kind === kind && last.to === from) last.to = offset
        else ranges.push({ from, to: offset, kind })
      } else if (node.type === 'element') {
        visit(node.children, [...scopes, scopeOf(node.properties.className)])
      }
    }
  }
  visit(lowlight.highlight(language, text).children, [])
  return ranges
}

const rangesByCodeBlock = new WeakMap<ProseMirrorNode, KindRange[]>()

function rangesOf(codeBlock: ProseMirrorNode): KindRange[] {
  const cached = rangesByCodeBlock.get(codeBlock)
  if (cached) return cached
  const language: unknown = codeBlock.attrs.language
  const ranges = isCodeLanguage(language) ? kindRanges(language, codeBlock.textContent) : []
  rangesByCodeBlock.set(codeBlock, ranges)
  return ranges
}

function decorations(doc: ProseMirrorNode, codeBlockName: string): DecorationSet {
  const found: Decoration[] = []
  doc.descendants((node, position) => {
    if (node.type.name !== codeBlockName) return !node.isTextblock
    const start = position + 1
    for (const range of rangesOf(node)) {
      found.push(Decoration.inline(start + range.from, start + range.to, { class: `hl-${range.kind}` }))
    }
    return false
  })
  return DecorationSet.create(doc, found)
}

const codeHighlightKey = new PluginKey<DecorationSet>('codeHighlight')

export function codeHighlight(codeBlockName: string): Plugin<DecorationSet> {
  return new Plugin<DecorationSet>({
    key: codeHighlightKey,
    state: {
      init: (_, { doc }) => decorations(doc, codeBlockName),
      apply: (transaction, previous) =>
        transaction.docChanged ? decorations(transaction.doc, codeBlockName) : previous,
    },
    props: {
      decorations: (state) => codeHighlightKey.getState(state),
    },
  })
}
