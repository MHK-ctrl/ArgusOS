# ArgusOS v0.2 — Implementation report

Version bumped from `0.1.0` to `0.2.0` (workspace, desktop package, Tauri config, sidebar label). No commit was
made. Baseline `86d21c0` was clean; all changes below are working-tree modifications.

## Purpose

Make the existing application safer and more predictable without changing its architecture: close the confirmed
credential/authorization gaps, make approvals real and one-shot, make agent runs cancellable, report indexing
progress truthfully, and replace the misleading retention hint with an explicit preview+delete flow.

## Changed files

| File | Change |
|---|---|
| `crates/argus-security/src/secrets.rs` | macOS Keychain writes go through **stdin** (`security ... -w` with the value piped twice); no secret in argv; status-only errors; practical keychain read failures degrade to “no credential” |
| `crates/argus-security/Cargo.toml` | removed an unused `security-framework` experiment; added `libc` (unix) for `O_NONBLOCK` |
| `crates/argus-security/src/paths.rs` | `PathPolicy::open_read`: `O_NONBLOCK`, regular-file check, opened-FD path via `F_GETPATH` (macOS) / `/proc/self/fd` (Linux), re-check against roots after open |
| `crates/argus-security/src/broker.rs` | outside-root filesystem requests are now hard **Deny** (approval cannot widen folders); removed stale import |
| `crates/argus-runtime/src/tools.rs` | reads use `open_read`, reject FIFOs/specials, cap at 256 KiB, report true file size; `ToolOutcome` serialises for IPC |
| `crates/argus-runtime/src/service.rs` | broker-driven `agent_read_file`; one-shot approvals with 10-minute expiry; approvals persisted; proposal apply revalidation; agent `start_agent_run`/`cancel_run`; cancellation guards; index progress emission; retention preview/apply; secret lookups tolerant; version-safe cleanup |
| `crates/argus-runtime/src/chat.rs` | delta sink returns `bool`; cancel-slot guard |
| `crates/argus-runtime/src/events.rs` | `indexProgress` carries `skipped` |
| `crates/argus-runtime/src/tests.rs` | +16 tests: approvals, expiry, restart persistence, TOCTOU/proposal, cancellation, chat cleanup, retention |
| `crates/argus-providers/src/{types,mock,openai}.rs` | cancellation-aware streaming (`sink -> bool`); adapter stops reading immediately |
| `crates/argus-providers/tests/http_fixture.rs` | **new**: 7 deterministic loopback HTTP/SSE tests |
| `crates/argus-storage/src/db.rs` | migration **v2** (`approvals`), `SCHEMA_VERSION = 2`; v1 untouched |
| `crates/argus-storage/src/approvals.rs` | **new**: create/list/take/expire approvals, per-agent invalidation |
| `crates/argus-storage/src/providers.rs` | grants: explicit expiry, delete, consume-one-shot, expired cleanup |
| `crates/argus-storage/src/conversations.rs` | retention count (preview) |
| `crates/argus-storage/src/tests.rs` | +3 tests: retention boundaries, v1→v2 upgrade, cascade |
| `crates/argus-indexer/src/scan.rs` | throttled progress callback (100 files / 250 ms) |
| `crates/argus-indexer/src/tests.rs` | progress monotonicity test |
| `crates/argus-cli/src/main.rs` | `argus permissions list|request|approve|deny|read` |
| `apps/desktop/src-tauri/src/{commands,lib}.rs` | new commands: `agent_read_file`, `request_file_access`, `cancel_run`, `preview_retention`, `apply_retention`; `agent_run` returns the run record |
| `apps/desktop/src/components/ApprovalDialog.tsx` | **new** approval dialog (agent, capability, target, scope, validity, implication, deny/approve, states) |
| `apps/desktop/src/screens/Agents.tsx` | broker access panel, approval flow, Stop button, cancelled run states |
| `apps/desktop/src/screens/NeuralSearch.tsx` | live per-folder index progress |
| `apps/desktop/src/screens/Settings.tsx` | retention preview + destructive confirm; explicit “not scheduled” copy |
| `apps/desktop/src/lib/{api,types,preview}.ts` | new calls/types; preview-only fixtures for the dialog with the existing “Browser preview” label |
| docs, reports, version strings | documented below |

`git diff --stat` (tracked files only): **52 files changed, 2,303 insertions(+), 289 deletions(-)**, plus four
untracked paths (`ApprovalDialog.tsx`, `crates/argus-providers/tests/`, `approvals.rs`, `docs/reports/`). The
tracked count includes the documentation updates described below; no commit was made.

## Database migration

**v2, additive**: `CREATE TABLE approvals (...)` + expiry index. No historical migration was edited, no column
was dropped, no data rewritten. A v0.1 database upgrades in place; a test simulates v1 (`DROP TABLE approvals;
PRAGMA user_version=1`) and verifies folders, index and search still work after reopening.

**Rollback:** a v0.1 binary sees `user_version = 2`, decides there is nothing to do, and ignores the extra table.
Only pending approvals are lost on downgrade.

## Behaviour changes the user will notice

1. **Reading a file as an agent now requires an approval** (once, ten minutes, exact path) even inside an approved
   folder. Previously reads succeeded silently. This is deliberate: the broker is now the only authority.
2. **Denying or ignoring changes nothing**; denial leaves no grant.
3. **Agent runs can be stopped**, and cancelled runs are persisted as `cancelled` with no partial answer.
4. **Indexing shows scanned/added/skipped counts** while it runs; completion still arrives as one summary.
5. **Retention is manual**: preview shows a count; deletion requires a destructive confirm; documents, folders and
   memories are never touched.
6. `agent_run` returns the run immediately; the UI stores its id for cancellation. The CLI keeps its blocking
   `agents run`.

## Deliberately not done

Semantic search, embeddings, model downloads, Ollama/OpenCode, MCP, bubblewrap/Linux packaging, code signing,
auto-update, global shortcuts, user-defined skills, shell execution. No new paid service, VM or container was
used. No model was downloaded.
