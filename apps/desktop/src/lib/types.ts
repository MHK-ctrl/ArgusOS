/** Types mirroring the Rust service's serde output (`rename_all = "camelCase"`). */

export type Timestamp = number

export interface Folder {
  id: string
  path: string
  label: string
  enabled: boolean
  createdAt: Timestamp
  lastIndexedAt: Timestamp | null
  documentCount: number
}

export type DocKind = 'text' | 'metadata'

export interface Document {
  id: string
  folderId: string
  path: string
  relPath: string
  name: string
  ext: string
  size: number
  mtime: number
  kind: DocKind
  indexedAt: Timestamp
  extractNote: string | null
}

export interface SearchHit {
  document: Document
  excerpt: string
  score: number
  chunkIndex: number
}

export type MemoryKind =
  | 'preference'
  | 'project'
  | 'decision'
  | 'architecture'
  | 'file'
  | 'task'
  | 'note'
  | 'research'

export type Confidence = 'confirmed' | 'inferred'

export interface Provenance {
  origin: string
  sourceRef: string | null
  note: string | null
}

export interface Memory {
  id: string
  projectId: string | null
  kind: MemoryKind
  title: string
  body: string
  provenance: Provenance
  confidence: Confidence
  createdAt: Timestamp
  updatedAt: Timestamp
}

export interface Project {
  id: string
  name: string
  description: string
  createdAt: Timestamp
  updatedAt: Timestamp
  folderIds: string[]
  memoryCount: number
}

export interface ContextRef {
  kind: 'file' | 'memory' | 'conversation' | 'manual'
  label: string
  reference: string
}

export type Role = 'user' | 'assistant' | 'system'

export interface Message {
  id: string
  conversationId: string
  role: Role
  content: string
  createdAt: Timestamp
  modelId: string | null
  providerId: string | null
  contextRefs: ContextRef[]
  error: string | null
}

export interface Conversation {
  id: string
  projectId: string | null
  title: string
  createdAt: Timestamp
  updatedAt: Timestamp
  modelId: string | null
  messageCount: number
}

export type RoutingPolicy = 'local-only' | 'explicit-only' | 'cloud-allowed'
export type ProviderKind = 'mock' | 'openaicompatible' | 'local'

export interface ProviderCheck {
  at: Timestamp
  ok: boolean
  message: string
  latencyMs: number | null
}

export interface ProviderInfo {
  id: string
  label: string
  kind: ProviderKind
  baseUrl: string | null
  models: string[]
  defaultModel: string | null
  hasCredential: boolean
  isLocal: boolean
  enabled: boolean
  lastCheck: ProviderCheck | null
}

export interface ProviderInput {
  id?: string | null
  label: string
  kind: ProviderKind
  baseUrl?: string | null
  models: string[]
  apiKey?: string | null
}

export type ActivityKind =
  | 'index'
  | 'search'
  | 'chat'
  | 'agent'
  | 'permission'
  | 'memory'
  | 'project'
  | 'system'

export type ActivityStatus = 'ok' | 'denied' | 'failed' | 'pending' | 'cancelled'

export interface ActivityRecord {
  id: string
  ts: Timestamp
  kind: ActivityKind
  actor: string
  summary: string
  detail: unknown
  status: ActivityStatus
  redacted: boolean
}

export interface AgentSpec {
  id: string
  name: string
  purpose: string
  systemPrompt: string
  capabilities: string[]
  needsSearch: boolean
  canProposeWrites: boolean
}

export type RunStatus = 'queued' | 'running' | 'completed' | 'failed' | 'cancelled' | 'awaitingapproval'

export interface AgentRun {
  id: string
  agentId: string
  task: string
  status: RunStatus
  startedAt: Timestamp
  finishedAt: Timestamp | null
  error: string | null
  result: string | null
}

export type ProposalStatus = 'pending' | 'applied' | 'rejected'

export interface WriteProposal {
  id: string
  runId: string | null
  path: string
  before: string
  after: string
  createdAt: Timestamp
  status: ProposalStatus
}

export interface StatusSnapshot {
  version: string
  platform: string
  dataDir: string
  databaseBytes: number
  schemaVersion: number
  folders: number
  documents: number
  textDocuments: number
  chunks: number
  indexedBytes: number
  providers: number
  routingPolicy: RoutingPolicy
  defaultProvider: string | null
  defaultModel: string | null
  sandbox: string
  agents: number
}

export interface DoctorCheck {
  name: string
  ok: boolean
  detail: string
}

export interface IndexingConfig {
  maxFileBytes: number
  chunkChars: number
  maxChunksPerDoc: number
  followSymlinks: boolean
  respectGitignore: boolean
  includeHidden: boolean
  pauseOnBattery: boolean
}

export interface ArgusConfig {
  schemaVersion: number
  routingPolicy: RoutingPolicy
  defaultProvider: string | null
  defaultModel: string | null
  onboardingComplete: boolean
  indexing: IndexingConfig
  retentionDays: number | null
  idleModelShutdownSecs: number
  theme: string
}

export interface ChatStart {
  conversationId?: string | null
  projectId?: string | null
  providerId?: string | null
  model?: string | null
  message: string
  includeContext: boolean
  folderScope?: string | null
  systemPrompt?: string | null
}

export interface ChatStartAck {
  conversationId: string
  providerId: string
  model: string
}

export interface ContextBundle {
  refs: ContextRef[]
  prompt: string
  truncated: boolean
}

export interface NewMemoryInput {
  projectId?: string | null
  kind: MemoryKind
  title: string
  body: string
  confidence?: Confidence | null
  sourceRef?: string | null
  note?: string | null
  origin?: string | null
}

export type PermissionDecision =
  | { kind: 'allow'; rule: string }
  | { kind: 'needsApproval'; reason: string; requestId: string }
  | { kind: 'deny'; reason: string }

export type ToolOutcome =
  | { kind: 'allowed'; content: string; truncated: boolean; bytes: number }
  | { kind: 'denied'; reason: string }

export type ArgusEvent =
  | { type: 'chatStarted'; conversationId: string; runId: string }
  | { type: 'chatDelta'; conversationId: string; delta: string }
  | {
      type: 'chatCompleted'
      conversationId: string
      messageId: string
      model: string
      provider: string
      promptTokens: number | null
      completionTokens: number | null
    }
  | { type: 'chatFailed'; conversationId: string; message: string }
  | { type: 'chatCancelled'; conversationId: string }
  | { type: 'agentRunChanged'; runId: string; status: string }
  | { type: 'indexProgress'; folderId: string; scanned: number; added: number; skipped: number }
  | {
      type: 'indexFinished'
      folderId: string
      added: number
      updated: number
      removed: number
      skipped: number
      durationMs: number
    }
  | { type: 'notice'; level: string; message: string }
