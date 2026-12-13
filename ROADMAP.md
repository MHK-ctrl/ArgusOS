# Roadmap

Phase numbering follows the original project brief. Status is deliberately conservative: **done** means implemented
and tested, **partial** means shipped with a documented gap, **planned** means not present.

## Final distribution completion — npm, Docker Hub and registry signing — **done**

Published `@hamzakhan2006/argusos@0.2.0` to npm with the exact verified tarball checksum and 11/11 installation
checks. Published `hamza27khan/argusos:0.2.0` to Docker Hub with native AMD64/ARM64 architecture tags and a
verified multi-arch manifest; native pull/runtime checks passed. Both registry images and the manifest have
verified keyless Cosign signatures. The `0.2.1` npm packaging patch added repository metadata, was published
through GitHub Actions OIDC with SLSA provenance, and validated the trusted publisher. See
`docs/reports/ARGUSOS_FINAL_HARDENING_AND_DISTRIBUTION_CLOSURE_REPORT.md`.

## v0.9 — Final release execution — **done (conditional public release)**

Published GitHub tag/release `v0.2.0` with verified Docker archives, npm tarball, SBOMs, scan evidence, build
provenance and independently verified keyless archive signatures. Reviewed the remaining Debian 13 findings
against the current base digest and Debian tracker; no fixed trixie package exists, and the images remain at
0 critical/high. npm registry and Docker Hub publication are blocked by missing account authentication and are
explicitly not claimed. See `docs/reports/ARGUSOS_V09_FINAL_RELEASE_EXECUTION_REPORT.md`.

## v0.8 — Supply-chain assurance & distribution readiness — **done (release package prepared)**

Generated and schema-validated CycloneDX SBOMs for the Rust source, desktop dependencies, npm package and both
Docker images. Scanned the final images independently: Debian 13.8 distroless runtime, **0 critical/high**, 26
medium, 12 low and 3 unknown base-package findings with no fixed Debian package at scan time. Removed two fixed
HIGH CVEs by moving from Debian 12 to Debian 13. Generated and verified SLSA v1 build-provenance attestations for
both archives. Prepared keyless signing and npm trusted-publishing workflows; neither was run. No npm, Docker Hub,
tag or GitHub release publication. See
`docs/reports/ARGUSOS_V08_SUPPLY_CHAIN_AND_DISTRIBUTION_READINESS.md`.

## v0.7 — Public source, patched security & verified Docker RC — **done (release candidate)**

Created the public `MHK-ctrl/ArgusOS` repository, published the coherent source, fixed `RUSTSEC-2026-0459` with
bundled SQLite 3.54.1, and obtained green general CI plus native `linux/amd64`/`linux/arm64` Docker builds with
21/21 runtime checks each. Rebuilt the npm `darwin-arm64` tarball from the patched binary. No npm/Docker Hub
publication, tag or GitHub release. See `docs/reports/ARGUSOS_FINAL_RELEASE_CANDIDATE_REPORT.md`.

## v0.6 — Public GitHub preparation & authorized CI execution — **blocked at repository creation**

Targeted readiness check found no `MHK-ctrl/ArgusOS` repository, no local Git remote and no Docker runtime.
Public-file/secret review and the staging manifest were completed; no commit, push, repository creation or CI run
was authorized/performed in v0.6; v0.7 subsequently created the public repository and started publication.

## v0.5 — Docker runtime verification & release candidate — **blocked before build**

Prepared v0.4 Dockerfile, 21-check suite and pinned CI workflow were not executed: no Docker runtime is installed
locally, the workflow is uncommitted, and this checkout has no Git remote. No ARM64/AMD64 image, digest, SBOM,
scan or publication exists in v0.5; the v0.6/v0.7 history records the subsequent repository and CI work.

## v0.4 — Docker verification preparation & multi-arch CI — **partial**

Implemented locally: deeper Dockerfile/runtime audit, guarded CLI-only workspace preparation, ELF build check,
`/data` mode 0700, 21-check container test contract (WAL/schema, broker denial, exit codes, credential hygiene,
no shell), build metadata, pinned two-architecture GitHub Actions workflow, supply-chain plan and runbook.

Not executed: no Docker image build, no container runtime checks, no CI run. Docker remains unavailable on the
development Mac; ARM64/AMD64 images are not built or verified. Nothing is published. See
`docs/reports/ARGUSOS_V04_*.md` and `docs/deployment/DOCKER_BUILD_AND_PUBLICATION_RUNBOOK.md`.

## v0.3 — npm & Docker distribution packaging — **partial**

Built and tested locally: native `darwin-arm64` npm tarball with launcher tests and an isolated install/run test.
Packaged but **not built or tested**: CLI-only Docker image (`linux/arm64`/`amd64`) because Docker is unavailable on
the development machine. Neither artifact is published to npm or Docker Hub. See `docs/reports/ARGUSOS_V03_*.md`.

## v0.2 — Hardening & interaction completion — **done**

Independent audit; credential handling (stdin, no argv); opened-FD path verification; one-shot persisted
approvals; folder boundary can no longer be widened; broker-driven agent reads; proposal revalidation; agent
cancellation + cleanup; real index progress; explicit retention preview; local provider-streaming fixture.
See `docs/reports/ARGUSOS_V02_*.md`.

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

Gaps: no automatic conversation→memory suggestion flow (by design in v0.2); retention is not run on a timer.

## Phase 5 — Agent hub — **partial**

Done: seven built-in agents with manifests, streaming runs, run history with failures, capability display,
`agent_read_file` through the broker, write proposals with approval, and run cancellation (v0.2).

Planned: user-defined agents, skill packages with schemas/integrity, per-agent model overrides in the UI.

## Phase 6 — Security engine — **partial** (advanced by v0.2)

v0.2 closed the credential/approval/TOCTOU-review gaps and added the approval UI + lifecycle. Still missing:
bubblewrap/seccomp on Linux, `openat`-based TOCTOU hardening, network-capability enforcement, MCP isolation.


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

Planned: signed releases, SBOM artefacts, demo media, public repository publication, v0.2.0 tag.

## Explicit non-goals (v0.2)

- A new kernel or display server.
- Bundling or auto-downloading models.
- Whole-disk or always-on indexing.
- Cloud accounts, sync, telemetry.
- A plugin marketplace.
