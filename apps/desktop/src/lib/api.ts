/**
 * The single IPC boundary.
 *
 * In the desktop shell every call becomes a Tauri command. In a plain browser
 * (design QA only) the app runs in an explicitly labelled, read-only preview
 * with fixture data — mutations fail loudly instead of pretending to work.
 */

import { invoke as tauriInvoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type {
  ActivityKind,
  ActivityRecord,
  AgentRun,
  AgentSpec,
  ArgusConfig,
  ArgusEvent,
  ChatStart,
  ChatStartAck,
  Confidence,
  ContextBundle,
  Conversation,
  DoctorCheck,
  Folder,
  Memory,
  MemoryKind,
  Message,
  NewMemoryInput,
  Project,
  ProposalStatus,
  ProviderCheck,
  ProviderInfo,
  PermissionDecision,
  ProviderInput,
  RoutingPolicy,
  ToolOutcome,
  SearchHit,
  StatusSnapshot,
  WriteProposal,
} from './types'
import { previewCall } from './preview'

export const isDesktop =
  typeof window !== 'undefined' && Object.prototype.hasOwnProperty.call(window, '__TAURI_INTERNALS__')

export class CommandError extends Error {
  constructor(message: string) {
    super(message)
    this.name = 'CommandError'
  }
}

async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  if (!isDesktop) return previewCall<T>(command, args)
  try {
    return await tauriInvoke<T>(command, args)
  } catch (error) {
    const message =
      typeof error === 'string'
        ? error
        : error instanceof Error
          ? error.message
          : 'The request failed.'
    throw new CommandError(message)
  }
}

