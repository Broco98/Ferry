import { Plus, X } from 'lucide-react'
import { useState, type KeyboardEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'

interface TagInputProps {
  /** 붙인 태그(붙인 차례) */
  tags: string[]
  onChange: (tags: string[]) => void
}

/**
 * 영감 카드의 태그 붙이기와 떼기. 태그를 치고 Enter(또는 쉼표, 붙이기 단추)로 붙이고, 태그 옆 X로 뗀다.
 * 서버처럼 앞뒤 공백을 지우고, 이미 붙은 태그는 다시 붙이지 않는다.
 * 전에 쓴 태그 고르기(스펙 스토리 14, `GET /api/tags`)는 여기에 더한다.
 */
export function TagInput({ tags, onChange }: TagInputProps) {
  const { t } = useTranslation()
  const [text, setText] = useState('')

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
          onBlur={commit}
        />
        {text.trim() !== '' && (
          <Button variant="ghost" size="icon-sm" aria-label={t('cardEdit.tags.add')} onClick={commit}>
            <Plus />
          </Button>
        )}
      </div>
    </div>
  )
}
