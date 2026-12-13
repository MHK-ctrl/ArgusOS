# ArgusOS

> **Your Computer. Your Intelligence. Your Control.**

ArgusOS is an open-source, local-first, AI-native workspace for your own machine. It indexes the folders you
approve, lets you find files by what they *say* rather than what they are called, keeps project memory you can
inspect, and gives narrow AI agents a capability-scoped door to your files — with every decision written to an
audit log.

**Repository:** <https://github.com/MHK-ctrl/ArgusOS> — public. The canonical repository must remain public.

It is **not** a Linux distribution with a chatbot bolted on, and it is **not** a cloud service. v0.2 is a working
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
| One-shot, expiring permission approvals (persisted, UI + CLI) | **Implemented, tested** |
| Agent run cancellation (prompt stop, audited, cancellable) | **Implemented, tested** |
| Indexing progress events + UI counts | **Implemented, tested** |
| Retention preview + explicit cleanup (no scheduler) | **Implemented, tested** |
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
- **Agent file access** in *Agent Hub*: request → review a one-shot, ten-minute approval → read once. Outside
  approved folders the broker denies outright; approval never widens the boundary.
- **Watch everything** in *Activity*: file reads, denials, model calls, index runs.

CLI (same engine, no GUI):

```bash
cargo build -p argus-cli
./target/debug/argus --help
./target/debug/argus version
./target/debug/argus folders add ~/Documents/notes --label notes
./target/debug/argus index
./target/debug/argus search "database decision"
./target/debug/argus memory add "Storage" "SQLite + FTS5" --kind decision
./target/debug/argus doctor
```

Set `ARGUS_HOME=/some/dir` to use an isolated data directory (the test-suite and `scripts/bench.sh` do this).

## Distribution

v0.3 added two distribution wrappers around the existing CLI. v0.9 publishes the **GitHub release `v0.2.0`**
with the verified Docker archives, npm tarball, CycloneDX SBOMs, scan evidence, build-provenance attestations and
keyless archive signatures. npm publication is blocked by missing npm authentication. Docker Hub is authenticated
as `hamza27khan`, but the intended `hamzakhan2006` namespace is not owned/available; no image was pushed to a
different namespace. This is disclosed rather than bypassed.

### Native desktop application

The Tauri application remains a **native macOS application**; it is not part of the npm package or the container.

```bash
cd apps/desktop
npm install
npm run tauri build
```

See `packaging/macos/README.md` for the application bundle and signing status (unsigned developer preview).

### npm CLI installation

The npm package installs the native `argus` executable for **macOS Apple Silicon (`darwin-arm64`)** plus a small
Node.js launcher. It does not contain the desktop application.

Status: **rebuilt with the patched SQLite 3.54.1 CLI and tested locally from a tarball; not published to the npm
registry.** The tarball is attached to the GitHub release. npm publication is blocked pending account
authentication, scope-ownership confirmation and trusted-publisher configuration.

```bash
./scripts/build-npm-package.sh
npm install -g ./dist/npm/hamzakhan2006-argusos-0.2.0.tgz
argus version
argus --help
```

A reproducible install-and-run test is `./scripts/test-npm-package.sh`. On an unsupported platform npm rejects the
package (`EBADPLATFORM`); Linux and Windows npm packages are planned but not built.

The future registry command is documented but **not active**:

```bash
npm install -g @hamzakhan2006/argusos   # only after an owner-approved publish
```

See `packages/npm/argusos/README.md` for data locations, updating, uninstalling and limitations.

### Docker CLI distribution

The container contains the headless CLI only: no Tauri, no GUI, no browser stack, no server mode. It runs as
non-root UID 65532 with a read-only root filesystem, a persistent `/data` volume and no network by default.

Status: **verified in GitHub Actions**. Native `linux/amd64` and `linux/arm64` images build from the public source
and pass the full **21/21** runtime contract on native runners. Each run produces a CycloneDX SBOM, a Trivy image
scan and a GitHub build-provenance attestation. The Debian 13 distroless runtime has **0 critical/high** findings;
26 medium, 12 low and 3 unknown base-package findings remain, with no fixed Debian package at scan time. The images
are **not published to Docker Hub**. The authenticated account is `hamza27khan`; the intended `hamzakhan2006`
namespace is not owned/available, and pushing to a different namespace was not authorized. Both archives are
attached to the GitHub release and carry independently verified keyless signatures. The release uses bundled
SQLite **3.54.1** after the `RUSTSEC-2026-0459` fix.

