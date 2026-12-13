/**
 * Read-only fixture backend for browser-based design QA.
 *
 * This file is ONLY used when the app runs outside Tauri (e.g. `npm run dev`
 * opened in a browser). The UI shows a permanent "Preview" badge, and every
 * mutation throws so nothing can be mistaken for a working action.
 */

import type {
  ActivityRecord,
  AgentRun,
  AgentSpec,
  ArgusConfig,
  DoctorCheck,
  Folder,
  Memory,
  Project,
  ProviderInfo,
  SearchHit,
  StatusSnapshot,
} from './types'

const now = Date.now()

const folders: Folder[] = [
  {
    id: 'fld_preview',
    path: '/Users/you/Projects/argus-notes',
    label: 'argus-notes',
    enabled: true,
    createdAt: now - 86_400_000 * 3,
    lastIndexedAt: now - 3_600_000,
    documentCount: 42,
  },
]

const hits: SearchHit[] = [
  {
    document: {
      id: 'doc_preview_1',
      folderId: 'fld_preview',
      path: '/Users/you/Projects/argus-notes/launch-plan.md',
      relPath: 'launch-plan.md',
      name: 'launch-plan.md',
      ext: 'md',
      size: 4210,
      mtime: now - 7_200_000,
      kind: 'text',
      indexedAt: now - 3_600_000,
      extractNote: null,
    },
    excerpt:
      'We agreed to «launch» the «startup» in March once the seed round closes. The board approved the budget on Tuesday.',
    score: -1.82,
    chunkIndex: 0,
  },
  {
    document: {
      id: 'doc_preview_2',
      folderId: 'fld_preview',
      path: '/Users/you/Projects/argus-notes/database-decision.md',
      relPath: 'database-decision.md',
      name: 'database-decision.md',
      ext: 'md',
      size: 980,
      mtime: now - 86_400_000,
      kind: 'text',
      indexedAt: now - 3_600_000,
      extractNote: null,
    },
    excerpt:
      'Database: «SQLite» with FTS5 for lexical search. Vector retrieval is deferred until benchmarks justify the cost.',
    score: -3.1,
    chunkIndex: 2,
  },
]

const memories: Memory[] = [
  {
    id: 'mem_preview_1',
    projectId: 'prj_preview',
    kind: 'decision',
    title: 'Storage engine',
    body: 'Use SQLite with FTS5 for v0.1. Revisit embeddings after measuring recall.',
    provenance: { origin: 'user', sourceRef: null, note: 'typed in project workspace' },
    confidence: 'confirmed',
    createdAt: now - 86_400_000,
    updatedAt: now - 3_600_000,
  },
  {
    id: 'mem_preview_2',
    projectId: 'prj_preview',
    kind: 'architecture',
    title: 'Agent sandbox boundary',
    body: 'The broker decides; the model never does. Deny by default, ask for the rest.',
    provenance: { origin: 'user', sourceRef: 'docs/security/THREAT_MODEL.md', note: null },
    confidence: 'confirmed',
    createdAt: now - 172_800_000,
    updatedAt: now - 172_800_000,
  },
  {
    id: 'mem_preview_3',
    projectId: null,
    kind: 'preference',
    title: 'Answer style',
    body: 'Prefer short, concrete answers with sources; no filler.',
    provenance: { origin: 'user', sourceRef: null, note: null },
    confidence: 'inferred',
    createdAt: now - 259_200_000,
    updatedAt: now - 259_200_000,
  },
]

const projects: Project[] = [
  {
    id: 'prj_preview',
    name: 'ArgusOS',
    description: 'Local-first AI workspace with inspectable memory.',
    createdAt: now - 604_800_000,
    updatedAt: now - 3_600_000,
    folderIds: ['fld_preview'],
    memoryCount: 2,
  },
]

const providers: ProviderInfo[] = [
  {
    id: 'mock',
    label: 'Mock (offline demo)',
    kind: 'mock',
    baseUrl: null,
    models: ['mock-echo'],
    defaultModel: 'mock-echo',
    hasCredential: false,
    isLocal: true,
    enabled: true,
    lastCheck: null,
  },
  {
    id: 'llama',
    label: 'llama.cpp (localhost)',
    kind: 'local',
    baseUrl: 'http://127.0.0.1:8080/v1',
    models: ['qwen2.5-3b-instruct-q4'],
    defaultModel: 'qwen2.5-3b-instruct-q4',
    hasCredential: false,
    isLocal: true,
    enabled: false,
    lastCheck: { at: now - 600_000, ok: false, message: 'Connection refused (server not started)', latencyMs: null },
  },
]

const agents: AgentSpec[] = [
  {
    id: 'research',
    name: 'Research Agent',
    purpose: 'Synthesise what your indexed documents say, with citations.',
    systemPrompt: 'Answer only from the numbered sources.',
    capabilities: ['filesystem.read'],
    needsSearch: true,
    canProposeWrites: false,
  },
  {
    id: 'coding',
    name: 'Coding Assistant',
    purpose: 'Explain code, find bugs and propose patches for review.',
    systemPrompt: 'Prefer minimal, reviewable changes.',
    capabilities: ['filesystem.read'],
    needsSearch: true,
    canProposeWrites: true,
  },
  {
    id: 'planner',
    name: 'Project Planning Agent',
    purpose: 'Turn project memory and documents into a concrete next-step plan.',
    systemPrompt: 'Ground every recommendation in provided memory.',
    capabilities: ['filesystem.read'],
    needsSearch: true,
    canProposeWrites: false,
  },
]

