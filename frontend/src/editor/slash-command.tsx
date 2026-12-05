import { Extension, type ChainedCommands } from '@tiptap/core'
import { PluginKey } from '@tiptap/pm/state'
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
import { useEffect, useImperativeHandle, useState, type Ref } from 'react'
import { useTranslation } from 'react-i18next'
import { Command, CommandEmpty, CommandItem, CommandList } from '@/components/ui/command'
import i18n from '@/i18n'
import type { ko } from '@/i18n/ko'

// `/` 메뉴(@tiptap/suggestion + shadcn Command). `/`를 치면 블록 목록이 뜨고, 이어 친 말로 거른다.
// 메뉴의 블록은 post-extensions.ts에서 켠 블록이다. 블록을 더하면 여기에도 한 줄 더한다.

type BlockId = keyof typeof ko.postEdit.blocks

interface BlockChoice {
  id: BlockId
  icon: LucideIcon
  /** 거를 때 쓰는 영어 별명. 화면 말의 이름과 별명은 ko.postEdit.blocks와 ko.postEdit.blockAliases에서 온다. */
  aliases: string[]
  /** `/`와 거른 말을 지운 뒤에 이어 붙일 명령 */
  insert: (chain: ChainedCommands) => ChainedCommands
}

const BLOCK_CHOICES: BlockChoice[] = [
  { id: 'paragraph', icon: Pilcrow, aliases: ['text', 'paragraph'], insert: (c) => c.setParagraph() },
  { id: 'heading1', icon: Heading1, aliases: ['h1', 'heading1'], insert: (c) => c.setHeading({ level: 1 }) },
  { id: 'heading2', icon: Heading2, aliases: ['h2', 'heading2'], insert: (c) => c.setHeading({ level: 2 }) },
  { id: 'heading3', icon: Heading3, aliases: ['h3', 'heading3'], insert: (c) => c.setHeading({ level: 3 }) },
  { id: 'bulletList', icon: List, aliases: ['ul', 'bullet', 'list'], insert: (c) => c.toggleBulletList() },
  { id: 'orderedList', icon: ListOrdered, aliases: ['ol', 'number', 'list'], insert: (c) => c.toggleOrderedList() },
  { id: 'blockquote', icon: TextQuote, aliases: ['quote', 'blockquote'], insert: (c) => c.setBlockquote() },
  { id: 'callout', icon: Lightbulb, aliases: ['callout', 'note'], insert: (c) => c.setCallout() },
  { id: 'codeBlock', icon: SquareCode, aliases: ['code', 'pre'], insert: (c) => c.setCodeBlock() },
  { id: 'horizontalRule', icon: Minus, aliases: ['hr', 'divider', 'line'], insert: (c) => c.setHorizontalRule() },
  {
    id: 'table',
    icon: Table,
    aliases: ['table'],
    insert: (c) => c.insertTable({ rows: 3, cols: 3, withHeaderRow: true }),
  },
  // 파일 고르기를 열고, 고른 사진을 올려 넣는다(post-images.ts).
  {
    id: 'figure',
    icon: ImagePlus,
    aliases: ['image', 'img', 'photo', 'picture', 'figure'],
    insert: (c) => c.pickImages(),
  },
]

/** 띄어쓰기를 빼고 소문자로: "제목2"가 "제목 2"에, "H1"이 "h1"에 맞는다. */
function normalize(text: string): string {
  return text.replace(/\s+/g, '').toLowerCase()
}

function matches(choice: BlockChoice, query: string): boolean {
  const q = normalize(query)
  const names = [
    i18n.t(`postEdit.blocks.${choice.id}`),
    ...i18n.t(`postEdit.blockAliases.${choice.id}`).split(' '),
    ...choice.aliases,
  ]
  return names.some((name) => name !== '' && normalize(name).includes(q))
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
        // 코드 블록 안의 /는 그냥 글자다.
        allow: ({ state, range }) => !state.doc.resolve(range.from).parent.type.spec.code,
        // 지금 자리에 넣을 수 있는 블록만 보인다(예: 표 칸 안에는 목록·제목·표를 넣을 수 없다).
        items: ({ editor, query }) =>
          BLOCK_CHOICES.filter((choice) => matches(choice, query) && choice.insert(editor.can().chain()).run()),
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
  // 거른 목록이 바뀌면 첫 항목을 고른다.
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

  // 고른 항목이 목록 밖에 있으면 보이게 굴린다.
  useEffect(() => {
    document.querySelector('[data-slash-menu] [data-selected=true]')?.scrollIntoView({ block: 'nearest' })
  }, [selected])

  return (
    <Command
      data-slash-menu
      label={t('postEdit.slash.label')}
      shouldFilter={false}
      value={items[selected]?.id ?? ''}
      onValueChange={(id) => setSelected(Math.max(0, items.findIndex((item) => item.id === id)))}
      // 메뉴를 눌러도 에디터가 포커스를 잃지 않게 한다.
      onMouseDown={(e) => e.preventDefault()}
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