```bash
# Build locally when a Docker runtime is available.
./scripts/build-docker-image.sh
./packaging/docker/test-image.sh

docker run --rm \
  --network none --read-only --cap-drop=ALL \
  --security-opt no-new-privileges \
  --tmpfs /tmp:rw,noexec,nosuid,size=16m \
  -e ARGUS_HOME=/data -v argusos-data:/data \
  argusos:0.2.0 status
```

Mount host documents explicitly and read-only (`-v "$PWD/docs:/workspace:ro"`); never mount the home directory or
the Docker socket. See `packaging/docker/README.md`, the Docker runbook and
`docs/reports/ARGUSOS_V09_FINAL_RELEASE_EXECUTION_REPORT.md` for image IDs, sizes, checksums, SBOMs, scan counts,
signatures, provenance and publication status.

### Distribution status

| Artifact / assurance | Built | Tested | Published publicly |
|---|---|---|---|
| macOS desktop app (unsigned) | Locally | Manual smoke | No |
| npm tarball, `darwin-arm64` | Locally, patched CLI | **11 install + 9 launcher checks** | **No** |
| Docker image, `linux/amd64` | **GitHub Actions, native** | **21 / 21** | **No** |
| Docker image, `linux/arm64` | **GitHub Actions, native** | **21 / 21** | **No** |
| SBOMs (Rust, npm, desktop, both images) | Locally + CI | **CycloneDX 1.7 schema validated** | **Yes** (`artifacts/sbom/`) |
| Image vulnerability scan | Locally + CI | **0 critical/high**; 26 medium / 12 low / 3 unknown | **Yes** (`artifacts/security/`) |
| Build provenance | GitHub Actions | **SLSA v1 attestations verified** | **Yes** (GitHub attestation API) |
| Keyless archive signatures | GitHub Actions | **Executed; Cosign `Verified OK`** | **Yes** (`artifacts/signatures/`, release assets) |
| GitHub release `v0.2.0` | GitHub | **Published with verified assets** | **Yes** |
| Docker image signatures | — | **Not possible** without a registry digest | No |
| Docker Hub / npm registry | — | **Not published**; npm auth missing; Docker namespace mismatch | **No** |

The Docker validation workflow has passed on the public repository. The npm package remains a local tarball.
“Published” is never used for a local tarball, a local image tag, or a prepared-but-unrun signing workflow. The
full evidence record is `docs/reports/ARGUSOS_V08_SUPPLY_CHAIN_AND_DISTRIBUTION_READINESS.md`.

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
# Rust: 95 tests across storage, security, providers, indexer and runtime
CARGO_BUILD_JOBS=2 cargo test -p argus-storage -p argus-security -p argus-providers -p argus-indexer -p argus-runtime

# Frontend: 7 unit tests (formatting, excerpt parsing, diff summary)
cd apps/desktop && npm run typecheck && npm test

# npm distribution launcher: 9 tests (argv, stdin, exit code, signals, platform)
node --test packages/npm/argusos/test/*.test.js

# Full check (fmt, clippy, tests, npm launcher, frontend)
./scripts/check.sh

# Docker packaging static checks (does not build an image)
bash -n scripts/*.sh packaging/docker/*.sh
shellcheck --severity=warning scripts/*.sh packaging/docker/*.sh
actionlint .github/workflows/*.yml
```

Docker image runtime tests are **not** run by `scripts/check.sh`; they require a Docker runtime and a built image.
GitHub Actions runs them on native AMD64/ARM64 runners; use `./packaging/docker/test-image.sh` locally when Docker
is available. Both architectures passed 21/21 checks on commit `c586a1c…`.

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
packages/npm/argusos/  native CLI npm package (darwin-arm64)
packaging/docker/      headless CLI Dockerfile, Compose and tests
docs/                  architecture, security, development, user guide
scripts/               dev, check, bench, npm/Docker packaging
packaging/             macOS/Linux packaging notes
```

## Version

Application **v0.2.0** (security hardening), with the **v0.9 final release execution**: public GitHub source,
green general CI, native AMD64/ARM64 Docker builds and 21/21 runtime contracts, a Debian 13 distroless runtime with
0 critical/high image findings, validated SBOMs, verified build provenance, keyless archive signatures, and a
published GitHub release. npm publication remains blocked by missing authentication; Docker Hub is authenticated
as `hamza27khan`, not the intended `hamzakhan2006` namespace, so no image is claimed. See `CHANGELOG.md`, `ROADMAP.md`,
`docs/releases/v0.2.0.md` and
`docs/reports/ARGUSOS_V09_FINAL_RELEASE_EXECUTION_REPORT.md`.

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

ArgusOS v0.2 is a developer preview. A passing test suite is not a security certification.
