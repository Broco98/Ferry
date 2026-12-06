import { useMutation, useQueryClient, type QueryKey } from '@tanstack/react-query'
import { Link, useNavigate } from '@tanstack/react-router'
import { ArrowLeft } from 'lucide-react'
import { useState, type ReactNode } from 'react'
import { Button } from '@/components/ui/button'
import { useAutosave, type Autosave, type AutosaveStatus } from '@/hooks/use-autosave'

type ListPath = '/cards' | '/posts'

export function BackLink({ to, children }: { to: ListPath; children: ReactNode }) {
  return (
    <Button variant="ghost" size="sm" className="self-start" asChild>
      <Link to={to}>
        <ArrowLeft data-icon="inline-start" />
        {children}
      </Link>
    </Button>
  )
}

export function SaveStatus({ status, text }: { status: AutosaveStatus; text: string | null }) {
  const failed = status === 'error' || status === 'conflict'
  return (
    <span role="status" className={failed ? 'text-sm text-destructive' : 'text-sm text-muted-foreground'}>
      {text}
    </span>
  )
}

export function useReload<T>(initial: T): { value: T; key: number; load: (theirs: T) => void } {
  const [loaded, setLoaded] = useState<{ value: T; count: number } | null>(null)
  return {
    value: loaded ? loaded.value : initial,
    key: loaded?.count ?? 0,
    load: (theirs) => setLoaded((prev) => ({ value: theirs, count: (prev?.count ?? 0) + 1 })),
  }
}

export function useSavingAutosave<Draft, Saved>(
  save: (value: Draft, how: { keepalive: boolean }) => Promise<Saved | null>,
  onSaved: (saved: Saved) => void,
): Autosave<Draft, Saved> {
  const mutation = useMutation({
    mutationFn: ({ value, keepalive }: { value: Draft; keepalive: boolean }) => save(value, { keepalive }),
    onSuccess: (saved) => {
      if (saved !== null) onSaved(saved)
    },
  })
  return useAutosave<Draft, Saved>({
    save: async (value, how) => {
      await mutation.mutateAsync({ value, ...how })
    },
  })
}

export function useRemoveThenLeave({
  remove,
  queryKey,
  listKey,
  to,
}: {
  remove: () => Promise<void>
  queryKey: () => QueryKey
  listKey: QueryKey
  to: ListPath
}) {
  const queryClient = useQueryClient()
  const navigate = useNavigate()
  return useMutation({
    mutationFn: remove,
    onSuccess: async () => {
      queryClient.removeQueries({ queryKey: queryKey() })
      await queryClient.invalidateQueries({ queryKey: listKey })
      await navigate({ to })
    },
  })
}
