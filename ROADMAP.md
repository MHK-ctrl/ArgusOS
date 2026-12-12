# Roadmap

Phase numbering follows the original project brief. Status is deliberately conservative: **done** means implemented
and tested, **partial** means shipped with a documented gap, **planned** means not present.

## Phase 0 — Discovery & design foundation — **done**

Environment audit, Freebuff Pro UI audit (tokens, presets, components, docs), architecture and decision records,
UI design system and asset map, repository skeleton, licence and governance files.

## Phase 1 — Foundation — **done**

Rust workspace, Tauri 2 shell, React 19 + Vite, TypeScript, CLI, SQLite with migrations, configuration, error
taxonomy, shared service layer, initial tests, CI workflow, Freebuff-derived design system, eight working screens.

Gaps: no structured logging crate (activity log + stderr only); no auto-update.

## Phase 2 — Neural search foundation — **done (lexical), planned (semantic)**

Done: opt-in folders, incremental scanning, exclusions, metadata vs extracted text, chunking, FTS5 with bm25 and
snippets, natural-question fallback, filename fallback, re-index, removal, cancellation, preview, reveal in Finder.

Planned: optional local embeddings + hybrid ranking behind a feature flag; PDF/Office text extraction;
nested `.gitignore` and negation support; filesystem watcher (opt-in); battery-aware scheduler.

## Phase 3 — Model integration — **partial**

Done: provider trait, mock provider, OpenAI-compatible adapter with SSE streaming, model listing, health check,
local-first router with explicit policy, cancellation plumbing, keychain-backed credentials.

Not done: a real local model has **not** been run in this environment (no multi-GB download). A llama.cpp server
was not started. The adapter is therefore tested against a closed port and unit-tested, not against live tokens.
Also missing: idle model unloading (the setting is persisted but no local runtime is started by ArgusOS).

## Phase 4 — Persistent memory — **done**

Memory kinds, provenance, confirmed/inferred, project scoping, lexical search, edit/delete, JSON export, context
injection with citations, retention pruning helper (not yet scheduled).

Gaps: no automatic conversation→memory suggestion flow (by design for v0.1); retention is not run on a timer.

## Phase 5 — Agent hub — **partial**

Done: seven built-in agents with manifests, streaming runs, run history with failures, capability display,
`agent_read_file` through the broker, write proposals with approval.

Planned: user-defined agents, skill packages with schemas/integrity, per-agent model overrides in the UI,
task cancellation for agents (chat cancellation exists).

## Phase 6 — Security engine — **partial**

Done: capability model, permission broker, canonical-path enforcement, credential deny-list, redaction, audit log,
approval flow, adversarial unit/integration tests.

Planned: Linux bubblewrap adapter wired into execution, seccomp/AppArmor profile, network capability enforcement at
the process level, MCP server isolation, a TOCTOU-hardened open (openat with dirfd).

## Phase 7 — System integration — **partial**

Done: desktop app, native folder picker, reveal in Finder, dark/light theming, settings, diagnostics.

Planned: notifications, global shortcut, launch-at-login (explicit opt-in), model manager for local runtimes,
signed/notarised builds, auto-update.

## Phase 8 — Linux distribution prototype — **planned**

Base distro ADR not written yet. Intended path: minimal Debian/Ubuntu LTS base, KDE Plasma integration rather than a
new desktop environment, `.deb` + AppImage, bubblewrap sandbox for agents, ISO built in CI. **No ISO exists.**

## Phase 9 — Release engineering — **partial**

Done: README, docs, changelog, CI workflow, issue/PR templates, packaging notes, reproducible benchmark script.

Planned: signed releases, SBOM artefacts, demo media, public repository publication, v0.1.0 tag.

## Explicit non-goals (v0.1)

- A new kernel or display server.
- Bundling or auto-downloading models.
- Whole-disk or always-on indexing.
- Cloud accounts, sync, telemetry.
- A plugin marketplace.
