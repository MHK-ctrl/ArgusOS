# ArgusOS final release-candidate report

Date: 2026-12-13. Repository: <https://github.com/MHK-ctrl/ArgusOS> (public). Application version: **0.2.0**.

## A. Overall verdict

**CONDITIONAL PASS.**

The public source is published, the SQLite security advisory is fixed, all three general CI jobs pass, and both
native Docker architectures build and pass the full 21-check runtime contract. The remaining gaps are
release-distribution work, not code or runtime failures: no SBOM, no image-level vulnerability scan, no signature
or provenance attestation, and no npm/Docker Hub/GitHub release publication. These require separate owner
authorization or additional tooling.

## B. Repository

| Item | Value |
|---|---|
| URL | <https://github.com/MHK-ctrl/ArgusOS> |
| Visibility | **PUBLIC** |
| Owner/name | `MHK-ctrl/ArgusOS` |
| Default branch | `main` |
| Source commit | `681d04d35312bde9540ba05399d5c337620c9e4c` |
| SQLite/security code commit | `060099b05b5c5a349128ae6fdb4771b80d6dbf52` |
| Remote | `https://github.com/MHK-ctrl/ArgusOS.git` |
| Published source | Yes |
| Tags/releases | None |

The initial public publication was commit `8e825cc`; CI portability fixes followed in `db845cc` and `a5f5865`;
the release-critical SQLite update is `060099b`.

## C. Security

### SQLite advisory

`RUSTSEC-2026-0459` affected the previous bundled SQLite 3.53.2 (`libsqlite3-sys 0.30.1` / `rusqlite 0.32.1`).
The release candidate uses:

```text
rusqlite 0.41.1
libsqlite3-sys 0.39.1
bundled SQLite 3.54.1
```

The bundled version is confirmed in the local crate source and in both Docker image binaries. `cargo audit` in
GitHub Actions reports **0 vulnerabilities**. One informational unmaintained-crate warning remains:

- `RUSTSEC-2026-0543` — `chrono 0.4.46` is unmaintained. It is a dependency-graph warning, not a known
  vulnerability; no patched release exists. Revisit when the dependent stack replaces it.

### Secrets and public safety

- Targeted secret scan: no real API keys, tokens, passwords, private keys, certificates, `.env` files, local
  databases or generated binaries in the public manifest.
- The only credential-pattern matches are deliberate fake samples in `crates/argus-security/src/redact.rs` tests.
- Machine-local `/Users/...` paths were replaced with `~/...`.
- Seven internal operational reports are retained locally but excluded from Git; public documentation links were
  corrected.
- Permissions: `ci.yml` keeps `contents: read` at workflow level and adds `checks: write` only to the macOS audit
  job, required for its check run. No repository write, registry or secret permissions were added.

### Known security limitations

Userspace rather than kernel-level enforcement on macOS; residual same-user TOCTOU risk; no egress firewall;
Linux 0600 secret-file fallback; no encrypted database; no comprehensive desktop UI end-to-end suite, no fuzzing;
Docker shares the host kernel and is not a security sandbox. See `SECURITY.md` and
`docs/security/THREAT_MODEL.md`.

## D. CI

| Workflow | Run | Commit | Result |
|---|---|---|---|
| General CI | <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49109536782> | `681d04d…` | **success** |
| Docker validation | <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49109536766> | `681d04d…` | **success** |

General CI jobs:

- Rust engine (Linux): **success**
- Rust engine (macOS, `macos-latest`): **success**
- Frontend (typecheck, test, build): **success**
- Security audit check run: **success**, 0 vulnerabilities

The `macos-14` label was initially rejected by GitHub with “configuration … is not supported”; switching to
`macos-latest` resolved the infrastructure failure. Frontend initially failed because macOS-only npm launcher
integration tests ran on Linux; those tests now skip on unsupported platforms instead of failing.

## E. Docker evidence

Both images are native builds from commit `681d04d…`, with `verification=native` and no registry publication.

### Linux AMD64

| Item | Value |
|---|---|
| Image ID | `sha256:d02a98824dd809655e3796135cdeeba2d254ef30a3bbe7e221ecf2dfed5276c6` |
| Size | **28,011,375 bytes (26.7 MiB)** |
| Platform | `linux/amd64` |
| Build job | <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49109536766/job/151065883078> |
| Build time | 80 s |
| Runtime contract | **21 / 21 pass** |
| Artifact | `argusos-amd64` (11,582,988 bytes) |
| Archive SHA-256 | `c99e927f0b005b90d72d970f82a398f869f23d0e3a65d02f56e5e3af0c114d3a` |
| SQLite in image | **3.54.1** |

### Linux ARM64

