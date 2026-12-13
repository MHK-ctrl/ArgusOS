# ArgusOS — Final distribution completion report

**Date:** 2026-12-13
**Application version:** `0.2.0`
**Repository:** <https://github.com/MHK-ctrl/ArgusOS> (public)
**GitHub release:** <https://github.com/MHK-ctrl/ArgusOS/releases/tag/v0.2.0>
**npm:** <https://www.npmjs.com/package/@hamzakhan2006/argusos>
**Docker Hub:** <https://hub.docker.com/r/hamza27khan/argusos>

## A. Overall verdict

**DISTRIBUTION COMPLETE WITH ACCEPTED LIMITATIONS** — npm, Docker Hub, GitHub and keyless signing are publicly
available and independently verified. The trusted publisher is now **Valid** after the OIDC-published `0.2.1`
packaging patch, which also carries verified SLSA provenance. Remaining limitations are the informational
unmaintained `chrono` transitive lockfile entry and the unsigned desktop preview.

## B. npm

| Item | Value |
|---|---|
| Authenticated account | `hamzakhan2006` |
| Scope ownership | **Verified** — the account already owns `@hamzakhan2006/launchproof`; Safari was signed in as `hamzakhan2006` |
| Package | `@hamzakhan2006/argusos` |
| Version / dist-tag | `0.2.1` packaging patch (native CLI `0.2.0`) / `latest` |
| Package URL | <https://www.npmjs.com/package/@hamzakhan2006/argusos> |
| First publication | `0.2.0`: 2026-12-13T14:11:18.265Z; `0.2.1`: OIDC packaging patch |
| Platform | `darwin-arm64` only |
| Published tarball | 2,069,196 bytes (`0.2.1`) |
| Published tarball SHA-256 | `0282f46b6b74672960f03e85910d0c99176f45be52125f3d689eaa6bcdf8094f` (`0.2.1`) |
| Installation test | **11/11 passed** from the registry download |
| Launcher tests | **9/9 passed** |
| Trusted publisher | **Valid** for `MHK-ctrl/ArgusOS` / `npm-publish.yml` |
| npm provenance | **SLSA v1 verified** for `0.2.1` |

The immutable `0.2.0` tarball remains available and matches its original checksum. The `0.2.1` packaging patch
adds exact repository metadata, was published through GitHub Actions OIDC, and is byte-identical between the
workflow artifact and the registry tarball. `npm audit signatures` reports one verified registry signature and one
verified attestation; the SLSA v1 statement names `MHK-ctrl/ArgusOS`, `npm-publish.yml`, and source commit
`c74b3ae370d8ff1655ece0ee1b22150f5424afb2`.

## C. Docker Hub

| Item | Value |
|---|---|
| Authenticated account | `hamza27khan` |
| Namespace approval | **Explicitly approved by owner** as the official distribution identity |
| Repository | <https://hub.docker.com/r/hamza27khan/argusos> |
| Visibility | **Public** |
| Description | `ArgusOS — local-first AI-native desktop workspace and headless CLI runtime.` |
| Publication time | 2026-12-13T14:37Z |

| Reference | Full digest | Size |
|---|---|---:|
| `hamza27khan/argusos:0.2.0-amd64` | `sha256:91cffa63b413f7b1826afb2d141db99d83e515756cf282a6c822d07fb6b2728c` | 13,139,093 bytes |
| `hamza27khan/argusos:0.2.0-arm64` | `sha256:2030d42f8f88a46133c2e1eb1af8fda07a8f1ee77c4a7cc46f582e8134ba6091` | 13,494,488 bytes |
| `hamza27khan/argusos:0.2.0` | `sha256:6fd2045bb9282b3bd896b621f017ce7da35f8c060210d345be50f6d9fe666427` | multi-arch manifest |

The manifest contains exactly `linux/amd64` and `linux/arm64`. No moving `0.2` or `latest` tag was created.

