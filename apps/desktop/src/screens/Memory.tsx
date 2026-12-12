import { useEffect, useState } from 'react'
import { Brain, Download, Pencil, Plus, Trash2 } from 'lucide-react'
import { api } from '../lib/api'
import { downloadText, todayStamp } from '../lib/download'
import { relativeTime } from '../lib/format'
import type { Confidence, Memory, MemoryKind, Project } from '../lib/types'
import type { ScreenProps } from '../App'
import { PageHeader, Notice } from '../components/Notice'
import { Card, CardHead } from '../components/Card'
import { Badge } from '../components/Badge'
import { Button, IconButton } from '../components/Button'
import { EmptyState, LoadingRows } from '../components/EmptyState'
import { ConfirmDialog, Modal } from '../components/Modal'
import { Field, Input, Select, Textarea } from '../components/Field'

const KINDS: MemoryKind[] = ['preference', 'project', 'decision', 'architecture', 'file', 'task', 'note', 'research']

export function MemoryScreen({ refreshStatus }: ScreenProps) {
  const [memories, setMemories] = useState<Memory[]>([])
  const [projects, setProjects] = useState<Project[]>([])
  const [kind, setKind] = useState<MemoryKind | ''>('')
  const [projectId, setProjectId] = useState('')
  const [search, setSearch] = useState('')
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [editing, setEditing] = useState<Memory | 'new' | null>(null)
  const [confirmDelete, setConfirmDelete] = useState<Memory | null>(null)
  const [busy, setBusy] = useState(false)

  const [title, setTitle] = useState('')
  const [body, setBody] = useState('')
  const [draftKind, setDraftKind] = useState<MemoryKind>('note')
  const [confidence, setConfidence] = useState<Confidence>('confirmed')
  const [draftProject, setDraftProject] = useState('')

  const load = async () => {
    setLoading(true)
    try {
      const [memoryList, projectList] = await Promise.all([
        search.trim() ? api.searchMemories(search.trim()) : api.listMemories(projectId || null, kind || null),
        api.listProjects(),
      ])
      setMemories(memoryList)
      setProjects(projectList)
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not load memory')
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => {
    void load()
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [kind, projectId])

  const openNew = () => {
    setTitle('')
    setBody('')
    setDraftKind('decision')
    setConfidence('confirmed')
    setDraftProject(projectId)
    setEditing('new')
  }

  const openEdit = (memory: Memory) => {
    setTitle(memory.title)
    setBody(memory.body)
    setDraftKind(memory.kind)
    setConfidence(memory.confidence)
    setDraftProject(memory.projectId ?? '')
    setEditing(memory)
  }

  const save = async () => {
    if (!title.trim() || !body.trim()) {
      setError('A memory needs a title and a body.')
      return
    }
    setBusy(true)
    try {
      if (editing === 'new') {
        await api.createMemory({
          projectId: draftProject || null,
          kind: draftKind,
          title: title.trim(),
          body: body.trim(),
          confidence,
          origin: 'user',
          note: 'recorded in the Memory screen',
        })
      } else if (editing) {
        await api.updateMemory(editing.id, title.trim(), body.trim(), confidence)
      }
      setEditing(null)
      await load()
      await refreshStatus()
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not save the memory')
    } finally {
      setBusy(false)
    }
  }

  const exportAll = async () => {
    try {
      const data = await api.exportMemories(projectId || null)
      downloadText(`argus-memory-${todayStamp()}.json`, JSON.stringify(data, null, 2))
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Export failed')
    }
  }

  return (
    <div className="page">
      <PageHeader
        title="Memory"
        subtitle="Facts you confirm, each with provenance. Inferred entries are marked and are never injected into prompts as fact."
        actions={
          <>
            <Button size="sm" variant="outline" icon={<Download size={14} />} onClick={exportAll}>
              Export JSON
            </Button>
            <Button size="sm" icon={<Plus size={14} />} onClick={openNew}>
              Record memory
            </Button>
          </>
        }
      />

      {error ? (
        <Notice tone="danger" title="Memory problem" action={<Button size="sm" variant="ghost" onClick={() => setError(null)}>Dismiss</Button>}>
          {error}
        </Notice>
      ) : null}

      <Card>
        <div className="card-body" style={{ flexDirection: 'row', flexWrap: 'wrap', alignItems: 'flex-end', gap: 'var(--fb-space-sm)' }}>
          <div style={{ flex: '1 1 260px' }}>
            <Field label="Search" htmlFor="memory-search">
              <Input
                id="memory-search"
                placeholder="Search titles and bodies…"
                value={search}
                onChange={(event) => setSearch(event.target.value)}
                onKeyDown={(event) => {
                  if (event.key === 'Enter') void load()
                }}
              />
            </Field>
          </div>
          <div style={{ width: 180 }}>
            <Field label="Kind" htmlFor="memory-kind">
              <Select
                id="memory-kind"
                value={kind}
                onChange={(event) => setKind(event.target.value as MemoryKind | '')}
                options={[{ value: '', label: 'All kinds' }, ...KINDS.map((value) => ({ value, label: value }))]}
              />
            </Field>
          </div>
          <div style={{ width: 200 }}>
            <Field label="Project" htmlFor="memory-project">
              <Select
                id="memory-project"
                value={projectId}
                onChange={(event) => setProjectId(event.target.value)}
                options={[{ value: '', label: 'All projects' }, ...projects.map((project) => ({ value: project.id, label: project.name }))]}
              />
            </Field>
          </div>
          <Button size="sm" variant="outline" onClick={() => void load()} loading={loading}>
            Apply
          </Button>
        </div>
      </Card>

      <Card>
        <CardHead title="Records" subtitle={`${memories.length} shown`} actions={<Badge tone="neutral">{memories.length}</Badge>} />
        <div className="list">
          {loading ? (
            <div style={{ padding: 'var(--fb-space-md)' }}><LoadingRows rows={4} /></div>
          ) : memories.length === 0 ? (
            <EmptyState
              icon={<Brain size={20} />}
              title="Nothing recorded yet"
              description="Decisions, architecture choices and preferences belong here. Only confirmed entries are used as project context."
              action={<Button size="sm" onClick={openNew}>Record the first memory</Button>}
            />
          ) : (
            memories.map((memory) => (
              <div key={memory.id} className="list-row" style={{ alignItems: 'flex-start' }}>
                <div className="grow" style={{ minWidth: 0 }}>
                  <div className="row-tight" style={{ flexWrap: 'wrap' }}>
                    <span style={{ fontWeight: 600 }}>{memory.title}</span>
                    <Badge tone="brand">{memory.kind}</Badge>
                    <Badge tone={memory.confidence === 'confirmed' ? 'success' : 'warning'}>{memory.confidence}</Badge>
                    {memory.projectId ? (
                      <Badge tone="neutral">{projects.find((project) => project.id === memory.projectId)?.name ?? 'project'}</Badge>
                    ) : null}
                  </div>
                  <div className="small muted" style={{ marginTop: 2 }}>{memory.body}</div>
                  <div className="caption muted" style={{ marginTop: 4 }}>
                    {memory.provenance.origin}
                    {memory.provenance.sourceRef ? ` · ${memory.provenance.sourceRef}` : ''} · updated {relativeTime(memory.updatedAt)}
                  </div>
                </div>
                <IconButton label="Edit memory" onClick={() => openEdit(memory)}>
                  <Pencil size={14} />
                </IconButton>
                <IconButton label="Delete memory" onClick={() => setConfirmDelete(memory)}>
                  <Trash2 size={14} />
                </IconButton>
              </div>
            ))
          )}
        </div>
      </Card>

      <Modal
        open={editing !== null}
        title={editing === 'new' ? 'Record a memory' : 'Edit memory'}
        onClose={() => setEditing(null)}
        footer={
          <>
            <Button variant="ghost" onClick={() => setEditing(null)}>Cancel</Button>
            <Button onClick={() => void save()} loading={busy}>Save</Button>
          </>
        }
      >
        <div className="stack">
          <Field label="Title" htmlFor="memory-title">
            <Input id="memory-title" value={title} onChange={(event) => setTitle(event.target.value)} placeholder="e.g. Storage engine" />
          </Field>
          <Field label="Body" hint="One fact per memory keeps retrieval honest." htmlFor="memory-body">
            <Textarea id="memory-body" value={body} onChange={(event) => setBody(event.target.value)} rows={4} />
          </Field>
          <div className="row">
            <div style={{ width: 170 }}>
              <Field label="Kind" htmlFor="memory-draft-kind">
                <Select
                  id="memory-draft-kind"
                  value={draftKind}
                  onChange={(event) => setDraftKind(event.target.value as MemoryKind)}
                  options={KINDS.map((value) => ({ value, label: value }))}
                  disabled={editing !== 'new'}
                />
              </Field>
            </div>
            <div style={{ width: 170 }}>
              <Field label="Confidence" htmlFor="memory-confidence">
                <Select
                  id="memory-confidence"
                  value={confidence}
                  onChange={(event) => setConfidence(event.target.value as Confidence)}
                  options={[
                    { value: 'confirmed', label: 'confirmed' },
                    { value: 'inferred', label: 'inferred' },
                  ]}
                />
              </Field>
            </div>
            {editing === 'new' ? (
              <div style={{ flex: 1, minWidth: 160 }}>
                <Field label="Project" htmlFor="memory-draft-project">
                  <Select
                    id="memory-draft-project"
                    value={draftProject}
                    onChange={(event) => setDraftProject(event.target.value)}
                    options={[{ value: '', label: 'No project' }, ...projects.map((project) => ({ value: project.id, label: project.name }))]}
                  />
                </Field>
              </div>
            ) : null}
          </div>
        </div>
      </Modal>

      <ConfirmDialog
        open={confirmDelete !== null}
        title="Delete this memory?"
        danger
        confirmLabel="Delete memory"
        message={<>“{confirmDelete?.title}” will be permanently removed. Exports made earlier are unaffected.</>}
        onClose={() => setConfirmDelete(null)}
        onConfirm={() => {
          if (!confirmDelete) return
          void api
            .deleteMemory(confirmDelete.id)
            .then(async () => {
              setConfirmDelete(null)
              await load()
              await refreshStatus()
            })
            .catch((err: unknown) => setError(err instanceof Error ? err.message : 'Could not delete the memory'))
        }}
      />
    </div>
  )
}
