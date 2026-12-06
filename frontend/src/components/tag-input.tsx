import { useQuery } from '@tanstack/react-query'
import { Plus, X } from 'lucide-react'
import { useState, type KeyboardEvent, type MouseEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { tagsQuery } from '@/api/cards'
import { Button } from '@/components/ui/button'

const MAX_SUGGESTIONS = 10

interface TagInputProps {
  tags: string[]
  onChange: (tags: string[]) => void
}

function preventBlurCommit(e: MouseEvent) {
  e.preventDefault()
}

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
    const enterOnlyEndsComposition = e.nativeEvent.isComposing
    if (e.key !== 'Enter' || enterOnlyEndsComposition) return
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
              <Button
                variant="outline"
                size="xs"
                onMouseDown={preventBlurCommit}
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
