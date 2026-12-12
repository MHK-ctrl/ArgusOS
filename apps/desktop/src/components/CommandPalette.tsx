import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { ArrowRight, FolderSearch, Loader2, Search } from 'lucide-react'
import { api, isDesktop } from '../lib/api'
import { SCREENS, type ScreenId } from '../lib/screens'
import { basename } from '../lib/format'
import type { SearchHit } from '../lib/types'

interface Item {
  id: string
  group: string
  label: string
  hint?: string
  run: () => void
}

export function CommandPalette({
  open,
  onClose,
  onNavigate,
  onIndexAll,
}: {
  open: boolean
  onClose: () => void
  onNavigate: (id: ScreenId) => void
  onIndexAll: () => void
}) {
  const [query, setQuery] = useState('')
  const [hits, setHits] = useState<SearchHit[]>([])
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [index, setIndex] = useState(0)
  const inputRef = useRef<HTMLInputElement>(null)
  const listRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    if (!open) return
    setQuery('')
    setHits([])
    setError(null)
    setIndex(0)
    const timer = window.setTimeout(() => inputRef.current?.focus(), 0)
    return () => window.clearTimeout(timer)
  }, [open])

  useEffect(() => {
    if (!open) return
    const trimmed = query.trim()
    if (trimmed.length < 2) {
      setHits([])
      setLoading(false)
      return
    }
    let cancelled = false
    setLoading(true)
    const timer = window.setTimeout(() => {
      api
        .search(trimmed, null, 6)
        .then((results) => {
          if (!cancelled) {
            setHits(results)
            setError(null)
          }
        })
        .catch((err: unknown) => {
          if (!cancelled) setError(err instanceof Error ? err.message : 'Search failed')
        })
        .finally(() => {
          if (!cancelled) setLoading(false)
        })
    }, 180)
    return () => {
      cancelled = true
      window.clearTimeout(timer)
    }
  }, [query, open])

  const close = useCallback(() => onClose(), [onClose])

  const items = useMemo<Item[]>(() => {
    const trimmed = query.trim().toLowerCase()
    const nav: Item[] = SCREENS.filter(
      (screen) => !trimmed || screen.label.toLowerCase().includes(trimmed) || screen.hint.toLowerCase().includes(trimmed),
    ).map((screen) => ({
      id: `nav:${screen.id}`,
      group: 'Navigate',
      label: screen.label,
      hint: screen.hint,
      run: () => {
        onNavigate(screen.id)
        close()
      },
    }))

    const actions: Item[] = []
    if (isDesktop) {
      actions.push({
        id: 'action:index',
        group: 'Actions',
        label: 'Re-index every approved folder',
        hint: 'Incremental · runs in the background',
        run: () => {
          onIndexAll()
          close()
        },
      })
    }
    const results: Item[] = hits.map((hit) => ({
      id: `hit:${hit.document.id}`,
      group: 'Files',
      label: basename(hit.document.name),
      hint: hit.document.relPath,
      run: () => {
        onNavigate('search')
        close()
      },
    }))
    return [...nav, ...actions, ...results]
  }, [query, hits, onNavigate, onIndexAll, close])

  useEffect(() => {
    setIndex((current) => (current >= items.length ? 0 : current))
  }, [items.length])

  useEffect(() => {
    if (!open) return
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        event.preventDefault()
        close()
      } else if (event.key === 'ArrowDown') {
        event.preventDefault()
        setIndex((current) => (items.length === 0 ? 0 : (current + 1) % items.length))
      } else if (event.key === 'ArrowUp') {
        event.preventDefault()
        setIndex((current) => (items.length === 0 ? 0 : (current - 1 + items.length) % items.length))
      } else if (event.key === 'Enter') {
        const item = items[index]
        if (item) {
          event.preventDefault()
          item.run()
        }
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [open, items, index, close])

  useEffect(() => {
    const active = listRef.current?.querySelector<HTMLElement>('[data-active="true"]')
    active?.scrollIntoView({ block: 'nearest' })
  }, [index])

  if (!open) return null

  let lastGroup = ''
  return (
    <div
      className="modal-backdrop"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) close()
      }}
    >
      <div className="palette" role="dialog" aria-modal="true" aria-label="Command palette">
        <div className="palette-search">
          <Search size={16} className="muted" aria-hidden />
          <input
            ref={inputRef}
            placeholder="Search files or jump to a section…"
            aria-label="Search files or commands"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
          />
          {loading ? <Loader2 size={14} className="muted" aria-hidden /> : null}
        </div>
        <div className="palette-results" ref={listRef} role="listbox" aria-label="Results">
          {error ? (
            <div className="palette-item muted" role="status">
              {error}
            </div>
          ) : null}
          {items.length === 0 ? (
            <div className="palette-item muted" role="status">
              <FolderSearch size={14} aria-hidden /> No commands or files match “{query}”.
            </div>
          ) : null}
          {items.map((item, itemIndex) => {
            const showGroup = item.group !== lastGroup
            lastGroup = item.group
            return (
              <div key={item.id}>
                {showGroup ? <div className="palette-group">{item.group}</div> : null}
                <div
                  className="palette-item"
                  role="option"
                  aria-selected={itemIndex === index}
                  data-active={itemIndex === index || undefined}
                  onMouseEnter={() => setIndex(itemIndex)}
                  onClick={item.run}
                >
                  <ArrowRight size={13} aria-hidden className="muted" />
                  <span className="truncate">{item.label}</span>
                  {item.hint ? <span className="caption muted truncate" style={{ marginLeft: 'auto', maxWidth: 260 }}>{item.hint}</span> : null}
                </div>
              </div>
            )
          })}
        </div>
      </div>
    </div>
  )
}
