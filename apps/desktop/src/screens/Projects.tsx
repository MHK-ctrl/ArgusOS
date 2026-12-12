import { useEffect, useState } from 'react'
import { FolderPlus, FolderX, Plus, Trash2 } from 'lucide-react'
import { api } from '../lib/api'
import { relativeTime } from '../lib/format'
import type { Conversation, Folder, Memory, Project } from '../lib/types'
import type { ScreenProps } from '../App'
import { PageHeader, Notice } from '../components/Notice'
import { Card, CardHead, Stat } from '../components/Card'
import { Badge } from '../components/Badge'
import { Button, IconButton } from '../components/Button'
import { EmptyState, LoadingRows } from '../components/EmptyState'
import { ConfirmDialog, Modal } from '../components/Modal'
import { Field, Input, Select, Textarea } from '../components/Field'

export function Projects({ status, refreshStatus, navigate }: ScreenProps) {
  const [projects, setProjects] = useState<Project[]>([])
  const [folders, setFolders] = useState<Folder[]>([])
  const [selectedId, setSelectedId] = useState<string | null>(null)
  const [memories, setMemories] = useState<Memory[]>([])
  const [conversations, setConversations] = useState<Conversation[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [creating, setCreating] = useState(false)
  const [name, setName] = useState('')
  const [description, setDescription] = useState('')
  const [busy, setBusy] = useState(false)
  const [linkTarget, setLinkTarget] = useState('')
  const [confirmDelete, setConfirmDelete] = useState<Project | null>(null)

  const load = async () => {
    try {
      const [projectList, folderList] = await Promise.all([api.listProjects(), api.listFolders()])
      setProjects(projectList)
      setFolders(folderList)
      setSelectedId((current) => current ?? projectList[0]?.id ?? null)
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not load projects')
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => {
    void load()
  }, [])

  useEffect(() => {
    if (!selectedId) {
      setMemories([])
      setConversations([])
      return
    }
    void api.listMemories(selectedId, null).then(setMemories).catch(() => setMemories([]))
    void api.listConversations(selectedId, 10).then(setConversations).catch(() => setConversations([]))
  }, [selectedId])

  const selected = projects.find((project) => project.id === selectedId) ?? null
  const linkedFolders = selected ? folders.filter((folder) => selected.folderIds.includes(folder.id)) : []
  const availableFolders = selected ? folders.filter((folder) => !selected.folderIds.includes(folder.id)) : []

  const create = async () => {
    if (!name.trim()) {
      setError('A project needs a name.')
      return
    }
    setBusy(true)
    try {
      const project = await api.createProject(name.trim(), description.trim())
      setProjects((list) => [project, ...list])
      setSelectedId(project.id)
      setCreating(false)
      setName('')
      setDescription('')
      await refreshStatus()
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not create the project')
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="page">
      <PageHeader
        title="Projects"
        subtitle="A project is a saved scope: the folders it may read, the decisions it remembers, and the conversations that belong to it."
        actions={<Button size="sm" icon={<Plus size={14} />} onClick={() => setCreating(true)}>New project</Button>}
      />

      {error ? (
        <Notice tone="danger" title="Project problem" action={<Button size="sm" variant="ghost" onClick={() => setError(null)}>Dismiss</Button>}>
          {error}
        </Notice>
      ) : null}

      {loading ? (
        <Card padded><LoadingRows rows={3} /></Card>
      ) : projects.length === 0 ? (
        <Card>
          <EmptyState
            icon={<Plus size={20} />}
            title="No projects yet"
            description="Projects keep AI context honest: only memory and folders attached to the project are used."
            action={<Button size="sm" onClick={() => setCreating(true)}>Create the first project</Button>}
          />
        </Card>
      ) : (
        <div className="grid" style={{ gridTemplateColumns: '300px minmax(0, 1fr)', alignItems: 'start' }}>
          <Card>
            <CardHead title="All projects" actions={<Badge tone="neutral">{projects.length}</Badge>} />
            <div className="list">
              {projects.map((project) => (
                <div
                  key={project.id}
                  className="list-row"
                  data-clickable="true"
                  data-active={project.id === selectedId || undefined}
                  onClick={() => setSelectedId(project.id)}
                >
                  <div className="grow">
                    <div style={{ fontWeight: 600 }} className="truncate">{project.name}</div>
                    <div className="caption muted">
                      {project.folderIds.length} folder{project.folderIds.length === 1 ? '' : 's'} · {project.memoryCount} memories
                    </div>
                  </div>
                </div>
              ))}
            </div>
          </Card>

          {selected ? (
            <div className="stack-lg" style={{ minWidth: 0 }}>
              <Card>
                <CardHead
                  title={selected.name}
                  subtitle={`updated ${relativeTime(selected.updatedAt)}`}
                  actions={
                    <>
                      <Button size="sm" variant="outline" onClick={() => navigate('command')}>
                        Open in Command Center
                      </Button>
                      <IconButton label="Delete project" onClick={() => setConfirmDelete(selected)}>
                        <Trash2 size={14} />
                      </IconButton>
                    </>
                  }
                />
                <div className="card-body">
                  <p className="small">{selected.description || 'No description yet.'}</p>
                  <div className="grid grid-3">
                    <Stat value={selected.folderIds.length} label="linked folders" />
                    <Stat value={selected.memoryCount} label="memories" />
                    <Stat value={conversations.length} label="recent threads" />
                  </div>
                </div>
              </Card>

              <div className="grid grid-2">
                <Card>
                  <CardHead title="Folders in scope" subtitle="Agents only see these." />
                  <div className="card-body">
                    {linkedFolders.length === 0 ? (
                      <EmptyState compact icon={<FolderPlus size={18} />} title="No folders linked" description="Link an approved folder so this project has something to read." />
                    ) : (
                      <div className="stack">
                        {linkedFolders.map((folder) => (
                          <div key={folder.id} className="row" style={{ justifyContent: 'space-between' }}>
                            <div style={{ minWidth: 0 }}>
                              <div className="small truncate">{folder.label}</div>
                              <div className="caption muted">{folder.documentCount} documents</div>
                            </div>
                            <IconButton label={`Unlink ${folder.label}`} onClick={() => void api.unlinkFolder(selected.id, folder.id).then(load)}>
                              <FolderX size={14} />
                            </IconButton>
                          </div>
                        ))}
                      </div>
                    )}
                    {availableFolders.length > 0 ? (
                      <div className="row" style={{ marginTop: 'var(--fb-space-xs)' }}>
                        <Select
                          aria-label="Folder to link"
                          value={linkTarget}
                          onChange={(event) => setLinkTarget(event.target.value)}
                          options={[{ value: '', label: 'Choose a folder…' }, ...availableFolders.map((folder) => ({ value: folder.id, label: folder.label }))]}
                        />
                        <Button
                          size="sm"
                          variant="outline"
                          disabled={!linkTarget}
                          onClick={() => {
                            void api.linkFolder(selected.id, linkTarget).then(async () => {
                              setLinkTarget('')
                              await load()
                            })
                          }}
                        >
                          Link
                        </Button>
                      </div>
                    ) : null}
                  </div>
                </Card>

                <Card>
                  <CardHead title="Project memory" subtitle="Confirmed facts only are fed to models." actions={<Button size="sm" variant="ghost" onClick={() => navigate('memory')}>Manage</Button>} />
                  <div className="list">
                    {memories.length === 0 ? (
                      <EmptyState compact title="No memories yet" description="Record a decision in Memory and it becomes project context." />
                    ) : (
                      memories.slice(0, 6).map((memory) => (
                        <div key={memory.id} className="list-row">
                          <div className="grow" style={{ minWidth: 0 }}>
                            <div className="small truncate">{memory.title}</div>
                            <div className="caption muted truncate">{memory.body}</div>
                          </div>
                          <Badge tone={memory.confidence === 'confirmed' ? 'success' : 'warning'}>
                            {memory.confidence}
                          </Badge>
                        </div>
                      ))
                    )}
                  </div>
                </Card>
              </div>

              <Card>
                <CardHead title="Recent conversations" subtitle="Threads attached to this project." />
                <div className="list">
                  {conversations.length === 0 ? (
                    <EmptyState compact title="No conversations in this project" description="Start one from Command Center; attach it here later." />
                  ) : (
                    conversations.map((conversation) => (
                      <div key={conversation.id} className="list-row" data-clickable="true" onClick={() => navigate('command')}>
                        <div className="grow truncate">{conversation.title}</div>
                        <span className="caption muted">{conversation.messageCount} messages</span>
                      </div>
                    ))
                  )}
                </div>
              </Card>
            </div>
          ) : null}
        </div>
      )}

      <Modal
        open={creating}
        title="New project"
        onClose={() => setCreating(false)}
        footer={
          <>
            <Button variant="ghost" onClick={() => setCreating(false)}>Cancel</Button>
            <Button onClick={() => void create()} loading={busy}>Create project</Button>
          </>
        }
      >
        <div className="stack">
          <Field label="Name" htmlFor="project-name">
            <Input id="project-name" value={name} onChange={(event) => setName(event.target.value)} placeholder="e.g. ArgusOS" />
          </Field>
          <Field label="Description" hint="What is this project trying to achieve?" htmlFor="project-description">
            <Textarea id="project-description" value={description} onChange={(event) => setDescription(event.target.value)} placeholder="One or two sentences." />
          </Field>
        </div>
      </Modal>

      <ConfirmDialog
        open={confirmDelete !== null}
        title="Delete this project?"
        danger
        confirmLabel="Delete project"
        message={<>“{confirmDelete?.name}” will be removed. Its memories stay in the database but lose their project link. Files are untouched.</>}
        onClose={() => setConfirmDelete(null)}
        onConfirm={() => {
          if (!confirmDelete) return
          void api
            .deleteProject(confirmDelete.id)
            .then(async () => {
              setConfirmDelete(null)
              setSelectedId(null)
              await load()
              await refreshStatus()
            })
            .catch((err: unknown) => setError(err instanceof Error ? err.message : 'Could not delete the project'))
        }}
      />

      <span className="sr-only">{status.documents} documents available across the workspace.</span>
    </div>
  )
}
