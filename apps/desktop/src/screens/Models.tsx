import { useEffect, useState } from 'react'
import { CheckCircle2, Cloud, HardDrive, Plus, RefreshCw, Server, Trash2, XCircle } from 'lucide-react'
import { api } from '../lib/api'
import type { ProviderCheck, ProviderInfo, ProviderKind, RoutingPolicy } from '../lib/types'
import type { ScreenProps } from '../App'
import { PageHeader, Notice } from '../components/Notice'
import { Card, CardHead } from '../components/Card'
import { Badge } from '../components/Badge'
import { Button, IconButton } from '../components/Button'
import { EmptyState, LoadingRows } from '../components/EmptyState'
import { ConfirmDialog, Modal } from '../components/Modal'
import { Field, Input, Select } from '../components/Field'

const POLICIES: Array<{ value: RoutingPolicy; label: string; detail: string }> = [
  { value: 'local-only', label: 'Local only', detail: 'Only loopback providers may answer. A cloud provider is refused even if selected.' },
  { value: 'explicit-only', label: 'Explicit selection', detail: 'You must pick a provider for every request. No implicit default.' },
  { value: 'cloud-allowed', label: 'Cloud allowed', detail: 'Cloud providers may be used when selected. Your context leaves this machine — deliberately.' },
]

