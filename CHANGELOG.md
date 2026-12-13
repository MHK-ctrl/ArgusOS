# Changelog

All notable changes are recorded here. Format loosely follows Keep a Changelog; versions follow SemVer once
releases are tagged.

## [npm 0.2.1 packaging patch] — trusted publishing and provenance (2026-12-13)

The native application remains **0.2.0**; this is an npm packaging patch containing the same verified CLI.

### Fixed

- Added exact `repository`, `homepage` and `bugs` metadata to `packages/npm/argusos/package.json`, satisfying npm
  trusted-publishing repository matching.
- Updated `npm-publish.yml` to install npm **11.12.1** (trusted publishing requires ≥11.5.1), verify the package
  metadata, upload the exact built tarball, and publish that file directly with provenance.
- Pinned the remaining CI actions to immutable commits.

### Published

- `@hamzakhan2006/argusos@0.2.1` through GitHub Actions OIDC.
- Trusted publisher status: **Valid**.
- npm provenance: **SLSA v1 verified**.
- Tarball: 2,069,196 bytes, SHA-256
  `0282f46b6b74672960f03e85910d0c99176f45be52125f3d689eaa6bcdf8094f`.
- Clean installation and 11/11 installation checks passed from the registry tarball.

## [Final distribution completion] — npm, Docker Hub and registry signing (2026-12-13)

Application remains **0.2.0**.

### Published