Native pull verification (<https://github.com/MHK-ctrl/ArgusOS/actions/runs/49122825213>) passed on both
architectures:

- automatic platform selection from `hamza27khan/argusos:0.2.0`;
- `argus 0.2.0` and schema v2 `status`;
- non-root `65532:65532`;
- no shell in the distroless image;
- image and manifest signature verification.

## D. Signing

| Subject | Signature / verification |
|---|---|
| `argusos-amd64.tar` | Keyless blob signature, `Verified OK` |
| `argusos-arm64.tar` | Keyless blob signature, `Verified OK` |
| Docker AMD64 image digest | Keyless Cosign, verified |
| Docker ARM64 image digest | Keyless Cosign, verified |
| Multi-arch manifest digest | Keyless Cosign, verified |

Identities:

- Archive signer: `https://github.com/MHK-ctrl/ArgusOS/.github/workflows/sign-release.yml@refs/heads/main`
- Registry signer: `https://github.com/MHK-ctrl/ArgusOS/.github/workflows/docker-publish.yml@refs/heads/main`
- OIDC issuer: `https://token.actions.githubusercontent.com`
- Transparency log: `https://rekor.sigstore.dev`

No long-lived private signing key exists. Independent verification was performed with Cosign v3.1.6 for the
archives and for all three registry digests.

## E. Supply-chain evidence

- Five CycloneDX 1.7 SBOMs: Rust, desktop, npm, Docker AMD64 and Docker ARM64; schema-validated.
- SLSA v1 provenance for both archives, bound to `docker-validation.yml@refs/heads/main` and commit
  `c586a1c16cacea5d0f1bcd6d8751096ab73a482e`; independently verified.
- Final image scan: **0 critical, 0 high**, 26 medium, 12 low, 3 unknown per architecture. The remaining findings
  have no fixed Debian 13 package at scan time; the shipped binary does not reference `libstdc++`, `libgomp` or
  OpenSSL. `cargo audit` reports 0 vulnerabilities and one informational unmaintained `chrono` warning.
- Archive checksums: AMD64 `6a5b7da1…`, ARM64 `bbe48882…`, npm tarball `6e754c95…`.
- Source/artifact mapping: `c586a1c` → Docker validation run `49112142669` → archives → SBOMs/scans/provenance →
  archive signatures → Docker Hub image and manifest digests.

## F. GitHub release

| Item | Value |
|---|---|
| Release URL | <https://github.com/MHK-ctrl/ArgusOS/releases/tag/v0.2.0> |
| Tag | `v0.2.0` |
| Tag commit | `ab36c351d1a77f5d3020a21004449fc051330fcf` |
| Tag-commit CI | <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49116771067> — success |
| Tag-commit Docker validation | <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49116771070> — success |
| Release assets | **18**, all uploaded |
| Checksum status | `SHA256SUMS` verifies; all release assets downloaded and checked |
| Release body | Updated with npm/Docker Hub links and registry digests |

The release tag still points to `ab36c35`. This report and the registry publication documentation are a later
docs-only update on `main`; the release assets and Docker source commit are unchanged.

## G. Remaining blockers and limits

1. **npm trusted-publisher validation — resolved**
   - The `0.2.1` packaging patch was published through `npm-publish.yml` using OIDC.
   - The trusted publisher is now **Valid**.
   - npm provenance is verified as SLSA v1.

2. **npm provenance — resolved for 0.2.1**
   - The immutable `0.2.0` tarball predates trusted publishing and has no npm provenance.
   - The current `0.2.1` package has a verified npm attestation and SLSA v1 provenance.
   - The `0.2.1` tarball is checksum-verified and byte-identical to the workflow artifact.

3. **Docker credential hygiene**
   - Docker Hub publication uses a scoped repository token stored only as the Actions secret
     `DOCKERHUB_TOKEN`.
   - Rotate or revoke the token according to the owner’s credential policy. No token was committed or printed.

No moving `latest` Docker tag was created. No GitHub tag or release was recreated. The repository remains public.