export const api = {
  // -------------------------------------------------------------- status
  status: () => call<StatusSnapshot>('status'),
  doctor: () => call<DoctorCheck[]>('doctor'),
  revealPath: (path: string) => call<void>('reveal_path', { path }),

  // ------------------------------------------------------------- folders
  listFolders: () => call<Folder[]>('list_folders'),
  addFolder: (path: string, label?: string) => call<Folder>('add_folder', { path, label: label ?? null }),
  removeFolder: (id: string) => call<void>('remove_folder', { id }),
  setFolderEnabled: (id: string, enabled: boolean) => call<void>('set_folder_enabled', { id, enabled }),
  indexFolder: (id: string) => call<void>('index_folder', { id }),
  indexAll: () => call<void>('index_all'),

  // -------------------------------------------------------------- search
  search: (query: string, folderId?: string | null, limit?: number) =>
    call<SearchHit[]>('search', { query, folderId: folderId ?? null, limit: limit ?? 20 }),
  documentText: (id: string) => call<string>('document_text', { id }),

  // ------------------------------------------------------- conversations
  listConversations: (projectId?: string | null, limit?: number) =>
    call<Conversation[]>('list_conversations', { projectId: projectId ?? null, limit: limit ?? 50 }),
  createConversation: (projectId: string | null, title: string) =>
    call<Conversation>('create_conversation', { projectId, title }),
  conversationMessages: (id: string) => call<Message[]>('conversation_messages', { id }),
  deleteConversation: (id: string) => call<void>('delete_conversation', { id }),
  chatSend: (request: ChatStart) => call<ChatStartAck>('chat_send', { request }),
  chatCancel: (conversationId: string) => call<boolean>('chat_cancel', { conversationId }),
  previewContext: (query: string, projectId?: string | null) =>
    call<ContextBundle>('preview_context', { query, projectId: projectId ?? null }),

  // -------------------------------------------------------------- memory
  listMemories: (projectId?: string | null, kind?: MemoryKind | null) =>
    call<Memory[]>('list_memories', { projectId: projectId ?? null, kind: kind ?? null }),
  createMemory: (input: NewMemoryInput) => call<Memory>('create_memory', { input }),
  updateMemory: (id: string, title: string, body: string, confidence: Confidence) =>
    call<Memory>('update_memory', { id, title, body, confidence }),
  deleteMemory: (id: string) => call<void>('delete_memory', { id }),
  exportMemories: (projectId?: string | null) => call<unknown>('export_memories', { projectId: projectId ?? null }),
  searchMemories: (query: string) => call<Memory[]>('search_memories', { query }),

  // ------------------------------------------------------------ projects
  listProjects: () => call<Project[]>('list_projects'),
  createProject: (name: string, description: string) =>
    call<Project>('create_project', { name, description }),
  updateProject: (id: string, name: string, description: string) =>
    call<void>('update_project', { id, name, description }),
  deleteProject: (id: string) => call<void>('delete_project', { id }),
  linkFolder: (projectId: string, folderId: string) =>
    call<void>('link_folder', { projectId, folderId }),
  unlinkFolder: (projectId: string, folderId: string) =>
    call<void>('unlink_folder', { projectId, folderId }),

  // ----------------------------------------------------------- providers
  listProviders: () => call<ProviderInfo[]>('list_providers'),
  addProvider: (input: ProviderInput) => call<ProviderInfo>('add_provider', { input }),
  removeProvider: (id: string) => call<void>('remove_provider', { id }),
  checkProvider: (id: string) => call<ProviderCheck>('check_provider', { id }),

  // -------------------------------------------------------------- config
  getConfig: () => call<ArgusConfig>('get_config'),
  saveConfig: (config: ArgusConfig) => call<void>('save_config', { config }),
  setRoutingPolicy: async (policy: RoutingPolicy) => {
    const config = await call<ArgusConfig>('get_config')
    await call<void>('save_config', { config: { ...config, routingPolicy: policy } })
  },

  // -------------------------------------------------------------- agents
  listAgents: () => call<AgentSpec[]>('list_agents'),
  runAgent: (agentId: string, task: string, projectId?: string | null) =>
    call<AgentRun>('agent_run', { agentId, task, projectId: projectId ?? null }),
  cancelRun: (runId: string) => call<boolean>('cancel_run', { runId }),
  listRuns: (limit?: number) => call<AgentRun[]>('list_runs', { limit: limit ?? 20 }),

  // ------------------------------------------------------------ activity
  listActivity: (kind?: ActivityKind | null, limit?: number, offset?: number) =>
    call<ActivityRecord[]>('list_activity', { kind: kind ?? null, limit: limit ?? 100, offset: offset ?? 0 }),
  clearActivity: () => call<number>('clear_activity'),
  exportActivity: () => call<string>('export_activity'),
  previewRetention: (retentionDays: number) => call<number>('preview_retention', { retentionDays }),
  applyRetention: (retentionDays: number) => call<number>('apply_retention', { retentionDays }),

  // ----------------------------------------------------------- proposals
  listProposals: (status?: ProposalStatus | null) =>
    call<WriteProposal[]>('list_proposals', { status: status ?? null }),
  applyProposal: (id: string) => call<void>('apply_proposal', { id }),
  rejectProposal: (id: string) => call<void>('reject_proposal', { id }),
  requestFileAccess: (agentId: string, path: string) =>
    call<PermissionDecision>('request_file_access', { agentId, path }),
  agentReadFile: (agentId: string, path: string) =>
    call<ToolOutcome>('agent_read_file', { agentId, path }),
  pendingPermissions: () => call<Array<[string, { agentId: string; capability: string; resource: string; reason: string }]>>('pending_permissions'),
  resolvePermission: (requestId: string, allow: boolean) =>
    call<void>('resolve_permission', { requestId, allow }),
}

/** Subscribe to runtime events. Returns an unsubscribe function. */
export async function onArgusEvent(handler: (event: ArgusEvent) => void): Promise<() => void> {
  if (!isDesktop) return () => undefined
  const unlisten: UnlistenFn = await listen<ArgusEvent>('argus:event', (event) => handler(event.payload))
  return unlisten
}

/** Native folder picker (desktop only). */
export async function pickFolder(): Promise<string | null> {
  if (!isDesktop) return null
  const { open } = await import('@tauri-apps/plugin-dialog')
  const selected = await open({ directory: true, multiple: false, title: 'Approve a folder to index' })
  return typeof selected === 'string' ? selected : null
}
