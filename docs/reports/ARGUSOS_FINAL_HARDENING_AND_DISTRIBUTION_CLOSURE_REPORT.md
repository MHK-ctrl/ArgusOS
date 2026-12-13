# ArgusOS — Final hardening and distribution closure report

**Date:** 2026-12-13
**Application version:** `0.2.0`
**Current npm package:** `@hamzakhan2006/argusos@0.2.1` (packaging patch containing the `0.2.0` CLI)
**GitHub release:** <https://github.com/MHK-ctrl/ArgusOS/releases/tag/v0.2.0>
**npm:** <https://www.npmjs.com/package/@hamzakhan2006/argusos>
**Docker Hub:** <https://hub.docker.com/r/hamza27khan/argusos>

## A. Final verdict

**COMPLETE WITH ACCEPTED LIMITATIONS** — all actionable engineering, trusted-publishing, distribution and
verification work is complete. The trusted publisher is Valid, `0.2.1` has verified SLSA provenance, and every
applicable CI, package, Docker, signature and checksum check is green.

Accepted limitations are documented in section I: one informational unmaintained transitive lockfile entry
(`chrono`), the unsigned/unnotarised desktop preview, and Docker credential rotation policy.

## B. Changes made

| Change | Files |
|---|---|
| Added exact `repository`, `homepage` and `bugs` metadata required for npm trusted publishing | `packages/npm/argusos/package.json` |
| Bumped the npm package to the packaging-only `0.2.1` patch; native CLI remains `0.2.0` | `packages/npm/argusos/package.json` |
| Installed npm 11.12.1 in the publish job (trusted publishing requires ≥11.5.1) | `.github/workflows/npm-publish.yml` |
| Added repository/version preflight and exact-tarball upload | `.github/workflows/npm-publish.yml` |
| Published the exact workflow tarball directly, avoiding a repack checksum drift | `.github/workflows/npm-publish.yml` |
| Pinned remaining CI actions to immutable commits | `.github/workflows/ci.yml`, `.github/workflows/npm-publish.yml` |
| Generated the npm `0.2.1` CycloneDX SBOM and refreshed checksums | `artifacts/sbom/argusos-0.2.1-npm-darwin-arm64.cdx.json`, `artifacts/sbom/SHA256SUMS` |
| Updated npm/distribution documentation and release verification | `README.md`, `CHANGELOG.md`, `ROADMAP.md`, `SECURITY.md`, `packages/npm/argusos/README.md`, `docs/README.md`, `docs/releases/*`, `artifacts/README.md` |

No Rust source, Dockerfile, Docker image, release tag, or existing published artifact was changed.

## C. Build and test results

