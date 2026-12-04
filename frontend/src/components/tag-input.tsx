import { useQuery } from '@tanstack/react-query'
import { Plus, X } from 'lucide-react'
import { useState, type KeyboardEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { tagsQuery } from '@/api/cards'
import { Button } from '@/components/ui/button'

/** 전에 쓴 태그를 한 번에 이만큼까지 보인다(많이 쓴 것부터). */
const MAX_SUGGESTIONS = 10

interface TagInputProps {
  /** 붙인 태그(붙인 차례) */
  tags: string[]
  onChange: (tags: string[]) => void
}

/**
 * 영감 카드의 태그 붙이기와 떼기. 태그를 치고 Enter(또는 쉼표, 붙이기 단추)로 붙이고, 태그 옆 X로 뗀다.
 * 서버처럼 앞뒤 공백을 지우고, 이미 붙은 태그는 다시 붙이지 않는다.
 * 태그 칸에 있는 동안 전에 쓴 태그(`GET /api/tags`) 가운데 친 글자가 든 것을 보이고, 누르면 붙인다.
 */
export function TagInput({ tags, onChange }: TagInputProps) {
  const { t } = useTranslation()
  const [text, setText] = useState('')
  const [focused, setFocused] = useState(false)
  const used = useQuery(tagsQuery()).data ?? []
  const word = text.trim().toLowerCase()
  const suggestions = used
    .filter((tag) => !tags.includes(tag) && tag.toLowerCase().includes(word))
    .slice(0, MAX_SUGGESTIONS)

  function add(words: string[]) {
    const next = [...tags]
    for (const word of words) {
      const tag = word.trim()
      if (tag !== '' && !next.includes(tag)) next.push(tag)
    }
    if (next.length !== tags.length) onChange(next)
  }

  function commit() {
    add([text])
    setText('')
  }

  // 쉼표를 치면 그 앞까지를 붙인다(붙여 넣은 "a, b, c"도).
  function changeText(value: string) {
    if (!value.includes(',')) {
      setText(value)
      return
    }
    const words = value.split(',')
    const rest = words.pop() ?? ''
    add(words)
    setText(rest)
  }

  function onKeyDown(e: KeyboardEvent<HTMLInputElement>) {
    // 한글을 조합하는 중의 Enter는 조합을 끝내는 것이다. 태그는 조합이 끝난 뒤의 Enter로 붙인다.
    if (e.key !== 'Enter' || e.nativeEvent.isComposing) return
    e.preventDefault()
    commit()
  }

  return (
    <div className="flex flex-wrap items-center gap-1.5">
      <ul aria-label={t('cardEdit.tags.list')} className="flex flex-wrap items-center gap-1.5">
        {tags.map((tag) => (
          <li
            key={tag}
            className="flex items-center gap-0.5 rounded-md bg-secondary py-0.5 pr-0.5 pl-2 text-sm text-secondary-foreground"
          >
            {tag}
            <Button
              variant="ghost"
              size="icon-xs"
              aria-label={t('cardEdit.tags.remove', { tag })}
              onClick={() => onChange(tags.filter((other) => other !== tag))}
            >
              <X />
            </Button>
          </li>
        ))}
      </ul>
      <div className="flex min-w-32 flex-1 items-center gap-1">
        <input
          aria-label={t('cardEdit.tags.label')}
          placeholder={t('cardEdit.tags.placeholder')}
          enterKeyHint="enter"
          className="min-w-0 flex-1 bg-transparent py-1 text-sm outline-none placeholder:text-muted-foreground"
          value={text}
          onChange={(e) => changeText(e.target.value)}
          onKeyDown={onKeyDown}
          onFocus={() => setFocused(true)}
          onBlur={() => {
            setFocused(false)
            commit()
          }}
        />
        {text.trim() !== '' && (
          <Button variant="ghost" size="icon-sm" aria-label={t('cardEdit.tags.add')} onClick={commit}>
            <Plus />
          </Button>
        )}
      </div>
      {focused && suggestions.length > 0 && (
        <ul aria-label={t('cardEdit.tags.used')} className="flex basis-full flex-wrap gap-1.5">
          {suggestions.map((tag) => (
            <li key={tag}>
              {/* 누를 때 태그 칸이 포커스를 잃지 않게 한다(잃으면 치던 글자가 태그로 붙는다). */}
              <Button
                variant="outline"
                size="xs"
                onMouseDown={(e) => e.preventDefault()}
                onClick={() => {
                  add([tag])
                  setText('')
                }}
              >
                {tag}
              </Button>
            </li>
          ))}
        </ul>
      )}
    </div>
  )
}
