# IPC surface

The desktop shell talks to the engine through Tauri commands and one event channel. The CLI bypasses IPC and calls
the same `ArgusService` directly.

## Commands

Arguments are camelCase from JavaScript and snake_case in Rust (Tauri converts). Every command returns
`Result<T, String>`; the string is the `ArgusError` message shown verbatim in the UI.

| Command | Arguments | Returns |
|---|---|---|
| `status` | — | `StatusSnapshot` |
| `doctor` | — | `DoctorCheck[]` |
| `reveal_path` | `path` | `void` (only inside an approved folder) |
| `list_folders` | — | `Folder[]` |
| `add_folder` | `path`, `label?` | `Folder` |
| `remove_folder` | `id` | `void` |
| `set_folder_enabled` | `id`, `enabled` | `void` |
| `index_folder` | `id` | `void` (spawns a worker) |
| `index_all` | — | `void` (spawns a worker) |
| `search` | `query`, `folderId?`, `limit?` | `SearchHit[]` |
| `document_text` | `id` | `string` (≤ 20k chars) |
| `list_conversations` | `projectId?`, `limit?` | `Conversation[]` |
| `create_conversation` | `projectId`, `title` | `Conversation` |
| `conversation_messages` | `id` | `Message[]` |
| `delete_conversation` | `id` | `void` |
| `chat_send` | `request: ChatStart` | `ChatStartAck` (streams via events) |
| `chat_cancel` | `conversationId` | `boolean` |
| `preview_context` | `query`, `projectId?` | `ContextBundle` |
| `list_memories` | `projectId?`, `kind?` | `Memory[]` |
| `create_memory` | `input: NewMemoryInput` | `Memory` |
| `update_memory` | `id`, `title`, `body`, `confidence` | `Memory` |
| `delete_memory` | `id` | `void` |
| `export_memories` | `projectId?` | JSON |
| `search_memories` | `query` | `Memory[]` |
| `list_projects` / `create_project` / `update_project` / `delete_project` | … | `Project` / `void` |
| `link_folder` / `unlink_folder` | `projectId`, `folderId` | `void` |
| `list_providers` | — | `ProviderInfo[]` (never includes secrets) |
| `add_provider` | `input: ProviderInput` | `ProviderInfo` |
| `remove_provider` | `id` | `void` |
| `check_provider` | `id` | `ProviderCheck` |
| `get_config` / `save_config` | — / `config` | `ArgusConfig` / `void` |
| `list_agents` | — | `AgentSpec[]` |
| `agent_run` | `agentId`, `task`, `projectId?` | `void` (spawns a worker) |
| `list_runs` | `limit?` | `AgentRun[]` |
| `list_activity` | `kind?`, `limit?`, `offset?` | `ActivityRecord[]` |
| `clear_activity` | — | `number` removed |
| `export_activity` | — | NDJSON string |
| `list_proposals` | `status?` | `WriteProposal[]` |
| `apply_proposal` / `reject_proposal` | `id` | `void` |
| `pending_permissions` | — | `[id, PermissionRequest][]` |
| `resolve_permission` | `requestId`, `allow` | `void` |

## Events

Single channel `argus:event`, payload is an internally tagged enum (`type` in camelCase):

```json
{ "type": "chatDelta", "conversationId": "cnv_…", "delta": "text" }
```

| `type` | Fields |
|---|---|
| `chatStarted` | `conversationId`, `runId` |
| `chatDelta` | `conversationId`, `delta` |
| `chatCompleted` | `conversationId`, `messageId`, `model`, `provider`, `promptTokens`, `completionTokens` |
| `chatFailed` | `conversationId`, `message` |
| `chatCancelled` | `conversationId` |
| `agentRunChanged` | `runId`, `status` |
| `indexProgress` | `folderId`, `scanned`, `added` (emitted when a progress hook is added) |
| `indexFinished` | `folderId`, `added`, `updated`, `removed`, `skipped`, `durationMs` |
| `notice` | `level`, `message` |

The frontend attaches a listener in `App.tsx` (index/notice) and in `CommandCenter.tsx` (chat). Events carry only
non-secret data; activity details are already redacted before they are persisted, and events never include document
contents beyond what the model produced.

## Why commands are thin

No command contains a policy decision. If you can do it from the UI, you can do it from `argus` — with the same
consequences and the same audit entries.