| Item | Value |
|---|---|
| Image ID | `sha256:923c85e52d8a085e822fb50c23dccdcf7f0102a71e8d1165a3ec68b73924e3f9` |
| Size | **38,209,790 bytes (36.4 MiB)** |
| Platform | `linux/arm64` |
| Build job | <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49109536766/job/151065882697> |
| Build time | 74 s (75 s wall) |
| Runtime contract | **21 / 21 pass** |
| Artifact | `argusos-arm64` (11,406,923 bytes) |
| Archive SHA-256 | `837da40578896216d131fee2b1cac0d57f9879891fe72c1e7ddedc731f732d44` |
| SQLite in image | **3.54.1** |

Verified runtime checks include configured non-root UID/GID 65532, direct entrypoint, OCI labels, architecture,
credential hygiene, hardened run profile, help/version/status/doctor, read-only `/workspace` approval, indexing,
search, broker denial for an unapproved mount, SQLite persistence, WAL mode, schema v2, exit-code propagation,
no credential output, no `/bin/sh`, and clean one-shot exit. No runtime checks were skipped.

No registry digest exists because no registry push occurred. The image IDs and archive SHA-256 values above are the
available local evidence.

## F. npm evidence

| Item | Value |
|---|---|
| Package | `@hamzakhan2006/argusos` |
| Version | `0.2.0` |
| Supported platform | `darwin-arm64` only |
| Tarball | 2,019,134 bytes, 6 files, 3.9 MB unpacked |
| SHA-256 | `6e754c95b80bbc221235e43885f83c3e20d349cba429110e21b394a0754580a2` |
| Native binary | 3.7 MiB, SQLite **3.54.1** |
| Launcher tests | **9 / 9** |
| Install/run checks | **11 / 11** |
| Published | **No** |

The patched native binary was rebuilt from the patched source (code commit `060099b`; the later `681d04d` commit adds documentation/CI only) and re-staged into the npm tarball. Linux and Windows
npm packages remain unbuilt/unsupported. No npm authentication or publication occurred.

## G. Desktop and CLI

- `./scripts/check.sh`: **exit 0**
- Rust: **95 tests pass** (indexer 18, providers 12 + 7 integration, runtime 25, security 21, storage 12)
- Frontend: **7 / 7 Vitest**, typecheck and Vite production build pass
- npm launcher: **9 / 9** on macOS; unsupported-platform integration tests skip on other platforms
- Database migration, FTS5, indexing, memory, approvals and persistence are covered by the Rust suite and the
  container runtime contract
- macOS desktop CI job passes; the app remains unsigned, without an auto-update feed or automated UI e2e suite

## H. Public documentation

Updated public files include:

- `README.md` — public repository URL, verified Docker status, distribution distinctions and current test evidence
- `packaging/docker/README.md` — CI-verified architecture status, image sizes, runtime results and publication state
- `SECURITY.md` — SQLite advisory status, current verification state and vulnerability-reporting channel
- `ROADMAP.md` — v0.7 verified release-candidate status
- `CHANGELOG.md` — v0.7 changes and security remediation
- `docs/development/ci.md` — macOS runner and audit permissions
- `docs/README.md` — report index
- `docs/reports/ARGUSOS_FINAL_RELEASE_CANDIDATE_REPORT.md` — this report

Public documentation distinguishes desktop, CLI, npm and headless Docker; it does not claim a Docker Hub image,
npm registry package, signature or absolute security guarantee.

## I. Supply-chain security

| Item | Status |
|---|---|
| Rust dependency audit | **Pass**, 0 vulnerabilities; 1 unmaintained warning (`chrono`) |
| SBOM | **Not generated** |
| Image-level vulnerability scan | **Not run** |
| Image signing | **Not performed** |
| Provenance attestation | **Not generated** |
| Artifact-to-commit link | Metadata records commit `681d04d…` and image IDs/archive SHA-256 |
| Registry digest | None (no push) |

The existing credentials are not exposed. Signing/provenance and registry publication require separate explicit
authorization and registry identity decisions. No paid service was introduced.

## J. Distribution readiness

| Distribution | Status |
|---|---|
| Public GitHub source | **Verified** |
| Desktop application | Verified build; unsigned preview |
| CLI | **Verified** locally and in CI |
| npm package | **Prepared locally**, not published; checksum above |
| Docker AMD64 | **Verified**: native build + 21/21 |
| Docker ARM64 | **Verified**: native build + 21/21 |
| Docker Hub | **Not published** |
| GitHub release/tag | **Not created** |

## K. Remaining owner decisions

1. Authorize npm publication after confirming `@hamzakhan2006` scope ownership and signing/notarisation policy.
2. Authorize a Docker Hub namespace/repository and image push; then a multi-arch manifest can be created.
3. Authorize a GitHub tag/release for the verified commit if a public version marker is wanted.
4. Decide whether to add SBOM/image scanning/signing/provenance gates before registry publication.

No npm package, Docker image, tag, GitHub release or registry repository was published. The repository remains
public.
