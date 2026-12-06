import { Extension, type ChainedCommands, type Editor } from '@tiptap/core'
import { PluginKey, type EditorState } from '@tiptap/pm/state'
import { ReactRenderer } from '@tiptap/react'
import Suggestion, { type SuggestionProps } from '@tiptap/suggestion'
import {
  Heading1,
  Heading2,
  Heading3,
  ImagePlus,
  Lightbulb,
  List,
  ListOrdered,
  Minus,
  Pilcrow,
  SquareCode,
  Table,
  TextQuote,
  type LucideIcon,
} from 'lucide-react'
import { useEffect, useImperativeHandle, useState, type MouseEvent, type Ref } from 'react'
import { useTranslation } from 'react-i18next'
import { Command, CommandEmpty, CommandItem, CommandList } from '@/components/ui/command'
import i18n from '@/i18n'
import type { ko } from '@/i18n/ko'

type BlockId = keyof typeof ko.postEdit.blocks

interface BlockChoice {
  id: BlockId
  icon: LucideIcon
  englishAliases: string[]
  insert: (chain: ChainedCommands) => ChainedCommands
}

const BLOCK_CHOICES: BlockChoice[] = [
  { id: 'paragraph', icon: Pilcrow, englishAliases: ['text', 'paragraph'], insert: (c) => c.setParagraph() },
  { id: 'heading1', icon: Heading1, englishAliases: ['h1', 'heading1'], insert: (c) => c.setHeading({ level: 1 }) },
  { id: 'heading2', icon: Heading2, englishAliases: ['h2', 'heading2'], insert: (c) => c.setHeading({ level: 2 }) },
  { id: 'heading3', icon: Heading3, englishAliases: ['h3', 'heading3'], insert: (c) => c.setHeading({ level: 3 }) },
  { id: 'bulletList', icon: List, englishAliases: ['ul', 'bullet', 'list'], insert: (c) => c.toggleBulletList() },
  { id: 'orderedList', icon: ListOrdered, englishAliases: ['ol', 'number', 'list'], insert: (c) => c.toggleOrderedList() },
  { id: 'blockquote', icon: TextQuote, englishAliases: ['quote', 'blockquote'], insert: (c) => c.setBlockquote() },
  { id: 'callout', icon: Lightbulb, englishAliases: ['callout', 'note'], insert: (c) => c.setCallout() },
  { id: 'codeBlock', icon: SquareCode, englishAliases: ['code', 'pre'], insert: (c) => c.setCodeBlock() },
  { id: 'horizontalRule', icon: Minus, englishAliases: ['hr', 'divider', 'line'], insert: (c) => c.setHorizontalRule() },
  {
    id: 'table',
    icon: Table,
    englishAliases: ['table'],
    insert: (c) => c.insertTable({ rows: 3, cols: 3, withHeaderRow: true }),
  },
  {
    id: 'figure',
    icon: ImagePlus,
    englishAliases: ['image', 'img', 'photo', 'picture', 'figure'],
    insert: (c) => c.pickImages(),
  },
]

function withoutSpacesLowercased(text: string): string {
  return text.replace(/\s+/g, '').toLowerCase()
}

function matches(choice: BlockChoice, query: string): boolean {
  const q = withoutSpacesLowercased(query)
  const names = [
    i18n.t(`postEdit.blocks.${choice.id}`),
    ...i18n.t(`postEdit.blockAliases.${choice.id}`).split(' '),
    ...choice.englishAliases,
  ]
  return names.some((name) => name !== '' && withoutSpacesLowercased(name).includes(q))
}

function isInCode(state: EditorState, pos: number): boolean {
  return Boolean(state.doc.resolve(pos).parent.type.spec.code)
}

function canInsertHere(editor: Editor, choice: BlockChoice): boolean {
  return choice.insert(editor.can().chain()).run()
}

const slashKey = new PluginKey('slashCommand')

export const SlashCommand = Extension.create({
  name: 'slashCommand',

  addProseMirrorPlugins() {
    return [
      Suggestion<BlockChoice, BlockChoice>({
        editor: this.editor,
        pluginKey: slashKey,
        char: '/',
        allow: ({ state, range }) => !isInCode(state, range.from),
        items: ({ editor, query }) =>
          BLOCK_CHOICES.filter((choice) => matches(choice, query) && canInsertHere(editor, choice)),
        command: ({ editor, range, props }) => {
          props.insert(editor.chain().focus().deleteRange(range)).run()
        },
        render: () => {
          let renderer: ReactRenderer<SlashMenuHandle, SlashMenuProps> | undefined
          let unmount: (() => void) | undefined
          return {
            onStart: (props) => {
              renderer = new ReactRenderer(SlashMenu, { props, editor: props.editor, className: 'z-50' })
              unmount = props.mount(renderer.element)
            },
            onUpdate: (props) => renderer?.updateProps(props),
            onKeyDown: ({ event }) => renderer?.ref?.onKeyDown(event) ?? false,
            onExit: () => {
              unmount?.()
              renderer?.destroy()
              renderer = undefined
            },
          }
        },
      }),
    ]
  },
})

type SlashMenuProps = SuggestionProps<BlockChoice, BlockChoice>

interface SlashMenuHandle {
  onKeyDown: (event: KeyboardEvent) => boolean
}

function SlashMenu({ items, command, ref }: SlashMenuProps & { ref?: Ref<SlashMenuHandle> }) {
  const { t } = useTranslation()
  const [selected, setSelected] = useState(0)
  useEffect(() => setSelected(0), [items])

  useImperativeHandle(
    ref,
    () => ({
      onKeyDown: (event) => {
        if (items.length === 0) return false
        switch (event.key) {
          case 'ArrowDown':
            setSelected((i) => (i + 1) % items.length)
            return true
          case 'ArrowUp':
            setSelected((i) => (i + items.length - 1) % items.length)
            return true
          case 'Enter':
            command(items[Math.min(selected, items.length - 1)])
            return true
          default:
            return false
        }
      },
    }),
    [items, selected, command],
  )

  useEffect(() => {
    document.querySelector('[data-slash-menu] [data-selected=true]')?.scrollIntoView({ block: 'nearest' })
  }, [selected])

  const keepEditorFocus = (e: MouseEvent) => e.preventDefault()

  return (
    <Command
      data-slash-menu
      label={t('postEdit.slash.label')}
      shouldFilter={false}
      value={items[selected]?.id ?? ''}
      onValueChange={(id) => setSelected(Math.max(0, items.findIndex((item) => item.id === id)))}
      onMouseDown={keepEditorFocus}
      className="h-auto w-56 border shadow-md"
    >
      <CommandList>
        <CommandEmpty>{t('postEdit.slash.empty')}</CommandEmpty>
        {items.map((item) => (
          <CommandItem key={item.id} value={item.id} onSelect={() => command(item)}>
            <item.icon />
            {t(`postEdit.blocks.${item.id}`)}
          </CommandItem>
        ))}
      </CommandList>
    </Command>
  )
}
