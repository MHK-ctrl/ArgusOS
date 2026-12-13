import { useEffect, useRef, useState } from 'react'
import { Play, ShieldAlert, ShieldCheck, Square } from 'lucide-react'
import { api, onArgusEvent } from '../lib/api'
import { relativeTime } from '../lib/format'
import type { AgentRun, AgentSpec, PermissionDecision, ToolOutcome } from '../lib/types'
import { ApprovalDialog, type ApprovalDetails } from '../components/ApprovalDialog'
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
  const [activeRunId, setActiveRunId] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)
  const outputRef = useRef<HTMLDivElement>(null)

  // Broker demonstration: request → approve → read (one operation).
  const [filePath, setFilePath] = useState('')
  const [decision, setDecision] = useState<PermissionDecision | null>(null)
  const [approval, setApproval] = useState<ApprovalDetails | null>(null)
  const [approvalBusy, setApprovalBusy] = useState(false)
  const [approvalError, setApprovalError] = useState<string | null>(null)
  const [readResult, setReadResult] = useState<ToolOutcome | null>(null)
  const [brokerBusy, setBrokerBusy] = useState(false)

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
        if (['completed', 'failed', 'cancelled'].includes(event.status)) {
          setRunning(false)
          setActiveRunId(null)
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
      const run = await api.runAgent(selected.id, task.trim(), null)
      setActiveRunId(run.id)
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
                  {running ? (
                    <Button
                      size="sm"
                      variant="outline"
                      icon={<Square size={13} />}
                      onClick={() => {
                        if (activeRunId) void api.cancelRun(activeRunId)
                      }}
                    >
                      Stop
                    </Button>
                  ) : null}
                  <span className="caption muted">
                    Output streams below; completed, failed and cancelled runs are all recorded.
                  </span>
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
            <CardHead
              title="Broker access (one operation)"
              subtitle="The model never grants itself access. Request, review, then read once."
            />
            <div className="card-body">
              <div className="row" style={{ alignItems: 'flex-end' }}>
                <div style={{ flex: 1, minWidth: 220 }}>
                  <label className="field-label" htmlFor="broker-path">File path</label>
                  <input
                    id="broker-path"
                    className="input"
                    value={filePath}
                    onChange={(event) => setFilePath(event.target.value)}
                    placeholder="/Users/you/Projects/notes/decision.md"
                  />
                </div>
                <Button
                  size="sm"
                  variant="outline"
                  disabled={!filePath.trim() || !selected || brokerBusy}
                  loading={brokerBusy}
                  onClick={() => {
                    if (!selected) return
                    setBrokerBusy(true)
                    setReadResult(null)
                    setApprovalError(null)
                    void api
                      .requestFileAccess(selected.id, filePath.trim())
                      .then((result) => {
                        setDecision(result)
                        if (result.kind === 'needsApproval') {
                          setApproval({
                            requestId: result.requestId,
                            agentName: selected.name,
                            capability: 'filesystem.read',
                            resource: filePath.trim(),
                            reason: result.reason,
                          })
                        }
                      })
                      .catch((err: unknown) =>
                        setError(err instanceof Error ? err.message : 'Request failed'),
                      )
                      .finally(() => setBrokerBusy(false))
                  }}
                >
                  Request access
                </Button>
              </div>

              {decision ? (
                <div className="row-tight">
                  <Badge
                    tone={
                      decision.kind === 'allow'
                        ? 'success'
                        : decision.kind === 'needsApproval'
                          ? 'warning'
                          : 'danger'
                    }
                  >
                    {decision.kind === 'allow'
                      ? 'allowed'
                      : decision.kind === 'needsApproval'
                        ? 'approval required'
                        : 'denied'}
                  </Badge>
                  <span className="caption muted">
                    {decision.kind === 'deny' ? decision.reason : decision.kind === 'needsApproval' ? 'One read, ten minutes, this path only.' : decision.rule}
                  </span>
                  {decision.kind === 'allow' || decision.kind === 'needsApproval' ? (
                    <Button
                      size="sm"
                      onClick={() => {
                        if (!selected) return
                        setBrokerBusy(true)
                        void api
                          .agentReadFile(selected.id, filePath.trim())
                          .then(setReadResult)
                          .catch((err: unknown) =>
                            setError(err instanceof Error ? err.message : 'Read failed'),
                          )
                          .finally(() => {
                            setBrokerBusy(false)
                            setDecision(null)
                          })
                      }}
                      loading={brokerBusy}
                    >
                      Read once
                    </Button>
                  ) : null}
                </div>
              ) : null}

              {readResult ? (
                readResult.kind === 'allowed' ? (
                  <pre className="mono-wrap" style={{ whiteSpace: 'pre-wrap', maxHeight: 180, overflow: 'auto', margin: 0, background: 'var(--fb-color-surface-alt)', padding: 'var(--fb-space-sm)', borderRadius: 'var(--fb-radius-md)' }}>
                    {readResult.content}
                  </pre>
                ) : (
                  <Notice tone="warning">{readResult.reason}</Notice>
                )
              ) : null}
              <div className="caption muted">
                Outside approved folders the broker denies outright; approval cannot widen that boundary.
              </div>
            </div>
          </Card>

          <Card>
            <CardHead title="Recent runs" subtitle="Persisted locally, including failures and cancellations." />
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

      <ApprovalDialog
        open={approval !== null}
        details={approval}
        busy={approvalBusy}
        error={approvalError}
        onApprove={() => {
          if (!approval) return
          setApprovalBusy(true)
          void api
            .resolvePermission(approval.requestId, true)
            .then(() => {
              setApproval(null)
              setApprovalError(null)
              setDecision({ kind: 'allow', rule: 'one-shot approval' })
            })
            .catch((err: unknown) => setApprovalError(err instanceof Error ? err.message : 'Approval failed'))
            .finally(() => setApprovalBusy(false))
        }}
        onDeny={() => {
          if (!approval) return
          setApprovalBusy(true)
          void api
            .resolvePermission(approval.requestId, false)
            .then(() => {
              setApproval(null)
              setDecision(null)
            })
            .catch((err: unknown) => setApprovalError(err instanceof Error ? err.message : 'Denial failed'))
            .finally(() => setApprovalBusy(false))
        }}
      />
    </div>
  )
}
