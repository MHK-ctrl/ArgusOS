import { useEffect, useState } from 'react'
import { Copy, FolderPlus, ExternalLink, FileText, RefreshCw, Search, Trash2 } from 'lucide-react'
import { api, isDesktop, onArgusEvent, pickFolder } from '../lib/api'
import { excerptParts, formatBytes, relativeTime } from '../lib/format'
import type { Document, Folder, SearchHit } from '../lib/types'
import type { ScreenProps } from '../App'
import { PageHeader, Notice } from '../components/Notice'
import { Card, CardHead, Stat } from '../components/Card'
import { Badge } from '../components/Badge'
import { Button, IconButton } from '../components/Button'
import { EmptyState, LoadingRows } from '../components/EmptyState'
import { ConfirmDialog } from '../components/Modal'
import { Input } from '../components/Field'

export function NeuralSearch({ status, refreshStatus }: ScreenProps) {
  const [folders, setFolders] = useState<Folder[]>([])
  const [query, setQuery] = useState('')
  const [hits, setHits] = useState<SearchHit[] | null>(null)
  const [searching, setSearching] = useState(false)
  const [selected, setSelected] = useState<Document | null>(null)
  const [previewText, setPreviewText] = useState<string>('')
  const [previewLoading, setPreviewLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [adding, setAdding] = useState(false)
  const [indexing, setIndexing] = useState(false)
  const [confirmRemove, setConfirmRemove] = useState<Folder | null>(null)
  const [progress, setProgress] = useState<
    Record<string, { scanned: number; added: number; skipped: number }>
  >({})

  const loadFolders = async () => {
    try {
      setFolders(await api.listFolders())
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not read approved folders')
    }
  }

  useEffect(() => {
    void loadFolders()
  }, [])

  // Live indexing progress, keyed by folder so parallel folders cannot be
  // confused with each other. Cleared on completion (the App shell also
  // refreshes global status on `indexFinished`).
  useEffect(() => {
    let dispose: (() => void) | undefined
    void onArgusEvent((event) => {
      if (event.type === 'indexProgress') {
        setProgress((current) => ({
          ...current,
          [event.folderId]: {
            scanned: event.scanned,
            added: event.added,
            skipped: event.skipped,
          },
        }))
      } else if (event.type === 'indexFinished') {
        setProgress((current) => {
          const next = { ...current }
          delete next[event.folderId]
          return next
        })
        void loadFolders()
        void refreshStatus()
      }
    }).then((unlisten) => {
      dispose = unlisten
    })
    return () => dispose?.()
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  const addFolder = async () => {
    setError(null)
    setAdding(true)
    try {
      const path = await pickFolder()
      if (!path) return
      await api.addFolder(path)
      await loadFolders()
      await refreshStatus()
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not approve that folder')
    } finally {
      setAdding(false)
    }
  }

  const indexAll = async () => {
    setError(null)
    setIndexing(true)
    try {
      await api.indexAll()
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Indexing could not start')
    } finally {
      setIndexing(false)
    }
  }

  const runSearch = async (text: string) => {
    const trimmed = text.trim()
    if (!trimmed) {
      setHits(null)
      return
    }
    setSearching(true)
    setError(null)
    try {
      setHits(await api.search(trimmed, null, 25))
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Search failed')
      setHits([])
    } finally {
      setSearching(false)
    }
  }

  const openDocument = async (document: Document) => {
    setSelected(document)
    setPreviewText('')
    setPreviewLoading(true)
    try {
      setPreviewText(await api.documentText(document.id))
    } catch (err) {
      setPreviewText(err instanceof Error ? err.message : 'Preview unavailable')
    } finally {
      setPreviewLoading(false)
    }
  }

  return (
    <div className="page">
      <PageHeader
        title="Neural Search"
        subtitle="Full-text search over the folders you approved. Results always point at a real file on this disk; excerpts are extracted text, never generated."
        actions={
          <>
            <Button variant="outline" size="sm" icon={<RefreshCw size={14} />} onClick={indexAll} loading={indexing} disabled={folders.length === 0}>
              Re-index all
            </Button>
            <Button size="sm" icon={<FolderPlus size={14} />} onClick={addFolder} loading={adding}>
              Approve folder
            </Button>
          </>
        }
      />

      {error ? (
        <Notice tone="danger" title="Search problem" action={<Button size="sm" variant="ghost" onClick={() => setError(null)}>Dismiss</Button>}>
          {error}
        </Notice>
      ) : null}
      {!isDesktop ? (
        <Notice tone="warning" title="Browser preview">
          Approving folders and indexing are disabled here. The results shown are fixture data for design review.
        </Notice>
      ) : null}

      <div className="grid grid-4">
        <Card padded hover><Stat value={status.documents} label="documents" /></Card>
        <Card padded hover><Stat value={status.textDocuments} label="with text" /></Card>
        <Card padded hover><Stat value={status.chunks} label="search chunks" /></Card>
        <Card padded hover><Stat value={formatBytes(status.indexedBytes)} label="indexed" /></Card>
      </div>

      <div className="grid" style={{ gridTemplateColumns: 'minmax(0, 1fr) 380px', alignItems: 'start' }}>
        <div className="stack-lg" style={{ minWidth: 0 }}>
          <Card>
            <CardHead title="Approved folders" subtitle="Only these directories are ever read. Everything else is invisible to search." actions={<Badge tone="neutral">{folders.length}</Badge>} />
            <div className="list">
              {folders.length === 0 ? (
                <EmptyState
                  icon={<FolderPlus size={20} />}
                  title="No folders approved yet"
                  description="Pick a folder to index. Add notes, projects or research — not your whole home directory."
                  action={<Button size="sm" onClick={addFolder} loading={adding}>Approve your first folder</Button>}
                />
              ) : (
                folders.map((folder) => (
                  <div key={folder.id} className="list-row">
                    <div className="grow" style={{ minWidth: 0 }}>
                      <div className="row-tight">
                        <span style={{ fontWeight: 600 }}>{folder.label}</span>
                        <Badge tone={folder.enabled ? 'success' : 'neutral'} dot>
                          {folder.enabled ? 'indexed' : 'paused'}
                        </Badge>
                      </div>
                      <div className="hit-path truncate" title={folder.path}>{folder.path}</div>
                      <div className="caption muted">
                        {folder.documentCount} documents · {folder.lastIndexedAt ? `indexed ${relativeTime(folder.lastIndexedAt)}` : 'never indexed'}
                      </div>
                      {progress[folder.id] ? (
                        <div className="caption" style={{ color: 'var(--fb-color-accent)' }} role="status">
                          Indexing… {progress[folder.id]!.scanned} scanned ·{' '}
                          {progress[folder.id]!.added} added · {progress[folder.id]!.skipped} skipped
                        </div>
                      ) : null}
                    </div>
                    <Button size="sm" variant="ghost" onClick={() => void api.indexFolder(folder.id)}>
                      Index now
                    </Button>
                    <IconButton label={`Remove ${folder.label} from the index`} onClick={() => setConfirmRemove(folder)}>
                      <Trash2 size={14} />
                    </IconButton>
                  </div>
                ))
              )}
            </div>
          </Card>

          <Card>
            <div style={{ padding: 'var(--fb-space-md)' }}>
              <form
                className="searchbar"
                onSubmit={(event) => {
                  event.preventDefault()
                  void runSearch(query)
                }}
              >
                <Search size={16} className="muted" aria-hidden />
                <Input
                  aria-label="Search files"
                  placeholder="Search by content or filename — e.g. “database optimisation notes”"
                  value={query}
                  onChange={(event) => setQuery(event.target.value)}
                  style={{ border: 'none', background: 'transparent' }}
                />
                <Button size="sm" type="submit" loading={searching} disabled={!query.trim()}>
                  Search
                </Button>
              </form>
            </div>
            <div className="list">
              {searching ? (
                <div style={{ padding: 'var(--fb-space-md)' }}>
                  <LoadingRows rows={3} />
                </div>
              ) : hits === null ? (
                <EmptyState icon={<Search size={20} />} title="Search your own documents" description="Type a phrase. Matching words are highlighted inside the excerpt; filenames are a fallback, not a substitute." />
              ) : hits.length === 0 ? (
                <EmptyState icon={<FileText size={20} />} title="No match" description="Try fewer, more specific words. Documents are matched on extracted text and then on filenames." />
              ) : (
                hits.map((hit) => (
                  <div
                    key={`${hit.document.id}-${hit.chunkIndex}`}
                    className="list-row"
                    data-clickable="true"
                    data-active={selected?.id === hit.document.id || undefined}
                    onClick={() => void openDocument(hit.document)}
                  >
                    <div className="grow hit" style={{ minWidth: 0 }}>
                      <div className="hit-title">
                        <FileText size={14} className="muted" aria-hidden />
                        <span className="truncate">{hit.document.name}</span>
                        <Badge tone={hit.document.kind === 'text' ? 'brand' : 'neutral'}>
                          {hit.document.kind === 'text' ? 'text' : 'name only'}
                        </Badge>
                        <span className="caption muted">{formatBytes(hit.document.size)}</span>
                      </div>
                      {hit.excerpt ? (
                        <div className="hit-excerpt">
                          {excerptParts(hit.excerpt).map((part, index) =>
                            part.hit ? (
                              <mark key={index} className="excerpt-hit">{part.text}</mark>
                            ) : (
                              <span key={index}>{part.text}</span>
                            ),
                          )}
                        </div>
                      ) : (
                        <div className="hit-excerpt muted">Filename match — no extracted text for this file type.</div>
                      )}
                      <div className="hit-path truncate">{hit.document.path}</div>
                    </div>
                  </div>
                ))
              )}
            </div>
          </Card>
        </div>

        <Card style={{ position: 'sticky', top: 0 }}>
          <CardHead
            title={selected ? selected.name : 'Document preview'}
            subtitle={selected ? selected.relPath : 'Select a result'}
            actions={selected ? <Badge tone="neutral">{selected.kind === 'text' ? 'text' : 'metadata'}</Badge> : null}
          />
          {selected ? (
            <div className="card-body">
              <div className="caption muted mono-wrap">{selected.path}</div>
              <div className="row-tight">
                <Badge tone="neutral">{formatBytes(selected.size)}</Badge>
                <Badge tone="neutral">modified {relativeTime(selected.mtime)}</Badge>
              </div>
              {selected.extractNote ? <Notice tone="warning">{selected.extractNote}</Notice> : null}
              <div className="row-tight">
                <Button size="sm" variant="outline" icon={<Copy size={13} />} onClick={() => void navigator.clipboard.writeText(selected.path)}>
                  Copy path
                </Button>
                {isDesktop ? (
                  <Button size="sm" variant="ghost" icon={<ExternalLink size={13} />} onClick={() => void api.revealPath(selected.path)}>
                    Reveal in Finder
                  </Button>
                ) : null}
              </div>
              <div className="divider" />
              {previewLoading ? (
                <LoadingRows rows={2} />
              ) : (
                <pre className="mono-wrap" style={{ whiteSpace: 'pre-wrap', maxHeight: 420, overflow: 'auto', margin: 0, color: 'var(--fb-color-muted)' }}>
                  {previewText || 'No extracted text available.'}
                </pre>
              )}
            </div>
          ) : (
            <EmptyState compact icon={<FileText size={18} />} title="Nothing selected" description="Pick a result to see its extracted text and exact location." />
          )}
        </Card>
      </div>

      <ConfirmDialog
        open={confirmRemove !== null}
        title="Remove this folder from the index?"
        danger
        confirmLabel="Remove folder"
        message={
          <>
            The index entries for <span className="mono-wrap">{confirmRemove?.path}</span> will be deleted. Files on disk are
            not touched.
          </>
        }
        onClose={() => setConfirmRemove(null)}
        onConfirm={() => {
          if (!confirmRemove) return
          void api
            .removeFolder(confirmRemove.id)
            .then(async () => {
              setConfirmRemove(null)
              await loadFolders()
              await refreshStatus()
            })
            .catch((err: unknown) => setError(err instanceof Error ? err.message : 'Could not remove the folder'))
        }}
      />
    </div>
  )
}
