# Architecture

ArgusOS v0.1 is a userspace platform: a Rust engine, a Tauri desktop shell and a CLI. The Linux distribution
(Phase 8) will package this engine; it is not implemented yet.

## Layers

```
UI (React 19)  ──invoke/events──►  Tauri commands (thin)  ─┐
CLI (clap)     ────────────────────────────────────────────┤
                                                           ▼
                                            argus-runtime (ArgusService)
                          ┌──────────────────┬─────────────┬─────────────────┐
                          ▼                  ▼             ▼                 ▼
                   argus-indexer      argus-providers  argus-security   argus-storage
                          └──────────────────┴─────────────┴─────────────────┘
                                                     ▼
                                          argus-core (types, config)
```

**One service, two surfaces.** The Tauri command layer and the CLI are translation only. Business rules
(routing, indexing policy, permission decisions, redaction) live in `argus-runtime`, so the desktop app and the
CLI cannot disagree. There is no second implementation to drift.

`argus-core` performs no I/O. `argus-storage` owns SQLite. `argus-security` owns every allow/deny decision.
`argus-indexer` never decides *whether* a folder is allowed (that is the user's approval + the broker), only *how*
to read it once approved.

## Data flow: chat

1. UI sends `chat_send` with an optional conversation id, provider/model and `includeContext`.
2. `ArgusService::start_chat` resolves a provider through the router (policy-aware), creates the conversation if
   needed, and returns immediately.
3. A worker thread builds context: FTS hits (precise `AND`, then `OR` fallback, then filename), confirmed memories
   for the project. Each source becomes a `ContextRef` plus a `<source>` block.
4. The user message is persisted *with its citations*; the provider streams deltas which are forwarded as
   `argus:event` → `chatDelta`.
5. On completion the assistant message is persisted with model + provider ids and the same citations; on failure
   the error is persisted on the message and the run is logged as failed. Cancellation marks the partial message.
6. Activity records the call (tokens if the provider reports them). Credentials never enter any of these records —
   `argus-security::redact_json` runs before insert.

## Data flow: indexing

`index_folder` walks with `walkdir` (symlinks off by default), skipping build/dependency directories, hidden paths,
denied credential filenames and a *partial* `.gitignore`. Unchanged `(size, mtime)` is a no-op. Text files are read
(bounded), chunked on paragraph boundaries, and committed per document in one transaction. Removed files are deleted
from `documents`, which cascades to `chunks`, whose delete trigger keeps FTS5 consistent.

Non-text formats (PDF, Office, images, archives) are recorded as **metadata**: searchable by filename, with an
explicit `extract_note`. The UI labels them “name only” — extraction is not faked.

## Database

One SQLite file, WAL mode, `PRAGMA user_version` migrations (`SCHEMA_VERSION = 1`).

| Table | Purpose |
|---|---|
| `folders` | approved roots (path is unique) |
| `documents` | one row per indexed file, `kind ∈ {text, metadata}` |
| `chunks` + `chunks_fts` | text chunks and the FTS5 index (external content, triggers keep it in sync) |
| `projects`, `project_folders` | saved scopes |
| `memories` | title/body + mandatory provenance + confidence |
| `conversations`, `messages` | history; messages store `context_refs` JSON |
| `activity` | append-only audit log (already redacted) |
| `providers`, `grants` | provider config (no secrets), scoped permission grants |
| `proposals`, `agent_runs` | reviewable edits and agent history |

Search ranks with `bm25` and returns `snippet()` with «guillemets» around matches, which the UI converts to
highlighted runs as data (never HTML).

## Trust boundaries

1. **User instructions** — trusted.
2. **System prompts and policy** — trusted, but never the enforcement mechanism.
3. **Model output** — untrusted; may propose tool calls, cannot execute them.
4. **Retrieved documents and tool output** — untrusted data, fenced in `<source>` blocks.
5. **The permission broker** — enforces decisions outside the model, on canonical paths.

See `docs/security/THREAT_MODEL.md` for the tested attacks and the known gaps.

## Platform adapters

`ArgusService::sandbox_capability()` reports what this build can enforce:

- **macOS** — application-level path enforcement only. No claim of kernel sandboxing.
- **Linux** — detects `bwrap`; the adapter is scaffolded in the roadmap, not wired into the desktop build yet.

Capabilities are identical on both; the *strength* of enforcement differs, and the UI says so.

## Frontend

React 19 + Vite, no UI framework, no animation library. Tokens (`--fb-*`) are adapted from Freebuff Pro UI; see
`UI_DESIGN_SYSTEM.md`. All IPC goes through `src/lib/api.ts`; a browser-only, read-only fixture backend exists for
design QA and refuses every mutation.

## Non-goals for v0.1

Kernel work, a new display server, bundled models, automatic whole-disk indexing, remote sync, multi-user
accounts, and a plugin marketplace. Each is either a later phase or explicitly rejected in `DECISIONS.md`.
