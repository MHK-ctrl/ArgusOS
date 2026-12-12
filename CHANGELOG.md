# Changelog

All notable changes are recorded here. Format loosely follows Keep a Changelog; versions follow SemVer once
releases are tagged.

## [0.1.0] — developer preview (unreleased)

First functional slice. Everything below was implemented in this iteration unless marked otherwise.

### Added

- **Desktop app** (Tauri 2 + React 19 + TypeScript): Command Center, Neural Search, Projects, Agent Hub, Memory,
  Models, Activity, Settings; dark and light themes; command palette (⌘K) with live file results; keyboard
  navigation (⌘1–8); responsive layout down to mobile widths.
- **CLI** `argus`: `status`, `doctor`, `folders add|list|remove`, `index`, `search`, `chat`, `models list|add|check|remove`,
  `memory list|add|search|export|delete`, `agents list|run`, `activity`, `proposals list|apply|reject`,
  `config show|set-policy`.
- **Storage**: SQLite (WAL, migrations, `user_version`), schema for folders, documents, chunks + FTS5, projects,
  memories, conversations, messages, activity, providers, grants, proposals, agent runs.
- **Indexer**: opt-in folders, incremental `(size, mtime)` checks, build/dependency/hidden exclusions, credential
  filename denial, partial `.gitignore`, UTF-8 extraction with size caps, paragraph chunking, cancellation,
  removal sync.
- **Search**: FTS5 `bm25` ranking, «guillemet» snippets rendered as data, precise `AND` → `OR` → filename fallback,
  per-folder scope, natural-question support.
- **Providers**: mock (offline), OpenAI-compatible and loopback adapters, SSE streaming, health check, model listing,
  local-first routing with explicit policy and no silent fallback.
- **Memory**: kinds, mandatory provenance, confirmed/inferred, project scope, search, edit/delete, JSON export,
  citation-aware context injection.
- **Agents**: seven built-in manifests, streaming runs, persisted history, broker-enforced file reads, write
  proposals with approval and re-check on apply.
- **Security**: capability model, canonical path policy (traversal, symlink escape, prefix collisions), credential
  deny-list, redaction of activity payloads, OS keychain credential storage, audit log with export and clear.
- **Docs & governance**: README, ARCHITECTURE, SECURITY + threat model, PERFORMANCE with measured numbers, DECISIONS
  (14 ADRs), UI_DESIGN_SYSTEM, UI_ASSET_MAP, ROADMAP, CONTRIBUTING, CODE_OF_CONDUCT, THIRD_PARTY_NOTICES, CI
  workflow, issue/PR templates, scripts (`check`, `dev`, `bench`), packaging notes.

### Known limitations

- macOS security is application-level only; no kernel sandbox.
- PDF/Office content is not extracted (metadata only, clearly labelled).
- No real model was run during development; the provider adapter is validated against a closed port and the mock.
- Linux packaging, bubblewrap adapter, ISO, MCP, semantic search: not implemented.
- No signed builds, auto-update, notifications or global shortcut.
