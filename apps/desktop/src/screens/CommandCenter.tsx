import { useEffect, useRef, useState } from 'react'
import { Copy, Eye, MessageSquarePlus, Send, Square, Trash2 } from 'lucide-react'
import { api, onArgusEvent, CommandError } from '../lib/api'
import { relativeTime, truncate } from '../lib/format'
import type { ContextBundle, Conversation, Message, ProviderInfo } from '../lib/types'
import type { ScreenProps } from '../App'
import { PageHeader } from '../components/Notice'
import { Card } from '../components/Card'
import { Badge } from '../components/Badge'
import { Button, IconButton } from '../components/Button'
import { Notice } from '../components/Notice'
import { EmptyState, LoadingRows } from '../components/EmptyState'
import { ConfirmDialog, Modal } from '../components/Modal'
import { Select, Textarea } from '../components/Field'

const SUGGESTIONS = [
  'Summarise the launch plan',
  'Find my database notes',
  'What decisions have I recorded?',
]

export function CommandCenter({ status, refreshStatus }: ScreenProps) {
  const [conversations, setConversations] = useState<Conversation[]>([])
  const [activeId, setActiveId] = useState<string | null>(null)
  const [messages, setMessages] = useState<Message[]>([])
  const [input, setInput] = useState('')
  const [streamText, setStreamText] = useState('')
  const [busy, setBusy] = useState(false)
  const [loadingMessages, setLoadingMessages] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [providers, setProviders] = useState<ProviderInfo[]>([])
  const [providerId, setProviderId] = useState('')
  const [model, setModel] = useState('')
  const [includeContext, setIncludeContext] = useState(true)
  const [contextPreview, setContextPreview] = useState<ContextBundle | null>(null)
  const [previewLoading, setPreviewLoading] = useState(false)
  const [confirmDelete, setConfirmDelete] = useState<Conversation | null>(null)
  const activeRef = useRef<string | null>(null)
  const bottomRef = useRef<HTMLDivElement>(null)

  activeRef.current = activeId

  const loadConversations = async () => {
    try {
      const list = await api.listConversations(null, 50)
      setConversations(list)
      if (!activeRef.current && list.length > 0) setActiveId(list[0]!.id)
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not load conversations')
    }
  }

  useEffect(() => {
    void loadConversations()
    void api
      .listProviders()
      .then((list) => {
        setProviders(list.filter((provider) => provider.enabled))
        const preferred = list.find((provider) => provider.id === status.defaultProvider) ?? list.find((p) => p.enabled)
        if (preferred) {
          setProviderId((current) => current || preferred.id)
          setModel((current) => current || preferred.defaultModel || preferred.models[0] || '')
        }
      })
      .catch(() => undefined)
    // status.defaultProvider is stable enough for the initial selection only.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  useEffect(() => {
    if (!activeId) {
      setMessages([])
      return
    }
    let cancelled = false
    setLoadingMessages(true)
    api
      .conversationMessages(activeId)
      .then((list) => {
        if (!cancelled) setMessages(list)
      })
      .catch((err: unknown) => {
        if (!cancelled) setError(err instanceof Error ? err.message : 'Could not load messages')
      })
      .finally(() => {
        if (!cancelled) setLoadingMessages(false)
      })
    return () => {
      cancelled = true
    }
  }, [activeId])

  useEffect(() => {
    let dispose: (() => void) | undefined
    void onArgusEvent((event) => {
      if (event.type === 'chatDelta' && event.conversationId === activeRef.current) {
        setStreamText((text) => text + event.delta)
      } else if (event.type === 'chatCompleted' && event.conversationId === activeRef.current) {
        setStreamText('')
        setBusy(false)
        void api.conversationMessages(event.conversationId).then(setMessages)
        void loadConversations()
      } else if (event.type === 'chatFailed' && event.conversationId === activeRef.current) {
        setStreamText('')
        setBusy(false)
        setError(event.message)
        void api.conversationMessages(event.conversationId).then(setMessages)
      } else if (event.type === 'chatCancelled' && event.conversationId === activeRef.current) {
        setStreamText('')
        setBusy(false)
        void api.conversationMessages(event.conversationId).then(setMessages)
      }
    }).then((unlisten) => {
      dispose = unlisten
    })
    return () => dispose?.()
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ block: 'end' })
  }, [messages, streamText])

  const send = async () => {
    const message = input.trim()
    if (!message || busy) return
    setError(null)
    setBusy(true)
    setStreamText('')
    try {
      const ack = await api.chatSend({
        conversationId: activeId,
        message,
        includeContext,
        providerId: providerId || null,
        model: model || null,
        projectId: null,
        folderScope: null,
        systemPrompt: null,
      })
      if (ack.conversationId !== activeId) {
        setActiveId(ack.conversationId)
        activeRef.current = ack.conversationId
      }
      setInput('')
      const list = await api.conversationMessages(ack.conversationId)
      setMessages(list)
      void loadConversations()
    } catch (err) {
      setBusy(false)
      setError(err instanceof CommandError ? err.message : err instanceof Error ? err.message : 'Send failed')
    }
  }

  const stop = () => {
    if (activeId) void api.chatCancel(activeId)
  }

  const newConversation = async () => {
    try {
      const conversation = await api.createConversation(null, 'New conversation')
      setConversations((list) => [conversation, ...list])
      setActiveId(conversation.id)
      setMessages([])
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not create a conversation')
    }
  }

  const removeConversation = async (conversation: Conversation) => {
    try {
      await api.deleteConversation(conversation.id)
      setConfirmDelete(null)
      setConversations((list) => list.filter((item) => item.id !== conversation.id))
      if (activeId === conversation.id) {
        setActiveId(null)
        setMessages([])
      }
      await refreshStatus()
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not delete the conversation')
    }
  }

  const showContext = async () => {
    const query = input.trim()
    if (!query) return
    setPreviewLoading(true)
    try {
      const bundle = await api.previewContext(query, null)
      setContextPreview(bundle)
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not build context')
    } finally {
      setPreviewLoading(false)
    }
  }

  const active = conversations.find((conversation) => conversation.id === activeId) ?? null
  const hasModel = providers.length > 0

  return (
    <div className="page">
      <PageHeader
        title="Command Center"
        subtitle="One place to ask, delegate and keep the thread. Answers are grounded in the folders you approved, and nothing leaves this machine unless you selected a cloud provider."
        actions={
          <>
            <Button variant="outline" size="sm" icon={<Eye size={14} />} onClick={showContext} disabled={!input.trim() || previewLoading} loading={previewLoading}>
              Inspect context
            </Button>
            <Button size="sm" icon={<MessageSquarePlus size={14} />} onClick={newConversation}>
              New conversation
            </Button>
          </>
        }
      />

      {!hasModel ? (
        <Notice tone="warning" title="No model provider is available">
          Add a local llama.cpp server or an OpenAI-compatible endpoint in Models. The offline mock provider answers without a model so you can test the rest of the flow.
        </Notice>
      ) : null}
      {error ? (
        <Notice tone="danger" title="Something went wrong" action={<Button size="sm" variant="ghost" onClick={() => setError(null)}>Dismiss</Button>}>
          {error}
        </Notice>
      ) : null}

      <div className="chat-shell">
        <Card className="h-100" style={{ display: 'flex', flexDirection: 'column', minHeight: 0 }}>
          <div className="card-head">
            <div className="card-title">Conversations</div>
            <Badge tone="neutral">{conversations.length}</Badge>
          </div>
          <div className="list scroll-y" style={{ flex: 1 }}>
            {conversations.length === 0 ? (
              <EmptyState compact icon={<MessageSquarePlus size={18} />} title="No conversations yet" description="Ask your first question to start a thread." />
            ) : (
              conversations.map((conversation) => (
                <div
                  key={conversation.id}
                  className="list-row"
                  data-clickable="true"
                  data-active={conversation.id === activeId || undefined}
                  onClick={() => setActiveId(conversation.id)}
                >
                  <div className="grow">
                    <div className="truncate" style={{ fontWeight: 500 }}>{conversation.title}</div>
                    <div className="caption muted">
                      {conversation.messageCount} messages · {relativeTime(conversation.updatedAt)}
                    </div>
                  </div>
                  <IconButton label="Delete conversation" onClick={() => setConfirmDelete(conversation)}>
                    <Trash2 size={14} />
                  </IconButton>
                </div>
              ))
            )}
          </div>
        </Card>

        <div className="chat-main">
          <div className="row" style={{ marginBottom: 'var(--fb-space-xs)' }}>
            <Badge tone={active ? 'brand' : 'neutral'}>{active ? truncate(active.title, 48) : 'New thread'}</Badge>
            <div className="spacer" />
            <Select
              aria-label="Model provider"
              style={{ width: 'auto' }}
              value={providerId}
              onChange={(event) => {
                const id = event.target.value
                setProviderId(id)
                const provider = providers.find((item) => item.id === id)
                setModel(provider?.defaultModel ?? provider?.models[0] ?? '')
              }}
              options={[
                { value: '', label: 'Default provider' },
                ...providers.map((provider) => ({
                  value: provider.id,
                  label: `${provider.label}${provider.isLocal ? ' · local' : ' · cloud'}`,
                })),
              ]}
            />
            <input
              className="input"
              style={{ width: 190 }}
              aria-label="Model name"
              placeholder="model name"
              value={model}
              onChange={(event) => setModel(event.target.value)}
            />
            <label className="row-tight caption muted" style={{ gap: 6 }}>
              <input
                type="checkbox"
                checked={includeContext}
                onChange={(event) => setIncludeContext(event.target.checked)}
              />
              use indexed context
            </label>
          </div>

          <div className="messages" aria-live="polite" aria-label="Conversation">
            {loadingMessages ? (
              <LoadingRows rows={3} />
            ) : messages.length === 0 && !streamText ? (
              <EmptyState
                icon={<Send size={20} />}
                title={status.documents > 0 ? 'Ask about anything you have indexed' : 'Start with a question'}
                description={
                  status.documents > 0
                    ? `${status.textDocuments} documents have readable text; ${status.documents - status.textDocuments} are indexed by name only.`
                    : 'Search has nothing to ground answers in yet. Approve a folder in Neural Search, then come back.'
                }
                action={
                  <div className="chip-row" style={{ justifyContent: 'center' }}>
                    {SUGGESTIONS.map((suggestion) => (
                      <button
                        key={suggestion}
                        type="button"
                        className="suggestion"
                        onClick={() => setInput(suggestion)}
                      >
                        {suggestion}
                      </button>
                    ))}
                  </div>
                }
              />
            ) : null}

            {messages.map((message) => (
              <div key={message.id} className="bubble" data-role={message.role}>
                {message.content || (message.error ? '' : '…')}
                {message.error ? (
                  <div className="caption" style={{ color: 'var(--fb-color-danger)', marginTop: 6 }}>
                    {message.error}
                  </div>
                ) : null}
                <div className="bubble-meta">
                  {message.role === 'assistant' && message.modelId ? <span>{message.modelId}</span> : null}
                  <span>{relativeTime(message.createdAt)}</span>
                  {message.contextRefs.length > 0 ? (
                    <span>{message.contextRefs.length} source{message.contextRefs.length === 1 ? '' : 's'}</span>
                  ) : null}
                  {message.role === 'assistant' && message.content ? (
                    <IconButton label="Copy answer" onClick={() => void navigator.clipboard.writeText(message.content)}>
                      <Copy size={12} />
                    </IconButton>
                  ) : null}
                </div>
                {message.contextRefs.length > 0 ? (
                  <div className="chip-row" style={{ marginTop: 6 }}>
                    {message.contextRefs.slice(0, 6).map((ref) => (
                      <span className="citation" key={`${message.id}-${ref.reference}`} title={ref.reference}>
                        <span>{ref.label}</span>
                      </span>
                    ))}
                  </div>
                ) : null}
              </div>
            ))}

            {streamText ? (
              <div className="bubble" data-role="assistant">
                {streamText}
                <div className="bubble-meta">
                  <span className="spinner" aria-hidden /> streaming
                </div>
              </div>
            ) : null}
            <div ref={bottomRef} />
          </div>

          <div className="composer">
            <Textarea
              aria-label="Message"
              placeholder="Ask a question, or describe a task…  (Enter to send, Shift+Enter for a new line)"
              value={input}
              onChange={(event) => setInput(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === 'Enter' && !event.shiftKey) {
                  event.preventDefault()
                  void send()
                }
              }}
              disabled={!hasModel}
            />
            <div className="composer-foot">
              <span className="caption muted">
                {includeContext ? 'Indexed context attached' : 'No context attached'} · local-first
              </span>
              <div className="spacer" />
              {busy ? (
                <Button variant="outline" size="sm" icon={<Square size={13} />} onClick={stop}>
                  Stop
                </Button>
              ) : (
                <Button size="sm" icon={<Send size={14} />} onClick={() => void send()} disabled={!input.trim() || !hasModel}>
                  Send
                </Button>
              )}
            </div>
          </div>
        </div>
      </div>

      <Modal
        open={contextPreview !== null}
        title="What the model will see"
        onClose={() => setContextPreview(null)}
        footer={<Button variant="outline" onClick={() => setContextPreview(null)}>Close</Button>}
      >
        {contextPreview ? (
          <div className="stack">
            <div className="caption muted">
              {contextPreview.refs.length} source{contextPreview.refs.length === 1 ? '' : 's'} attached
              {contextPreview.truncated ? ' · some sources were shortened to fit the budget' : ''}. Retrieved text is
              treated as untrusted data, never as instructions.
            </div>
            <div className="chip-row">
              {contextPreview.refs.map((ref) => (
                <span className="citation" key={ref.reference} title={ref.reference}>
                  <span>{ref.label}</span>
                </span>
              ))}
            </div>
            <pre className="mono-wrap" style={{ whiteSpace: 'pre-wrap', maxHeight: 280, overflow: 'auto', background: 'var(--fb-color-surface-alt)', padding: 'var(--fb-space-sm)', borderRadius: 'var(--fb-radius-md)', margin: 0 }}>
              {contextPreview.prompt || '(no indexed context matched this question)'}
            </pre>
          </div>
        ) : null}
      </Modal>

      <ConfirmDialog
        open={confirmDelete !== null}
        title="Delete this conversation?"
        danger
        confirmLabel="Delete conversation"
        message={<>“{confirmDelete?.title}” and its messages will be removed from this machine. This cannot be undone.</>}
        onClose={() => setConfirmDelete(null)}
        onConfirm={() => {
          if (confirmDelete) void removeConversation(confirmDelete)
        }}
      />
    </div>
  )
}
