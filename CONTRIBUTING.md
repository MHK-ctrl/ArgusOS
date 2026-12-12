# Contributing to ArgusOS

Thanks for taking the time to contribute. This project values correctness, privacy and honest documentation over
feature count.

## Prerequisites

- macOS (Apple Silicon tested) or Linux
- Node 20+ and npm
- Rust stable via [rustup](https://rustup.rs) (user-local; no sudo)
- Xcode Command Line Tools on macOS (`xcode-select --install`)
- SQLite is compiled in — no system package needed

No Docker, no VM, no model download is required to develop or test.

## First run

```bash
cd apps/desktop
npm install
npm run tauri dev
```

The first launch creates `~/Library/Application Support/ArgusOS/` (macOS) or `~/.local/share/argusos/` (Linux).
Use `ARGUS_HOME=/tmp/argus-dev` to keep experiments isolated.

## Before you open a pull request

```bash
./scripts/check.sh
```

That runs, in order: `cargo fmt --check`, `cargo clippy -- -D warnings`, the Rust test suite, `npm run typecheck`,
`npm test` and `npm run build`. All must pass.

## Code conventions

- **Layering:** domain types in `argus-core`; I/O in `argus-storage`/`argus-indexer`; every allow/deny in
  `argus-security`; business rules in `argus-runtime`. The Tauri layer and CLI stay thin.
- No `.unwrap()` on user input or filesystem access in library code; return `ArgusError` and let the caller decide.
- Comments explain *why*, not *what*. Public items get doc comments.
- Keep modules focused; a 2,000-line file needs a reason.
- Frontend: token-only styling (`--fb-*`). No raw hex colours in components. No new animation/3D dependency without a
  measured reason (see `PERFORMANCE.md`).
- Accessibility is part of the definition of done: focus states, labels, keyboard paths.

## Security rules for contributors

1. Never let a model decide a permission. All decisions go through `PermissionBroker`.
2. Never add a raw filesystem operation that takes a model-supplied path without `PathPolicy::resolve`.
3. Never log a credential. Use `redact_json` for structured details.
4. Never add a silent provider fallback.
5. New capabilities require: enum entry, broker rule, UI label, tests, and a threat-model update.

## Adding a provider adapter

1. Implement `argus_providers::ModelProvider` (stream, check, list models).
2. Normalise errors into `ProviderError`; include no credentials in messages.
3. Register it in `ArgusService::rebuild_registry`.
4. Add unit tests that do not require network (construct the adapter, assert validation paths).
5. Document the licence and model terms in `THIRD_PARTY_NOTICES.md` if you add a dependency.

## Adding a built-in agent

Add an `AgentSpec` in `crates/argus-runtime/src/agents.rs` with the narrowest capability list that works. Prefer
`filesystem.read` only. If it needs writes, rely on proposals and say so in the purpose text.

## Reporting bugs

Use the issue template. Include: OS, version, exact steps, expected vs actual, and the relevant Activity record
(export from the Activity screen — it is local and already redacted). Do **not** paste credentials.

## Security reports

See `SECURITY.md`. Do not open a public issue for a vulnerability.

## Licence

By contributing you agree your work is licensed under Apache-2.0.
