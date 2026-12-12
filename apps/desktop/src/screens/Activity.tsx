import { useEffect, useState } from 'react'
import { Download, RefreshCw, Trash2 } from 'lucide-react'
import { api } from '../lib/api'
import { downloadText, todayStamp } from '../lib/download'
import { relativeTime } from '../lib/format'
import type { ActivityKind, ActivityRecord } from '../lib/types'
import type { ScreenProps } from '../App'
import { PageHeader, Notice } from '../components/Notice'
import { Card } from '../components/Card'
import { Badge } from '../components/Badge'
import { Button } from '../components/Button'
import { EmptyState, LoadingRows } from '../components/EmptyState'
import { ConfirmDialog } from '../components/Modal'
import { Select } from '../components/Field'

const KINDS: ActivityKind[] = ['index', 'search', 'chat', 'agent', 'permission', 'memory', 'project', 'system']

export function ActivityScreen({ refreshStatus }: ScreenProps) {
  const [records, setRecords] = useState<ActivityRecord[]>([])
  const [kind, setKind] = useState<ActivityKind | ''>('')
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [confirmClear, setConfirmClear] = useState(false)

  const load = async () => {
    setLoading(true)
    try {
      setRecords(await api.listActivity(kind || null, 200, 0))
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not load activity')
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => {
    void load()
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [kind])

  return (
    <div className="page">
      <PageHeader
        title="Activity"
        subtitle="The audit trail: every index run, search, model call, agent action and permission decision. Credentials are redacted before a record is written."
        actions={
          <>
            <Button size="sm" variant="outline" icon={<Download size={14} />} onClick={() => void api.exportActivity().then((text) => downloadText(`argus-activity-${todayStamp()}.ndjson`, text, 'application/x-ndjson'))}>
              Export NDJSON
            </Button>
            <Button size="sm" variant="ghost" icon={<RefreshCw size={14} />} onClick={() => void load()} loading={loading}>
              Refresh
            </Button>
            <Button size="sm" variant="danger" icon={<Trash2 size={14} />} onClick={() => setConfirmClear(true)}>
              Clear log
            </Button>
          </>
        }
      />

      {error ? (
        <Notice tone="danger" title="Activity problem" action={<Button size="sm" variant="ghost" onClick={() => setError(null)}>Dismiss</Button>}>
          {error}
        </Notice>
      ) : null}

      <Card>
        <div className="card-head">
          <div className="card-title">Events</div>
          <div style={{ marginLeft: 'auto', width: 180 }}>
            <Select
              aria-label="Filter by event kind"
              value={kind}
              onChange={(event) => setKind(event.target.value as ActivityKind | '')}
              options={[{ value: '', label: 'All events' }, ...KINDS.map((value) => ({ value, label: value }))]}
            />
          </div>
          <Badge tone="neutral">{records.length}</Badge>
        </div>
        <div className="list">
          {loading ? (
            <div style={{ padding: 'var(--fb-space-md)' }}><LoadingRows rows={5} /></div>
          ) : records.length === 0 ? (
            <EmptyState title="Nothing recorded yet" description="Use the app and actions will appear here. The log is local and never uploaded." />
          ) : (
            records.map((record) => (
              <details key={record.id} className="list-row" style={{ display: 'block' }}>
                <summary style={{ display: 'flex', alignItems: 'center', gap: 'var(--fb-space-sm)', cursor: 'pointer', listStyle: 'none' }}>
                  <Badge tone="neutral">{record.kind}</Badge>
                  <Badge tone={record.status === 'ok' ? 'success' : record.status === 'denied' ? 'warning' : record.status === 'failed' ? 'danger' : 'neutral'}>
                    {record.status}
                  </Badge>
                  <span className="grow truncate small" style={{ flex: 1, minWidth: 0 }}>{record.summary}</span>
                  {record.redacted ? <Badge tone="neutral">redacted</Badge> : null}
                  <span className="caption muted">{record.actor}</span>
                  <span className="caption muted">{relativeTime(record.ts)}</span>
                </summary>
                <pre className="mono-wrap" style={{ whiteSpace: 'pre-wrap', margin: '6px 0 0', background: 'var(--fb-color-surface-alt)', padding: 'var(--fb-space-xs)', borderRadius: 'var(--fb-radius-sm)' }}>
                  {JSON.stringify(record.detail, null, 2)}
                </pre>
              </details>
            ))
          )}
        </div>
      </Card>

      <ConfirmDialog
        open={confirmClear}
        title="Clear the activity log?"
        danger
        confirmLabel="Clear log"
        message="Every audit record will be deleted. Index data, memories and conversations are untouched."
        onClose={() => setConfirmClear(false)}
        onConfirm={() => {
          void api
            .clearActivity()
            .then(async () => {
              setConfirmClear(false)
              await load()
              await refreshStatus()
            })
            .catch((err: unknown) => setError(err instanceof Error ? err.message : 'Could not clear the log'))
        }}
      />
    </div>
  )
}
