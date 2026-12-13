# Architecture

ArgusOS v0.2 is a userspace platform: a Rust engine, a Tauri desktop shell and a CLI. v0.3 adds distribution
wrappers around the **CLI** (npm and a headless container); the Linux distribution (Phase 8) remains unimplemented.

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

One SQLite file, WAL mode, `PRAGMA user_version` migrations (`SCHEMA_VERSION = 2`).

| Table | Purpose |
|---|---|
| `folders` | approved roots (path is unique) |
| `documents` | one row per indexed file, `kind ∈ {text, metadata}` |
| `chunks` + `chunks_fts` | text chunks and the FTS5 index (external content, triggers keep it in sync) |
| `projects`, `project_folders` | saved scopes |
| `memories` | title/body + mandatory provenance + confidence |
| `conversations`, `messages` | history; messages store `context_refs` JSON |
| `activity` | append-only audit log (already redacted) |
| `providers`, `grants` | provider config (no secrets), scoped permission grants (one-shot + expiry) |
| `approvals` (v2) | pending permission requests; 10-minute expiry; deleted-and-returned on resolution |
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

## Approvals, cancellation, progress (v0.2)

**Approvals.** An agent request is evaluated by the broker. `NeedsApproval` becomes a row in `approvals` (schema
v2) with a ten-minute expiry; the UI/CLI resolves it. Approval creates a one-shot grant scoped to the exact path;
the next successful read consumes and deletes it. `Deny` is final: outside the approved folders no approval can
widen the boundary. Pending approvals survive restarts and expire automatically.

**Cancellation.** Chat turns own an `Arc<AtomicBool>` stored in a bounded map with an RAII guard that removes it on
every exit. Agent runs have the same plus a `(agent_id, flag)` entry, so `cancel_run` can also invalidate that
agent's pending approvals. Provider sinks return `bool`: `false` stops the SSE read loop and drops the connection.
Cancelled runs are persisted as `cancelled` with no partial answer.

**Progress.** The indexer reports `(scanned, added, updated, skipped, bytes_read)` at most every 100 files or
250 ms. The service emits `indexProgress` keyed by folder; the UI clears it on `indexFinished`. No percentage is
invented.

**Retention.** No scheduler. `preview_retention(days)` counts; `apply_retention(days)` deletes conversations and
their messages only, logs the count, and is reachable only through a destructive confirm. Documents, folders and
memories are untouched.

## Distribution packaging (v0.3)

Both distributions package the **same** `argus-cli` binary; neither reimplements commands and neither includes the
Tauri application.

- **npm** (`packages/npm/argusos/`): a platform-restricted package (`os: darwin`, `cpu: arm64`) containing the
  release binary under `vendor/darwin-arm64/` and a small Node launcher. The launcher resolves the package root,
  checks the binary, and `spawn`s it directly with an argv array (`shell: false`), inheriting stdio and forwarding
  `SIGINT`/`SIGTERM`/`SIGHUP`. Exit codes are propagated; there is no JavaScript CLI parser.
- **Container** (`packaging/docker/`): multi-stage build. The Rust builder compiles only `argus-cli` after removing
  the desktop workspace member from the copied manifest; the runtime is distroless `cc-debian13:nonroot` with the
  binary as the direct entrypoint, `/data` as `ARGUS_HOME`, and no shell, Node, Rust, frontend or server mode. The
  pinned native amd64/arm64 CI workflow runs a 21-check runtime contract and produces SBOM, vulnerability-scan and
  build-provenance evidence. Docker is not available locally, so local builds correctly report `SKIP`.
- **Data**: both distributions use the existing `argus-core::config::default_data_dir()` / `ARGUS_HOME` and the same
  SQLite schema. CLI behaviour and path policy are unchanged in a container; the PermissionBroker remains the
  authority inside it, and Docker adds an outer isolation boundary, not a replacement.

## Platform adapters

`ArgusService::sandbox_capability()` reports what this build can enforce:

- **macOS** — application-level path enforcement only. No claim of kernel sandboxing.
- **Linux** — detects `bwrap`; the adapter is scaffolded in the roadmap, not wired into the desktop build yet.

Capabilities are identical on both; the *strength* of enforcement differs, and the UI says so.

## Frontend

React 19 + Vite, no UI framework, no animation library. Tokens (`--fb-*`) are adapted from Freebuff Pro UI; see
`UI_DESIGN_SYSTEM.md`. All IPC goes through `src/lib/api.ts`; a browser-only, read-only fixture backend exists for
design QA and refuses every mutation.

## Non-goals for v0.2/v0.3

Kernel work, a new display server, bundled models, automatic whole-disk indexing, remote sync, multi-user
accounts, a plugin marketplace, and running the Tauri desktop GUI inside the container. Each is either a later
phase or explicitly rejected in `DECISIONS.md`.
