# ArgusOS

> **Your Computer. Your Intelligence. Your Control.**

ArgusOS is an open-source, local-first, AI-native workspace for your own machine. It indexes the folders you
approve, lets you find files by what they *say* rather than what they are called, keeps project memory you can
inspect, and gives narrow AI agents a capability-scoped door to your files — with every decision written to an
audit log.

It is **not** a Linux distribution with a chatbot bolted on, and it is **not** a cloud service. v0.1 is a working
desktop application (Tauri 2 + React 19 + Rust) plus a CLI that shares the exact same engine.

```
┌────────────────────────────┐        ┌──────────────────────────────┐
│ Desktop (Tauri + React)    │        │ CLI (`argus`)                │
│ 8 screens, one IPC surface │        │ status/search/chat/memory/…  │
└─────────────┬──────────────┘        └──────────────┬───────────────┘
              │            argus-runtime (service)   │
              └───────────────┬──────────────────────┘
                              ▼
   ┌───────────────┬──────────────────┬─────────────────┬──────────────┐
   │ argus-storage │ argus-indexer    │ argus-providers │ argus-security│
   │ SQLite + FTS5 │ scan/extract     │ mock, local,    │ path policy,  │
   │ migrations    │ chunk + rank     │ OpenAI-compat.  │ broker, keys  │
   └───────────────┴──────────────────┴─────────────────┴──────────────┘
```

## Status (honest)

| Area | State |
|---|---|
| Folder approval + incremental indexing (text extraction, chunking, exclusions) | **Implemented, tested** |
| Full-text search with excerpts and filename fallback | **Implemented, tested** |
| Chat with streaming, persistence, cancellation, context citations | **Implemented, tested against the mock provider**; real answers need a provider you configure |
| Provider abstraction (mock / loopback / OpenAI-compatible) + local-first routing | **Implemented, unit-tested**; no bundled model, no download |
| Project memory with provenance + confirmed/inferred | **Implemented, tested** |
| Capability broker, canonical-path scope, credential denial, audit log | **Implemented, tested** (application-level, not a kernel sandbox) |
| Built-in agents with streaming runs and role manifests | **Implemented**; process execution is refused by design |
| Write proposals with explicit approval | **Implemented, tested** |
| Activity log with redaction, export, clear | **Implemented, tested** |
| Semantic/vector search | **Planned** (interface designed, deliberately not shipped before benchmarks) |
| Linux packaging, bubblewrap adapter, bootable ISO | **Planned** (see `ROADMAP.md`) |
| MCP tool integration | **Planned** |

Anything marked *Planned* is not present. No placeholder button in the UI claims otherwise.

## Quick start (macOS, Apple Silicon)

Requirements: Node 20+, Rust stable (`rustup`), Xcode command line tools. No Docker, no VM, no model download.

```bash
cd apps/desktop
npm install
npm run tauri dev        # builds and opens the desktop app
```

First run creates `~/Library/Application Support/ArgusOS/` containing `config.json`, `argus.sqlite3` and, on Linux,
`secrets/` (mode 0600).

- **Approve a folder** in *Neural Search* → it is scanned incrementally (build dirs, hidden files, credentials skipped).
- **Search** by content; excerpts highlight matches and always show the real path.
- **Add a model** in *Models*: a loopback llama.cpp server (`http://127.0.0.1:8080/v1`) or an OpenAI-compatible
  endpoint. The offline **mock** provider is always available for testing the pipeline without a model.
- **Record decisions** in *Memory*; confirmed memories are attached as project context and cited.
- **Watch everything** in *Activity*: file reads, denials, model calls, index runs.

CLI (same engine, no GUI):

```bash
cargo build -p argus-cli
./target/debug/argus --help
./target/debug/argus folders add ~/Documents/notes --label notes
./target/debug/argus index
./target/debug/argus search "database decision"
./target/debug/argus memory add "Storage" "SQLite + FTS5" --kind decision
./target/debug/argus doctor
```

Set `ARGUS_HOME=/some/dir` to use an isolated data directory (the test-suite and `scripts/bench.sh` do this).

## Privacy defaults

- **No telemetry, no accounts, no analytics.** There is no code path that uploads anything.
- Indexing is **opt-in per folder**; `.env`, key material, `.ssh`, `.aws`, `.gnupg` and friends are denied even
  inside an approved folder.
- Routing policy defaults to **local-only**; a cloud provider is refused until you change that policy *and* select it.
  There is no silent fallback between providers.
- Retrieved document text is treated as **untrusted data**, and the permission broker — not the model — decides
  what an agent may read or write.

## Testing

```bash
# Rust: 67 tests across storage, security, providers, indexer and runtime
CARGO_BUILD_JOBS=2 cargo test -p argus-storage -p argus-security -p argus-providers -p argus-indexer -p argus-runtime

# Frontend: 7 unit tests (formatting, excerpt parsing, diff summary)
cd apps/desktop && npm run typecheck && npm test

# Full check (fmt, clippy, tests, typecheck, build)
./scripts/check.sh
```

## Repository layout

```
apps/desktop/          Tauri shell + React UI (design tokens, 8 screens)
crates/argus-core/     domain types, config, errors (no I/O)
crates/argus-storage/  SQLite schema, migrations, repositories
crates/argus-indexer/  scanning, extraction, chunking, exclusions
crates/argus-security/ path policy, permission broker, redaction, credentials
crates/argus-providers/mock + OpenAI-compatible adapters, routing
crates/argus-runtime/  service layer shared by the app and the CLI
crates/argus-cli/      `argus` binary
docs/                  architecture, security, development, user guide
scripts/               dev, check, bench
packaging/             macOS/Linux packaging notes (Linux work is planned)
```

## Documentation

- `ARCHITECTURE.md` — modules, data flow, database schema, IPC
- `SECURITY.md`, `docs/security/THREAT_MODEL.md` — what is enforced, what is not
- `PERFORMANCE.md` — budgets and measured numbers
- `DECISIONS.md` — architecture decision records
- `UI_DESIGN_SYSTEM.md`, `UI_ASSET_MAP.md` — how Freebuff Pro UI was audited, adapted and attributed
- `ROADMAP.md`, `CHANGELOG.md`, `CONTRIBUTING.md`

## License

Apache-2.0 for the application code. The design foundation is adapted from **Freebuff Pro UI (MIT)** with
attribution in `UI_ASSET_MAP.md`. Model licences are the user's responsibility: nothing is bundled or downloaded.

ArgusOS v0.1 is a developer preview. A passing test suite is not a security certification.