export function Models({ refreshStatus }: ScreenProps) {
  const [providers, setProviders] = useState<ProviderInfo[]>([])
  const [checks, setChecks] = useState<Record<string, ProviderCheck | 'checking'>>({})
  const [policy, setPolicy] = useState<RoutingPolicy>('local-only')
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const [adding, setAdding] = useState(false)
  const [confirmRemove, setConfirmRemove] = useState<ProviderInfo | null>(null)
  const [busy, setBusy] = useState(false)

  const [label, setLabel] = useState('')
  const [kind, setKind] = useState<ProviderKind>('local')
  const [baseUrl, setBaseUrl] = useState('http://127.0.0.1:8080/v1')
  const [models, setModels] = useState('')
  const [apiKey, setApiKey] = useState('')

  const load = async () => {
    try {
      const [providerList, config] = await Promise.all([api.listProviders(), api.getConfig()])
      setProviders(providerList)
      setPolicy(config.routingPolicy)
      setError(null)
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not load providers')
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => {
    void load()
  }, [])

  const savePolicy = async (next: RoutingPolicy) => {
    setPolicy(next)
    try {
      await api.setRoutingPolicy(next)
      await refreshStatus()
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not save the routing policy')
    }
  }

  const check = async (provider: ProviderInfo) => {
    setChecks((current) => ({ ...current, [provider.id]: 'checking' }))
    try {
      const result = await api.checkProvider(provider.id)
      setChecks((current) => ({ ...current, [provider.id]: result }))
    } catch (err) {
      setChecks((current) => ({
        ...current,
        [provider.id]: {
          at: Date.now(),
          ok: false,
          message: err instanceof Error ? err.message : 'Check failed',
          latencyMs: null,
        },
      }))
    }
  }

  const add = async () => {
    if (!label.trim()) {
      setError('Give the provider a label.')
      return
    }
    setBusy(true)
    try {
      await api.addProvider({
        label: label.trim(),
        kind,
        baseUrl: kind === 'mock' ? null : baseUrl.trim(),
        models: models
          .split(',')
          .map((model) => model.trim())
          .filter(Boolean),
        apiKey: apiKey.trim() ? apiKey.trim() : null,
      })
      setAdding(false)
      setLabel('')
      setModels('')
      setApiKey('')
      await load()
      await refreshStatus()
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not add the provider')
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="page">
      <PageHeader
        title="Models"
        subtitle="Local-first routing with an explicit escape hatch. No model is bundled, downloaded or started without you asking."
        actions={<Button size="sm" icon={<Plus size={14} />} onClick={() => setAdding(true)}>Add provider</Button>}
      />

      {error ? (
        <Notice tone="danger" title="Provider problem" action={<Button size="sm" variant="ghost" onClick={() => setError(null)}>Dismiss</Button>}>
          {error}
        </Notice>
      ) : null}

      <Card>
        <CardHead title="Routing policy" subtitle="Applies to every request, including agents." />
        <div className="card-body">
          <div className="grid grid-3">
            {POLICIES.map((option) => (
              <button
                key={option.value}
                type="button"
                className="card card-pad-sm"
                style={{
                  textAlign: 'left',
                  cursor: 'pointer',
                  borderColor: policy === option.value ? 'var(--fb-color-primary)' : undefined,
                  background: policy === option.value ? 'var(--fb-color-primary-subtle)' : undefined,
                }}
                aria-pressed={policy === option.value}
                onClick={() => void savePolicy(option.value)}
              >
                <div className="row-tight" style={{ marginBottom: 4 }}>
                  <span style={{ fontWeight: 600 }}>{option.label}</span>
                  {policy === option.value ? <Badge tone="success">active</Badge> : null}
                </div>
                <div className="caption muted">{option.detail}</div>
              </button>
            ))}
          </div>
        </div>
      </Card>

      <Card>
        <CardHead
          title="Providers"
          subtitle="API keys go to the OS credential store, never to the database or the logs."
          actions={<Badge tone="neutral">{providers.length}</Badge>}
        />
        <div className="list">
          {loading ? (
            <div style={{ padding: 'var(--fb-space-md)' }}><LoadingRows rows={3} /></div>
          ) : providers.length === 0 ? (
            <EmptyState icon={<Server size={20} />} title="No providers" description="Add a local llama.cpp server or an OpenAI-compatible endpoint." action={<Button size="sm" onClick={() => setAdding(true)}>Add provider</Button>} />
          ) : (
            providers.map((provider) => {
              const checkState = checks[provider.id]
              return (
                <div key={provider.id} className="list-row" style={{ alignItems: 'flex-start' }}>
                  <div className="grow" style={{ minWidth: 0 }}>
                    <div className="row-tight" style={{ flexWrap: 'wrap' }}>
                      <span style={{ fontWeight: 600 }}>{provider.label}</span>
                      <Badge tone={provider.isLocal ? 'success' : 'warning'}>
                        {provider.isLocal ? <HardDrive size={12} aria-hidden /> : <Cloud size={12} aria-hidden />}
                        {provider.isLocal ? 'local' : 'cloud'}
                      </Badge>
                      <Badge tone="neutral">{provider.kind}</Badge>
                      {provider.hasCredential ? <Badge tone="brand">key stored</Badge> : null}
                      {!provider.enabled ? <Badge tone="neutral">disabled</Badge> : null}
                    </div>
                    <div className="caption muted mono-wrap" style={{ marginTop: 3 }}>
                      {provider.baseUrl ?? 'built in'} · {provider.models.join(', ') || 'no models declared'}
                    </div>
                    {checkState === 'checking' ? (
                      <div className="caption muted" style={{ marginTop: 4 }}>Checking…</div>
                    ) : checkState ? (
                      <div className="row-tight caption" style={{ marginTop: 4, color: checkState.ok ? 'var(--fb-color-success)' : 'var(--fb-color-danger)' }}>
                        {checkState.ok ? <CheckCircle2 size={13} /> : <XCircle size={13} />}
                        <span>{checkState.message}</span>
                        {checkState.latencyMs != null ? <span className="muted">· {checkState.latencyMs} ms</span> : null}
                      </div>
                    ) : null}
                  </div>
                  <Button size="sm" variant="ghost" icon={<RefreshCw size={13} />} onClick={() => void check(provider)}>
                    Test
                  </Button>
                  {provider.id !== 'mock' ? (
                    <IconButton label={`Remove ${provider.label}`} onClick={() => setConfirmRemove(provider)}>
                      <Trash2 size={14} />
                    </IconButton>
                  ) : null}
                </div>
              )
            })
          )}
        </div>
      </Card>

      <Notice tone="neutral" title="What this build does not do">
        There is no bundled model and no GPU acceleration claim. A local provider expects an OpenAI-compatible server you
        started yourself (for example llama.cpp with a small quantised GGUF). The offline mock provider stays available for
        diagnostics.
      </Notice>

      <Modal
        open={adding}
        title="Add a model provider"
        onClose={() => setAdding(false)}
        footer={
          <>
            <Button variant="ghost" onClick={() => setAdding(false)}>Cancel</Button>
            <Button onClick={() => void add()} loading={busy}>Add provider</Button>
          </>
        }
      >
        <div className="stack">
          <Field label="Label" htmlFor="provider-label">
            <Input id="provider-label" value={label} onChange={(event) => setLabel(event.target.value)} placeholder="e.g. llama.cpp (localhost)" />
          </Field>
          <div className="row">
            <div style={{ width: 190 }}>
              <Field label="Type" htmlFor="provider-kind">
                <Select
                  id="provider-kind"
                  value={kind}
                  onChange={(event) => {
                    const next = event.target.value as ProviderKind
                    setKind(next)
                    if (next === 'local' && !baseUrl.startsWith('http://127.0.0.1')) setBaseUrl('http://127.0.0.1:8080/v1')
                    if (next === 'openaicompatible' && baseUrl.startsWith('http://127.0.0.1')) setBaseUrl('https://api.example.com/v1')
                  }}
                  options={[
                    { value: 'local', label: 'Local (loopback)' },
                    { value: 'openaicompatible', label: 'OpenAI-compatible' },
                  ]}
                />
              </Field>
            </div>
            <div style={{ flex: 1, minWidth: 220 }}>
              <Field label="Base URL" hint="Must include /v1 when the server expects it." htmlFor="provider-url">
                <Input id="provider-url" value={baseUrl} onChange={(event) => setBaseUrl(event.target.value)} />
              </Field>
            </div>
          </div>
          <Field label="Models" hint="Comma separated. The first becomes the default." htmlFor="provider-models">
            <Input id="provider-models" value={models} onChange={(event) => setModels(event.target.value)} placeholder="qwen2.5-3b-instruct-q4" />
          </Field>
          <Field label="API key (optional)" hint="Stored in the OS keychain. Never written to config, SQLite or logs." htmlFor="provider-key">
            <Input id="provider-key" type="password" value={apiKey} onChange={(event) => setApiKey(event.target.value)} placeholder="sk-…" autoComplete="off" />
          </Field>
        </div>
      </Modal>

      <ConfirmDialog
        open={confirmRemove !== null}
        title="Remove this provider?"
        danger
        confirmLabel="Remove provider"
        message={<>“{confirmRemove?.label}” and its stored credential will be removed. Conversations stay intact.</>}
        onClose={() => setConfirmRemove(null)}
        onConfirm={() => {
          if (!confirmRemove) return
          void api
            .removeProvider(confirmRemove.id)
            .then(async () => {
              setConfirmRemove(null)
              await load()
              await refreshStatus()
            })
            .catch((err: unknown) => setError(err instanceof Error ? err.message : 'Could not remove the provider'))
        }}
      />
    </div>
  )
}
