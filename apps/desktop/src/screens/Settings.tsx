import { useEffect, useState } from 'react'
import { RefreshCw, Save, ShieldAlert } from 'lucide-react'
import { api, isDesktop } from '../lib/api'
import { formatBytes } from '../lib/format'
import type { ArgusConfig, DoctorCheck } from '../lib/types'
import type { ScreenProps } from '../App'
import { PageHeader, Notice } from '../components/Notice'
import { Card, CardHead, Divider } from '../components/Card'
import { Badge } from '../components/Badge'
import { Button } from '../components/Button'
import { LoadingRows } from '../components/EmptyState'
import { Field, Input, Select } from '../components/Field'
import { ConfirmDialog } from '../components/Modal'

export function Settings({
  status,
  refreshStatus,
  themeChoice,
  setThemeChoice,
}: ScreenProps & { themeChoice: 'system' | 'dark' | 'light'; setThemeChoice: (choice: 'system' | 'dark' | 'light') => void }) {
  const [config, setConfig] = useState<ArgusConfig | null>(null)
  const [checks, setChecks] = useState<DoctorCheck[]>([])
  const [maxMb, setMaxMb] = useState('2')
  const [error, setError] = useState<string | null>(null)
  const [saved, setSaved] = useState(false)
  const [busy, setBusy] = useState(false)
  const [retentionPreview, setRetentionPreview] = useState<number | null>(null)
  const [retentionBusy, setRetentionBusy] = useState(false)
  const [retentionMessage, setRetentionMessage] = useState<string | null>(null)

  const loadConfig = async () => {
    try {
      const loaded = await api.getConfig()
      setConfig(loaded)
      setMaxMb(String(Math.round(loaded.indexing.maxFileBytes / (1024 * 1024))))
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not load settings')
    }
  }

  const loadDoctor = async () => {
    try {
      setChecks(await api.doctor())
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not run diagnostics')
    }
  }

  useEffect(() => {
    void loadConfig()
    void loadDoctor()
  }, [])

  const save = async () => {
    if (!config) return
    setBusy(true)
    try {
      const mb = Number.parseFloat(maxMb)
      const maxFileBytes = Number.isFinite(mb) && mb > 0 ? Math.round(mb * 1024 * 1024) : config.indexing.maxFileBytes
      await api.saveConfig({
        ...config,
        theme: themeChoice,
        indexing: { ...config.indexing, maxFileBytes },
      })
      setSaved(true)
      window.setTimeout(() => setSaved(false), 2500)
      await refreshStatus()
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not save settings')
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="page">
      <PageHeader
        title="Settings"
        subtitle="Everything here is stored in one inspectable directory on this machine. There is no telemetry and no account."
        actions={
          <Button size="sm" icon={<Save size={14} />} onClick={() => void save()} loading={busy} disabled={!config}>
            Save settings
          </Button>
        }
      />

      {error ? (
        <Notice tone="danger" title="Settings problem" action={<Button size="sm" variant="ghost" onClick={() => setError(null)}>Dismiss</Button>}>
          {error}
        </Notice>
      ) : null}
      {saved ? <Notice tone="success" title="Saved">Settings were written to the Argus home directory.</Notice> : null}
      {!isDesktop ? <Notice tone="warning" title="Preview mode">Changes cannot be saved in the browser preview.</Notice> : null}

      {!config ? (
        <Card padded><LoadingRows rows={4} /></Card>
      ) : (
        <div className="grid grid-2" style={{ alignItems: 'start' }}>
          <div className="stack-lg">
            <Card>
              <CardHead title="Appearance" subtitle="Tokens are shared with every screen." />
              <div className="card-body">
                <Field label="Theme" hint="System follows your OS appearance." htmlFor="settings-theme">
                  <Select
                    id="settings-theme"
                    value={themeChoice}
                    onChange={(event) => setThemeChoice(event.target.value as 'system' | 'dark' | 'light')}
                    options={[
                      { value: 'system', label: 'Follow system' },
                      { value: 'dark', label: 'Dark (graphite)' },
                      { value: 'light', label: 'Light (paper)' },
                    ]}
                  />
                </Field>
              </div>
            </Card>

            <Card>
              <CardHead title="History & resources" subtitle="Nothing runs in the background while you are idle." />
              <div className="card-body">
                <Field
                  label="Conversation retention (days)"
                  hint="Not scheduled automatically. Preview and delete explicitly below; documents and memories are never touched."
                  htmlFor="settings-retention"
                >
                  <Input
                    id="settings-retention"
                    type="number"
                    min={1}
                    value={config.retentionDays ?? ''}
                    onChange={(event) =>
                      setConfig({
                        ...config,
                        retentionDays: event.target.value ? Number.parseInt(event.target.value, 10) : null,
                      })
                    }
                  />
                </Field>
                <div className="row">
                  <Button
                    size="sm"
                    variant="outline"
                    disabled={!config.retentionDays || retentionBusy}
                    loading={retentionBusy}
                    onClick={() => {
                      const days = config.retentionDays
                      if (!days) return
                      setRetentionBusy(true)
                      void api
                        .previewRetention(days)
                        .then((count) => {
                          setRetentionPreview(count)
                          setRetentionMessage(null)
                        })
                        .catch((err: unknown) =>
                          setError(err instanceof Error ? err.message : 'Preview failed'),
                        )
                        .finally(() => setRetentionBusy(false))
                    }}
                  >
                    Preview cleanup
                  </Button>
                  {retentionPreview !== null ? (
                    <Badge tone={retentionPreview > 0 ? 'warning' : 'success'}>
                      {retentionPreview} conversation{retentionPreview === 1 ? '' : 's'} older than{' '}
                      {config.retentionDays} days
                    </Badge>
                  ) : null}
                  {retentionMessage ? <span className="caption muted">{retentionMessage}</span> : null}
                </div>
                <Field label="Unload idle local model after (seconds)" hint="0 disables the timer. Applies to providers that support unloading." htmlFor="settings-idle">
                  <Input
                    id="settings-idle"
                    type="number"
                    min={0}
                    value={config.idleModelShutdownSecs}
                    onChange={(event) => setConfig({ ...config, idleModelShutdownSecs: Number.parseInt(event.target.value || '0', 10) })}
                  />
                </Field>
              </div>
            </Card>

            <Card>
              <CardHead title="Indexing" subtitle="Conservative by default: hidden files and symlinks stay out." />
              <div className="card-body">
                <div className="row">
                  <div style={{ width: 170 }}>
                    <Field label="Max file size (MB)" htmlFor="settings-max-mb">
                      <Input id="settings-max-mb" type="number" min={0.1} step={0.5} value={maxMb} onChange={(event) => setMaxMb(event.target.value)} />
                    </Field>
                  </div>
                  <div style={{ width: 170 }}>
                    <Field label="Chunk size (chars)" htmlFor="settings-chunk">
                      <Input
                        id="settings-chunk"
                        type="number"
                        min={200}
                        value={config.indexing.chunkChars}
                        onChange={(event) => setConfig({ ...config, indexing: { ...config.indexing, chunkChars: Number.parseInt(event.target.value || '1200', 10) } })}
                      />
                    </Field>
                  </div>
                  <div style={{ width: 170 }}>
                    <Field label="Max chunks / document" htmlFor="settings-chunks">
                      <Input
                        id="settings-chunks"
                        type="number"
                        min={1}
                        value={config.indexing.maxChunksPerDoc}
                        onChange={(event) => setConfig({ ...config, indexing: { ...config.indexing, maxChunksPerDoc: Number.parseInt(event.target.value || '400', 10) } })}
                      />
                    </Field>
                  </div>
                </div>
                <Divider />
                <label className="row-tight small">
                  <input
                    type="checkbox"
                    checked={config.indexing.respectGitignore}
                    onChange={(event) => setConfig({ ...config, indexing: { ...config.indexing, respectGitignore: event.target.checked } })}
                  />
                  Respect simple .gitignore patterns
                </label>
                <label className="row-tight small">
                  <input
                    type="checkbox"
                    checked={config.indexing.includeHidden}
                    onChange={(event) => setConfig({ ...config, indexing: { ...config.indexing, includeHidden: event.target.checked } })}
                  />
                  Include hidden files and folders
                </label>
                <label className="row-tight small">
                  <input
                    type="checkbox"
                    checked={config.indexing.pauseOnBattery}
                    onChange={(event) => setConfig({ ...config, indexing: { ...config.indexing, pauseOnBattery: event.target.checked } })}
                  />
                  Avoid indexing bursts on battery
                </label>
                <label className="row-tight small" style={{ color: 'var(--fb-color-warning)' }}>
                  <input
                    type="checkbox"
                    checked={config.indexing.followSymlinks}
                    onChange={(event) => setConfig({ ...config, indexing: { ...config.indexing, followSymlinks: event.target.checked } })}
                  />
                  <ShieldAlert size={13} aria-hidden /> Follow symlinks (not recommended; a link can leave an approved folder)
                </label>
              </div>
            </Card>
          </div>

          <div className="stack-lg">
            <Card>
              <CardHead
                title="Diagnostics"
                subtitle="Run on demand; nothing is uploaded."
                actions={<Button size="sm" variant="ghost" icon={<RefreshCw size={13} />} onClick={() => void loadDoctor()}>Re-run</Button>}
              />
              <div className="list">
                {checks.length === 0 ? (
                  <div style={{ padding: 'var(--fb-space-md)' }}><LoadingRows rows={3} /></div>
                ) : (
                  checks.map((check) => (
                    <div key={check.name} className="list-row">
                      <Badge tone={check.ok ? 'success' : 'danger'}>{check.ok ? 'ok' : 'fail'}</Badge>
                      <div className="grow" style={{ minWidth: 0 }}>
                        <div className="small">{check.name}</div>
                        <div className="caption muted mono-wrap">{check.detail}</div>
                      </div>
                    </div>
                  ))
                )}
              </div>
            </Card>

            <Card>
              <CardHead title="Data" subtitle="One directory, yours to back up or delete." />
              <div className="card-body">
                <div className="small mono-wrap">{status.dataDir}</div>
                <div className="row-tight">
                  <Badge tone="neutral">{formatBytes(status.databaseBytes)} database</Badge>
                  <Badge tone="neutral">schema v{status.schemaVersion}</Badge>
                  <Badge tone="neutral">{status.documents} documents</Badge>
                </div>
                <div className="caption muted">Platform: {status.platform}</div>
                {isDesktop ? (
                  <Button size="sm" variant="outline" onClick={() => void api.revealPath(`${status.dataDir}/argus.sqlite3`).catch(() => undefined)}>
                    Reveal database in Finder
                  </Button>
                ) : null}
              </div>
            </Card>

            <Card>
              <CardHead title="Security limits (this build)" />
              <div className="card-body">
                <div className="small">Sandbox</div>
                <div className="caption muted">{status.sandbox}</div>
                <div className="small" style={{ marginTop: 8 }}>Enforced today</div>
                <ul className="caption muted" style={{ margin: 0, paddingLeft: 18 }}>
                  <li>Canonical-path scope checks for every agent file read</li>
                  <li>Credential filenames and key material denied everywhere</li>
                  <li>Write proposals require explicit approval; apply re-checks scope</li>
                  <li>Process execution and clipboard access are refused, not “unimplemented but allowed”</li>
                </ul>
                <div className="small" style={{ marginTop: 8 }}>Not claimed</div>
                <div className="caption muted">
                  Kernel-level isolation on macOS. On Linux, a bubblewrap adapter is scaffolded in the roadmap and is not yet
                  wired into the desktop build.
                </div>
              </div>
            </Card>

            <Card>
              <CardHead title="About" />
              <div className="card-body">
                <div className="row-tight">
                  <Badge tone="brand">ArgusOS {status.version}</Badge>
                  <Badge tone="neutral">Apache-2.0</Badge>
                  <Badge tone="neutral">{status.agents} built-in agents</Badge>
                </div>
                <p className="caption muted" style={{ margin: 0 }}>
                  Design tokens adapted from Freebuff Pro UI (MIT). Your computer, your intelligence, your control.
                </p>
              </div>
            </Card>
          </div>
        </div>
      )}

      <ConfirmDialog
        open={retentionPreview !== null && retentionPreview > 0}
        title="Delete old conversations?"
        danger
        confirmLabel="Delete conversations"
        busy={retentionBusy}
        message={
          <>
            {retentionPreview} conversation{retentionPreview === 1 ? '' : 's'} and their messages older than{' '}
            {config?.retentionDays} days will be deleted. This cannot be undone. Indexed documents, folders and memories
            are not affected. Export anything you need first.
          </>
        }
        onClose={() => setRetentionPreview(null)}
        onConfirm={() => {
          const days = config?.retentionDays
          if (!days) return
          setRetentionBusy(true)
          void api
            .applyRetention(days)
            .then((removed) => {
              setRetentionPreview(null)
              setRetentionMessage(`Deleted ${removed} conversation(s).`)
              void refreshStatus()
            })
            .catch((err: unknown) =>
              setError(err instanceof Error ? err.message : 'Cleanup failed'),
            )
            .finally(() => setRetentionBusy(false))
        }}
      />
    </div>
  )
}