| Check | Result |
|---|---|
| CI on pinned-actions commit `901c376` | **success** — [49129404659](https://github.com/MHK-ctrl/ArgusOS/actions/runs/49129404659) |
| Rust format/clippy/tests | **success** in CI |
| Frontend typecheck/test/build | **success** in CI |
| Desktop Vite production build | **success** locally — 2,249 modules |
| Desktop Rust compilation (`cargo check -p argus-desktop`) | **success** locally |
| npm `0.2.1` build and launcher tests | **9/9 passed** |
| npm `0.2.1` installation checks | **11/11 passed** from the registry tarball |
| npm OIDC dry run | **success** — [49127037103](https://github.com/MHK-ctrl/ArgusOS/actions/runs/49127037103) |
| npm OIDC publish | **success** — [49129236998](https://github.com/MHK-ctrl/ArgusOS/actions/runs/49129236998) |
| npm `audit signatures` | **1 verified registry signature, 1 verified attestation** |
| Docker publication | **success** — [49122472161](https://github.com/MHK-ctrl/ArgusOS/actions/runs/49122472161) |
| Docker native pull/runtime verification | **success** — [49122825213](https://github.com/MHK-ctrl/ArgusOS/actions/runs/49122825213) |

The npm package is a packaging patch: `argus version` intentionally remains `argus 0.2.0`.

## D. Security results

| Area | Result |
|---|---|
| `cargo audit` | **0 vulnerabilities**; one informational unmaintained `chrono 0.4.46` warning |
| `npm audit` (desktop) | **0 vulnerabilities** |
| Docker AMD64 scan | **0 critical, 0 high**, 26 medium, 12 low, 3 unknown |
| Docker ARM64 scan | **0 critical, 0 high**, 26 medium, 12 low, 3 unknown |
| Base image | pinned `cc-debian13:nonroot`, digest unchanged |
| Secrets / credentials in repository | none found |
| Third-party CI actions | pinned to immutable commits where applicable |

The `chrono` advisory (`RUSTSEC-2026-0543`) is an optional transitive lockfile entry from Tauri’s `serde_with`
dependency. `cargo tree -i chrono` produces no dependency path in the active graph, so it is not compiled into the
CLI. There is no patched `chrono` release and no safe local removal without changing the Tauri dependency stack.
It is recorded as an accepted informational risk, not suppressed.

Remaining Debian 13 findings are base packages with no fixed trixie package at scan time. The shipped CLI binary
does not reference `libstdc++`, `libgomp` or OpenSSL; no critical/high finding is knowingly shipped.

## E. npm publication

| Item | Value |
|---|---|
| Published version | `@hamzakhan2006/argusos@0.2.1` |
| Registry URL | <https://www.npmjs.com/package/@hamzakhan2006/argusos> |
| Dist-tag | `latest = 0.2.1` |
| Publishing workflow | `.github/workflows/npm-publish.yml`, run [49129236998](https://github.com/MHK-ctrl/ArgusOS/actions/runs/49129236998) |
| OIDC result | **Trusted publisher Valid** |
| Provenance | **SLSA v1 verified**; repository `MHK-ctrl/ArgusOS`, workflow `npm-publish.yml`, source `c74b3ae370d8ff1655ece0ee1b22150f5424afb2` |
| Tarball | 2,069,196 bytes |
| Tarball SHA-256 | `0282f46b6b74672960f03e85910d0c99176f45be52125f3d689eaa6bcdf8094f` |
| Workflow artifact vs registry | **byte-identical** |
| Clean installation | **passed** |
| Installation checks | **11/11 passed** |
| Platform | `darwin-arm64` only |

The immutable `0.2.0` npm tarball remains available with its original SHA-256
`6e754c95b80bbc221235e43885f83c3e20d349cba429110e21b394a0754580a2`. It has no npm provenance because it was
published before trusted publishing was configured. The current `0.2.1` package has verified provenance.

## F. Docker publication

Docker artifacts are unchanged and remain immutable.

| Reference | Digest |
|---|---|
| `hamza27khan/argusos:0.2.0-amd64` | `sha256:91cffa63b413f7b1826afb2d141db99d83e515756cf282a6c822d07fb6b2728c` |
| `hamza27khan/argusos:0.2.0-arm64` | `sha256:2030d42f8f88a46133c2e1eb1af8fda07a8f1ee77c4a7cc46f582e8134ba6091` |
| `hamza27khan/argusos:0.2.0` | `sha256:6fd2045bb9282b3bd896b621f017ce7da35f8c060210d345be50f6d9fe666427` |

The manifest contains exactly `linux/amd64` and `linux/arm64`. Native pull tests on both architectures verified
CLI execution, schema v2 status, non-root identity and absence of a shell. The registry image and manifest
signatures verify against `docker-publish.yml@refs/heads/main`.

## G. Supply-chain evidence

- Six CycloneDX 1.7 SBOMs: Rust, desktop, npm 0.2.0, npm 0.2.1, Docker AMD64 and Docker ARM64; schema-validated.
- SLSA v1 provenance for both Docker archives and for npm `0.2.1`.
- Keyless archive signatures: both archives `Verified OK`.
- Keyless registry signatures: AMD64, ARM64 and multi-arch manifest verified.
- Archive checksums, Docker digests, npm tarball checksum and release asset checksums verified.
- No signature or provenance record is reused for a different artifact.

## H. CI results

| Workflow | Run | Result |
|---|---|---|
| CI on pinned-actions commit | [49129404659](https://github.com/MHK-ctrl/ArgusOS/actions/runs/49129404659) | **success** |
| npm OIDC dry run | [49127037103](https://github.com/MHK-ctrl/ArgusOS/actions/runs/49127037103) | **success** |
| npm OIDC publish | [49129236998](https://github.com/MHK-ctrl/ArgusOS/actions/runs/49129236998) | **success** |
| Docker publish/sign | [49122472161](https://github.com/MHK-ctrl/ArgusOS/actions/runs/49122472161) | **success** |
| Docker native pull verification | [49122825213](https://github.com/MHK-ctrl/ArgusOS/actions/runs/49122825213) | **success** |
| Tag-commit CI | [49116771067](https://github.com/MHK-ctrl/ArgusOS/actions/runs/49116771067) | **success** |
| Tag-commit Docker validation | [49116771070](https://github.com/MHK-ctrl/ArgusOS/actions/runs/49116771070) | **success** |

## I. Remaining limitations

1. **`chrono 0.4.46` unmaintained advisory**
   - Informational; optional transitive lockfile entry from Tauri/serde_with, not in the active compile graph.
   - No patched release exists.
   - Not security-exploitable in the shipped CLI based on current graph evidence; accepted and tracked upstream.
   - Resolution would require a Tauri/serde_with dependency change.

2. **Unsigned desktop preview**
   - The macOS desktop application is not code-signed or notarised in this release.
   - The npm and Docker CLI distributions are separate and are signed/verified.
   - Resolution requires owner Apple Developer signing credentials.

3. **Docker Hub token hygiene**
   - Publication uses a scoped repository token stored only as the `DOCKERHUB_TOKEN` Actions secret.
   - Rotate or revoke it when no further Docker publication is needed.
   - No token is committed, printed or included in evidence.

## J. Final repository state

- Final report commit: the commit containing this report on `main`.
- Branch: `main`.
- Working tree: only the seven intentionally excluded local operational reports remain untracked.
- Release tag: `v0.2.0` at `ab36c351d1a77f5d3020a21004449fc051330fcf` (unchanged).
- GitHub release: public with 18 assets.
- npm: `@hamzakhan2006/argusos@0.2.1`, trusted publisher Valid, provenance verified.
- Docker Hub: `hamza27khan/argusos:0.2.0` with verified AMD64/ARM64 images, manifest and signatures.