const activity: ActivityRecord[] = [
  {
    id: 'act_1',
    ts: now - 120_000,
    kind: 'chat',
    actor: 'user',
    summary: 'Asked mock-echo (2 sources)',
    detail: { providerId: 'mock', sources: 2 },
    status: 'ok',
    redacted: false,
  },
  {
    id: 'act_2',
    ts: now - 300_000,
    kind: 'permission',
    actor: 'agent:research',
    summary: 'filesystem.read request for /Users/you/.ssh/id_rsa',
    detail: { decision: { kind: 'deny', reason: 'protected file' } },
    status: 'denied',
    redacted: false,
  },
  {
    id: 'act_3',
    ts: now - 3_600_000,
    kind: 'index',
    actor: 'user',
    summary: 'Indexed argus-notes (42 docs)',
    detail: { added: 40, updated: 2, skipped: 6, durationMs: 1830 },
    status: 'ok',
    redacted: false,
  },
]

const runs: AgentRun[] = [
  {
    id: 'run_preview',
    agentId: 'research',
    task: 'Summarise the storage decision',
    status: 'completed',
    startedAt: now - 900_000,
    finishedAt: now - 898_000,
    error: null,
    result: 'SQLite + FTS5 was chosen for v0.1 [1]. Vector search is deferred [1].',
  },
]

const config: ArgusConfig = {
  schemaVersion: 1,
  routingPolicy: 'local-only',
  defaultProvider: 'mock',
  defaultModel: 'mock-echo',
  onboardingComplete: false,
  indexing: {
    maxFileBytes: 2 * 1024 * 1024,
    chunkChars: 1200,
    maxChunksPerDoc: 400,
    followSymlinks: false,
    respectGitignore: true,
    includeHidden: false,
    pauseOnBattery: true,
  },
  retentionDays: 365,
  idleModelShutdownSecs: 300,
  theme: 'system',
}

const status: StatusSnapshot = {
  version: '0.2.0',
  platform: 'preview (no backend)',
  dataDir: '—',
  databaseBytes: 217_088,
  schemaVersion: 2,
  folders: 1,
  documents: 42,
  textDocuments: 39,
  chunks: 318,
  indexedBytes: 2_411_724,
  providers: 2,
  routingPolicy: 'local-only',
  defaultProvider: 'mock',
  defaultModel: 'mock-echo',
  sandbox: 'preview: no enforcement in the browser',
  agents: 7,
}

const doctorChecks: DoctorCheck[] = [
  { name: 'data directory', ok: true, detail: '/Users/you/Library/Application Support/ArgusOS' },
  { name: 'database', ok: true, detail: 'schema v2 · 212 KB' },
  { name: 'providers', ok: true, detail: 'Mock (offline demo)' },
  { name: 'secret store', ok: true, detail: 'macOS Keychain' },
  { name: 'sandbox', ok: true, detail: 'preview mode' },
]

class PreviewMutationError extends Error {
  constructor(command: string) {
    super(
      `“${command}” is disabled in the browser preview. Open the desktop app (npm run tauri dev) to make changes.`,
    )
    this.name = 'PreviewMutationError'
  }
}

export async function previewCall<T>(command: string, _args?: Record<string, unknown>): Promise<T> {
  const respond = (value: unknown) => value as T
  switch (command) {
    case 'status':
      return respond(status)
    case 'doctor':
      return respond(doctorChecks)
    case 'list_folders':
      return respond(folders)
    case 'list_memories':
      return respond(memories)
    case 'list_projects':
      return respond(projects)
    case 'list_providers':
      return respond(providers)
    case 'list_agents':
      return respond(agents)
    case 'list_runs':
      return respond(runs)
    case 'list_activity':
      return respond(activity)
    case 'list_proposals':
      return respond([])
    case 'list_conversations':
      return respond([])
    case 'conversation_messages':
      return respond([])
    case 'pending_permissions':
      return respond([])
    case 'get_config':
      return respond(config)
    case 'search':
      return respond(hits)
    case 'search_memories':
      return respond(memories.filter((m) => m.title.toLowerCase().includes('storage')))
    case 'document_text':
      return respond(
        '# Launch plan\n\nWe agreed to launch the startup in March once the seed round closes.\n\nThe board approved the budget on Tuesday.',
      )
    case 'export_memories':
      return respond({ schema: 'argusos.memory.v1', memories })
    case 'export_activity':
      return respond(activity.map((a) => JSON.stringify(a)).join('\n'))
    case 'chat_cancel':
      return respond(false)
    case 'cancel_run':
      return respond(false)
    // The approval dialog is a UI-only preview: it is clearly labelled as a
    // browser preview and no backend decision is made or stored.
    case 'request_file_access':
      return respond({
        kind: 'needsApproval',
        reason: 'Preview request: the desktop shell is required to approve real access.',
        requestId: 'apr_preview',
      })
    case 'resolve_permission':
      return respond(undefined)
    case 'agent_read_file':
      return respond({
        kind: 'allowed',
        content: '# Launch plan\n\nWe agreed to launch the startup in March once the seed round closes.',
        truncated: false,
        bytes: 92,
      })
    case 'preview_retention':
      return respond(2)
    case 'apply_retention':
      return respond(0)
    default:
      throw new PreviewMutationError(command)
  }
}