- npm: [`@hamzakhan2006/argusos@0.2.0`](https://www.npmjs.com/package/@hamzakhan2006/argusos), tarball
  SHA-256 `6e754c95b80bbc221235e43885f83c3e20d349cba429110e21b394a0754580a2`, 11/11 install checks.
- Docker Hub: [`hamza27khan/argusos:0.2.0`](https://hub.docker.com/r/hamza27khan/argusos), public, with
  AMD64/ARM64 architecture tags and a verified multi-arch manifest.
- Both registry images and the manifest have keyless Cosign signatures verified against their exact digests.
- Native AMD64/ARM64 pull, CLI, schema and no-shell checks passed against the public image.

### Notes

- The first npm `0.2.0` publication used the owner’s 2FA-authenticated session. A GitHub Actions trusted
  publisher is configured for `MHK-ctrl/ArgusOS` / `npm-publish.yml` and awaits its first OIDC-validated publish.
- No npm provenance was generated for the manual first publication.
- No moving `0.2` or `latest` Docker tag was created.

## [v0.9 final release execution] — GitHub release, signing, blocked registry publications (2026-12-13)

Application remains **0.2.0**.

### Added

- Executed keyless Sigstore archive signing through `.github/workflows/sign-release.yml` using GitHub Actions OIDC.
  Both archive signatures independently verify with Cosign v3.1.6 against the exact SHA-256 values and workflow
  identity. Bundles are in `artifacts/signatures/` and attached to the release.
- Published GitHub tag and release `v0.2.0` with the two Docker archives, npm tarball, five SBOMs, scan summary,
  verification instructions, signature bundles and checksums.
- `docs/reports/ARGUSOS_V09_FINAL_RELEASE_EXECUTION_REPORT.md`,
  `docs/releases/v0.2.0-verification.md`, and the release asset manifest.

### Verified

- General CI and Docker validation remain green. Final images have **0 critical/high**, 26 medium, 12 low and 3
  unknown findings; the pinned Debian 13 base digest is unchanged and no fixed trixie package is available for the
  remaining advisories.
- Both archives retain their original SHA-256 values and SLSA v1 provenance.
- npm tarball remains 2,019,134 bytes / `6e754c95…` with SQLite 3.54.1, 9/9 launcher and 11/11 installation checks.
- npm dry-run workflow completed successfully without publishing.

### Blocked, not claimed

- **npm registry publication:** no authenticated npm session, expired local token, unconfirmed `@hamzakhan2006`
  scope ownership, and no trusted-publisher configuration. The tarball is a release asset only.
- **Docker Hub publication:** Docker Hub is authenticated as `hamza27khan`, while the intended `hamzakhan2006`
  namespace has no public record and is not owned by that account. No repository or registry credential is
  available for the intended namespace, and pushing to a different namespace was not authorized. No registry
  digest or image signature exists. Docker archives are release assets that must be loaded with `docker load`.

## [v0.8 supply-chain milestone] — SBOMs, image scans, provenance, distribution readiness (2026-12-13)

Application remains **0.2.0**. Nothing was published to npm, Docker Hub or GitHub Releases; no tag was created.

### Fixed

- **Two HIGH base-image CVEs** (`CVE-2026-136270` in `libc6`, `CVE-2026-84782` in `libssl3`) were removed by
  moving the pinned runtime from `cc-debian12:nonroot` to `cc-debian13:nonroot`
  (`sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd`). Both final images now scan with
  **0 critical/high**, 26 medium, 12 low and 3 unknown base-package findings.

### Added

- CycloneDX 1.7 SBOMs for the Rust source, desktop dependencies, npm `darwin-arm64` package, and both Docker
  images, validated against the official schema and published under `artifacts/sbom/`.
- CI image SBOM generation and Trivy scanning in `.github/workflows/docker-validation.yml`, with per-architecture
  evidence uploaded alongside each archive.
- GitHub build-provenance attestations (SLSA v1) for both image archives; verified against the archive SHA-256
  values and the `docker-validation.yml@refs/heads/main` identity.
- Public sanitized scan summary and raw reports under `artifacts/security/`, plus provenance instructions under
  `artifacts/provenance/`.
- Manual-only `.github/workflows/sign-release.yml` for keyless Sigstore blob signing (not run).
- Manual-only `.github/workflows/npm-publish.yml` for a future trusted-publishing release (not run).
- `docs/reports/ARGUSOS_V08_SUPPLY_CHAIN_AND_DISTRIBUTION_READINESS.md` and draft v0.2.0 release notes/assets.

### Verified

- General CI run `49112142725` and Docker run `49112142669` both **success** on commit `c586a1c…`.
- Docker images: AMD64 `sha256:939d6047…` (32,072,852 bytes) and ARM64 `sha256:5f8b13d3…` (42,271,357 bytes),
  each **21/21** runtime checks.
- npm tarball remains 2,019,134 bytes with SHA-256 `6e754c95…`, SQLite 3.54.1, **9/9 launcher** and
  **11/11 installation** checks.
- `cargo audit`: **0 vulnerabilities**; one informational unmaintained `chrono 0.4.46` warning
  (`RUSTSEC-2026-0543`) with no patched release.

### Not done

- npm publication, Docker Hub login/push/repository, GitHub tag/release, and keyless signing. These require
  separate owner authorization.

## [v0.7 release candidate] — public source, SQLite security fix, verified multi-arch Docker (2026-12-13)

Application remains **0.2.0**. No npm package, Docker image, tag or GitHub release was published.

### Added

- Public repository `MHK-ctrl/ArgusOS` and coherent source publication.
- `docs/reports/ARGUSOS_FINAL_RELEASE_CANDIDATE_REPORT.md` with verified image IDs, sizes, checksums and CI evidence.

### Fixed

- **`RUSTSEC-2026-0459`**: upgraded `rusqlite` to 0.41.1 / `libsqlite3-sys` 0.39.1, bundling SQLite **3.54.1** in the
  CLI, npm binary and both Docker images. `cargo audit` now reports 0 vulnerabilities.
- CI audit check-run permission (`checks: write`); macOS runner label (`macos-latest`); macOS-only npm launcher
  integration tests now skip on unsupported platforms; Docker test corpus made traversable by non-root UID 65532.

### Verified

- General CI: Linux Rust, macOS Rust/audit, and frontend all pass on commit `060099b…`.
- Docker: native `linux/amd64` (28,011,375 bytes) and `linux/arm64` (38,209,790 bytes), **21/21 runtime checks each**.
- npm: rebuilt `darwin-arm64` tarball with SQLite 3.54.1, 9/9 launcher and 11/11 install checks.
- Local gate: 95 Rust tests, 7 frontend tests, `./scripts/check.sh` exit 0.

### Not done

- npm registry publication, Docker Hub push, GitHub tag/release, SBOM, image-level vulnerability scan, signing or
  provenance. These require separate owner authorization/tooling.



Application remains **0.2.0**. No image was built, pushed, signed or published. Docker is still unavailable on
the development Mac.

### Added

- `.github/workflows/docker-validation.yml`: pinned `actions/checkout`/`actions/upload-artifact` SHAs, native
  `linux/amd64` and `linux/arm64` matrix jobs, 21-check image tests, image metadata/logs and per-arch image archives
  uploaded as CI artifacts. No registry login, push or publication.
- `docs/deployment/DOCKER_BUILD_AND_PUBLICATION_RUNBOOK.md` and v0.4 engineering reports (public technical subset).
- `ARGUS_EXPECT_PLATFORM` support in the image test script and local image ID/platform/size/build-time output in the
  build script.

### Changed

- Dockerfile build layer now guards desktop-member removal, verifies the produced binary is an ELF 64-bit
  executable, and sets `/data` mode 0700 for the non-root owner.
- `packaging/docker/test-image.sh` expanded from 14 to **21 checks**: OCI labels, hardened run profile, broker denial
  for an unapproved mounted folder, SQLite WAL/schema inspection via `docker cp` + Python, exit-code propagation,
  no-shell check and explicit platform assertion. It refuses to reuse pre-existing volumes/containers.
- `scripts/test-npm-package.sh` selects the newest local tarball without `ls`/shellcheck warning.

### Verified locally

- npm tarball rebuilt; **11/11 install checks** and **9/9 launcher tests** pass.
- Distroless `cc-debian12:nonroot` arm64/amd64 layer contents inspected read-only: glibc, libgcc, libstdc++, CA
  roots, `nonroot:65532`, no `/bin/sh` or `/bin/bash`.
- `actionlint` passes both workflows; `shellcheck` passes all packaging scripts; YAML parses.

### Not verified

- Docker image build, image size/digest, runtime, WAL-on-volume, volume ownership, broker test in-container.
- Neither architecture is built; no CI workflow has been executed.
- No SBOM, vulnerability scan, signature or provenance attestation exists.
- No Docker Hub/npm publication.

## [v0.3 packaging milestone] — distribution packaging (2026-12-13)

Packaging milestone only: the application remains **0.2.0** and the artifacts are versioned 0.2.0. No npm publish,
Docker Hub push, tag, commit or deployment was performed.

### Added

- npm package `@hamzakhan2006/argusos` under `packages/npm/argusos/`: native `darwin-arm64` CLI, Node.js launcher,
  Apache-2.0 license, README and 9 launcher tests. Local tarball is 1.9 MB compressed / 3.9 MB unpacked.
- `argus version` subcommand (alongside `--version`), handled before the database is opened so it works with an
  absent or read-only data directory.
- `scripts/build-npm-package.sh` (release build, binary/platform checks, credential scan, pack, tarball inspection)
  and `scripts/test-npm-package.sh` (isolated global prefix, real CLI smoke tests, cleanup).
- `packaging/docker/Dockerfile`: CLI-only multi-stage build on pinned `rust:1.100.1-bookworm`, distroless non-root
  runtime, `/data` volume, direct `argus` entrypoint.
- `packaging/docker/test-image.sh` (14 container checks, isolated named volume, refuses pre-existing volume names),
  `scripts/build-docker-image.sh`, `packaging/docker/compose.yaml` and `.dockerignore`.
- v0.3 engineering reports (public technical subset) and Docker/npm documentation.

### Changed

- `scripts/check.sh` now runs the npm launcher tests as part of the gate.
- `.gitignore` excludes generated npm vendor/license/tarball and Docker tar artifacts.
- README documents the desktop, npm and container distribution surfaces and their true status.

### Not verified

- Docker image build/runtime/security tests: Docker is not installed on this machine. The Dockerfile is statically
  reviewed only; the image is not claimed to be built, tested or published.
- Linux and Windows npm packages: not built or tested.

## [0.2.0] — security hardening (2026-12-13)

Independent audit + remediation. No commit/publish was performed as part of the milestone.

### Security

- **Fixed (High):** macOS Keychain credentials were passed in process arguments. The secret is now written to
  `security`'s stdin; argv carries only the non-secret label. Errors report only exit status.
- **Fixed (High):** approvals created permanent, reusable grants. Approvals are now persisted (schema **v2**),
  expire after 10 minutes, are bound to one exact path and are **consumed** by a successful read.
- **Fixed (High):** grants were treated as path roots, letting an approval widen the approved-folder boundary.
  Roots now come only from approved folders; outside-root requests are hard-denied.
- **Fixed (Medium):** agent reads bypassed the broker. Reads now go through `PermissionBroker`; `NeedsApproval`
  denies until resolved.
- **Fixed (Medium):** proposal apply could be redirected by a content swap or a pre-created temp symlink. Apply
  now revalidates unchanged content, refuses symlink targets, uses `create_new` + `atomic rename`, and rejects
  if the file changed after review.
- **Fixed (Medium):** pending approvals were in-memory only. Migration v2 (`approvals`) makes them survive
  restarts and lets the CLI resolve them.
- Reads verify the **opened descriptor's** real path (`F_GETPATH` / `/proc/self/fd`), reject non-regular files,
  and open with `O_NONBLOCK`. TOCTOU is narrowed, not eliminated (documented).
- `doctor`/Settings report the credential backend accurately.

### Agents & indexing

- Agent runs can be cancelled (`cancel_run`), with persisted `cancelled` status, no saved partial answer, pending
  approvals invalidated, and cancellation state cleaned up. Provider streams stop promptly.
- Chat cancel flags are removed on every exit path.
- Indexing emits throttled `indexProgress` (scanned/added/skipped) per folder; UI shows live counts.
- Retention is explicit: preview count → destructive confirm → delete conversations+messages only. No scheduler.

### Provider verification

- Deterministic loopback HTTP/SSE fixture (7 tests): multi-chunk/Unicode/usage, malformed events, HTTP 401 with
  no key leakage, interrupted stream, cancellation, `/models` check, no key in request line. **No real model was
  run.**

### UI / CLI

- Approval dialog (agent, capability, exact path, one read/10 min, implications, deny/approve, loading/error).
- Agent Hub broker panel + Stop button; Settings retention preview; Neural Search live progress.
- `argus permissions list|request|approve|deny|read`.
- Version 0.2.0.

### Tests

95 Rust tests (was 67) + 7 frontend tests. New suites: approvals/lifecycle, TOCTOU proposals, cancellation,
retention, v1→v2 migration, provider HTTP fixture, index progress.

### Known limitations (unchanged or narrowed)

macOS userspace enforcement only; no kernel sandbox; TOCTOU narrowed not eliminated; no egress firewall; Linux
secret file store weaker than Keychain; cloud routing is policy not packet filtering; no signed builds.

---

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
