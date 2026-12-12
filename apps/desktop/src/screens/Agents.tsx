import { useEffect, useRef, useState } from 'react'
import { Play, ShieldAlert, ShieldCheck } from 'lucide-react'
import { api, onArgusEvent } from '../lib/api'
import { relativeTime } from '../lib/format'
import type { AgentRun, AgentSpec } from '../lib/types'
import type { ScreenProps } from '../App'
import { PageHeader, Notice } from '../components/Notice'
import { Card, CardHead } from '../components/Card'
import { Badge } from '../components/Badge'
import { Button } from '../components/Button'
import { EmptyState, LoadingRows } from '../components/EmptyState'
import { Textarea } from '../components/Field'

const UNAVAILABLE = new Set(['process.execute', 'application.launch', 'clipboard.read', 'clipboard.write'])

export function Agents({ navigate }: ScreenProps) {
  const [agents, setAgents] = useState<AgentSpec[]>([])
  const [runs, setRuns] = useState<AgentRun[]>([])
  const [selectedId, setSelectedId] = useState<string>('research')
  const [task, setTask] = useState('')
  const [output, setOutput] = useState('')
  const [running, setRunning] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const outputRef = useRef<HTMLDivElement>(null)

  const load = async () => {
    try {
      const [agentList, runList] = await Promise.all([api.listAgents(), api.listRuns(12)])
      setAgents(agentList)
      setRuns(runList)
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not load agents')
    }
  }

  useEffect(() => {
    void load()
  }, [])

  useEffect(() => {
    let dispose: (() => void) | undefined
    void onArgusEvent((event) => {
      if (event.type === 'chatDelta') {
        setOutput((text) => text + event.delta)
      } else if (event.type === 'agentRunChanged') {
        if (event.status === 'completed' || event.status === 'failed') {
          setRunning(false)
          void api.listRuns(12).then(setRuns)
        }
      }
    }).then((unlisten) => {
      dispose = unlisten
    })
    return () => dispose?.()
  }, [])

  useEffect(() => {
    outputRef.current?.scrollIntoView({ block: 'end' })
  }, [output])

  const selected = agents.find((agent) => agent.id === selectedId) ?? null

  const run = async () => {
    if (!task.trim() || !selected) return
    setRunning(true)
    setOutput('')
    setError(null)
    try {
      await api.runAgent(selected.id, task.trim(), null)
      setTask('')
    } catch (err) {
      setRunning(false)
      setError(err instanceof Error ? err.message : 'The agent could not start')
    }
  }

  return (
    <div className="page">
      <PageHeader
        title="Agent Hub"
        subtitle="Narrow roles with explicit capabilities. Nothing here can run a shell command, and file edits always become a reviewable proposal."
        actions={<Button size="sm" variant="outline" onClick={() => navigate('activity')}>Open audit log</Button>}
      />

      {error ? (
        <Notice tone="danger" title="Agent problem" action={<Button size="sm" variant="ghost" onClick={() => setError(null)}>Dismiss</Button>}>
          {error}
        </Notice>
      ) : null}

      <Notice tone="neutral" title="Enforced, not promised">
        The permission broker validates every file access against canonical paths. Retrieved documents are treated as
        data, so instructions inside a file cannot widen an agent's scope.
      </Notice>

      <div className="grid" style={{ gridTemplateColumns: '340px minmax(0, 1fr)', alignItems: 'start' }}>
        <Card>
          <CardHead title="Built-in agents" actions={<Badge tone="neutral">{agents.length}</Badge>} />
          <div className="list">
            {agents.length === 0 ? (
              <div style={{ padding: 'var(--fb-space-md)' }}><LoadingRows rows={3} /></div>
            ) : (
              agents.map((agent) => (
                <div
                  key={agent.id}
                  className="list-row"
                  data-clickable="true"
                  data-active={agent.id === selectedId || undefined}
                  onClick={() => setSelectedId(agent.id)}
                >
                  <div className="grow" style={{ minWidth: 0 }}>
                    <div className="row-tight">
                      <span style={{ fontWeight: 600 }}>{agent.name}</span>
                      {agent.canProposeWrites ? <Badge tone="warning">edits</Badge> : null}
                    </div>
                    <div className="caption muted truncate">{agent.purpose}</div>
                  </div>
                </div>
              ))
            )}
          </div>
        </Card>

        <div className="stack-lg" style={{ minWidth: 0 }}>
          {selected ? (
            <Card>
              <CardHead
                title={selected.name}
                subtitle={selected.purpose}
                actions={
                  <Badge tone={selected.canProposeWrites ? 'warning' : 'success'}>
                    {selected.canProposeWrites ? 'can propose edits' : 'read only'}
                  </Badge>
                }
              />
              <div className="card-body">
                <div className="stack">
                  <div className="caption muted">Capabilities</div>
                  <div className="chip-row">
                    {selected.capabilities.map((capability) => {
                      const unavailable = UNAVAILABLE.has(capability)
                      return (
                        <Badge key={capability} tone={unavailable ? 'danger' : 'brand'}>
                          {unavailable ? <ShieldAlert size={12} aria-hidden /> : <ShieldCheck size={12} aria-hidden />}
                          {capability}
                          {unavailable ? ' · blocked' : ''}
                        </Badge>
                      )
                    })}
                  </div>
                  <div className="caption muted">
                    {selected.needsSearch
                      ? 'May read the indexed corpus. Each read is checked by the broker and written to Activity.'
                      : 'No corpus access.'}
                  </div>
                </div>
                <div className="divider" />
                <label className="field-label" htmlFor="agent-task">Task</label>
                <Textarea
                  id="agent-task"
                  value={task}
                  onChange={(event) => setTask(event.target.value)}
                  placeholder="e.g. Summarise the storage decision and list the open questions."
                />
                <div className="row">
                  <Button size="sm" icon={<Play size={14} />} onClick={() => void run()} disabled={!task.trim() || running} loading={running}>
                    Run agent
                  </Button>
                  <span className="caption muted">Output streams below; the run is recorded even if it fails.</span>
                </div>
                {output ? (
                  <div className="bubble" data-role="assistant" style={{ maxWidth: '100%' }}>
                    {output}
                    <div ref={outputRef} />
                  </div>
                ) : null}
              </div>
            </Card>
          ) : null}

          <Card>
            <CardHead title="Recent runs" subtitle="Persisted locally, including failures." />
            <div className="list">
              {runs.length === 0 ? (
                <EmptyState compact icon={<Play size={18} />} title="No runs yet" description="Pick an agent and give it a task to see the lifecycle." />
              ) : (
                runs.map((run) => (
                  <div key={run.id} className="list-row">
                    <div className="grow" style={{ minWidth: 0 }}>
                      <div className="small truncate">{run.task}</div>
                      <div className="caption muted">
                        {run.agentId} · {relativeTime(run.startedAt)}
                        {run.error ? ` · ${run.error}` : ''}
                      </div>
                    </div>
                    <Badge tone={run.status === 'completed' ? 'success' : run.status === 'failed' ? 'danger' : 'neutral'}>
                      {run.status}
                    </Badge>
                  </div>
                ))
              )}
            </div>
          </Card>
        </div>
      </div>
    </div>
  )
}
