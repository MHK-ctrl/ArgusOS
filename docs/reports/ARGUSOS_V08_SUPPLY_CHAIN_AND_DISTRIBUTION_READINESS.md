# ArgusOS v0.8 — Supply-chain assurance and distribution readiness

**Date:** 2026-12-13
**Application version:** `0.2.0`
**Repository:** <https://github.com/MHK-ctrl/ArgusOS> (public)
**Docker/source evidence commit:** `c586a1c16cacea5d0f1bcd6d8751096ab73a482e`
**Final documentation HEAD:** the commit containing this report (docs-only follow-up)

## A. Overall verdict

**CONDITIONAL PASS — supply-chain and distribution preparation is complete; publication and keyless signing
remain owner decisions.**

Verified in this milestone:

- public source and green CI on the evidence commit;
- native AMD64/ARM64 Docker builds with **21/21** runtime checks each;
- **0 critical/high** image findings on both architectures after remediating two fixed HIGH CVEs;
- five schema-validated CycloneDX 1.7 SBOMs;
- independently verified SLSA v1 build-provenance attestations for both image archives;
- npm package integrity and 9/9 launcher + 11/11 installation checks;
- prepared, but unrun, keyless signing and npm trusted-publishing workflows.

Not performed, by authorization boundary: npm publication, Docker Hub login/push/repository, GitHub tag/release,
keyless signing, image signing, and registry attestations.

## B. Source identity

| Item | Value |
|---|---|
| Public repository | <https://github.com/MHK-ctrl/ArgusOS> |
| Visibility | **PUBLIC** |
| Branch | `main` |
| Evidence commit | `c586a1c16cacea5d0f1bcd6d8751096ab73a482e` |
| Commit subject | `Add supply-chain evidence and harden Docker runtime base` |
| Remote | `https://github.com/MHK-ctrl/ArgusOS.git` |
| Working tree at evidence capture | Only seven intentionally excluded local operational reports untracked |
| Final documentation state | This report and v0.8 public docs are a docs-only follow-up commit |

The Docker images and SBOM/scan evidence were built from `c586a1c`. The report itself is committed after that
commit, so the final repository HEAD is one docs-only commit later. No source, lockfile or Dockerfile change was
made after the image build.

## C. SBOMs

All SBOMs are CycloneDX JSON 1.7 and validated against the official CycloneDX 1.7 schema. Public copies are in
`artifacts/sbom/` with `SHA256SUMS`.

| Subject | Format | File | Identity / association | Validation |
|---|---|---|---|---|
| Rust workspace | CycloneDX 1.7 | `artifacts/sbom/argusos-0.2.0-rust.cdx.json` | 478 Rust components from `Cargo.lock`; `rusqlite 0.41.1`, `libsqlite3-sys 0.39.1`, bundled SQLite 3.54.1 | **Valid** |
| Desktop | CycloneDX 1.7 | `artifacts/sbom/argusos-0.2.0-desktop.cdx.json` | Tauri/React dependency set from `apps/desktop/package-lock.json` | **Valid** |
| npm package | CycloneDX 1.7 | `artifacts/sbom/argusos-0.2.0-npm-darwin-arm64.cdx.json` | `@hamzakhan2006/argusos@0.2.0`, native `argus` binary, SQLite 3.54.1 | **Valid** |
| Docker AMD64 | CycloneDX 1.7 | `artifacts/sbom/argusos-0.2.0-linux-amd64.cdx.json` | Image `sha256:939d6047…`; archive `6a5b7da1…`; binary `4c7ebd56…` | **Valid** |
| Docker ARM64 | CycloneDX 1.7 | `artifacts/sbom/argusos-0.2.0-linux-arm64.cdx.json` | Image `sha256:5f8b13d3…`; archive `bbe48882…` | **Valid** |

Image SBOMs record the image ID, platform, archive SHA-256, native binary SHA-256, SQLite version, source commit
and scan-report name. They were generated from the actual downloaded image archives, not from the Dockerfile.

The CI Docker jobs also generate and upload `argusos-<arch>.cdx.json` with each archive. The committed public
copies are enriched with the application/binary/SQLite identities and sanitized of local paths.

SBOM integrity:

```bash
cd artifacts/sbom
shasum -a 256 -c SHA256SUMS
```

## D. Vulnerability scans

### Scanner and database

| Item | Value |
|---|---|
| Scanner | Trivy **0.77.0** |
| Database updated | **2026-12-13 07:11:10 UTC** |
| Next database update | 2026-12-14 07:11:10 UTC |
| Scan mode | `trivy image --input <archive> --scanners vuln` |
| Independent re-scan | Performed locally on both downloaded archives; counts matched CI |

### Results by architecture

| Severity | AMD64 | ARM64 |
|---|---:|---:|
| Critical | **0** | **0** |
| High | **0** | **0** |
| Medium | 26 | 26 |
| Low | 12 | 12 |
| Unknown | 3 | 3 |

Image identities:

- AMD64: `sha256:939d6047bcee48d324e518f0f5d52bc8c4ed09bf0d0e2616775c35c0b2bd6370`, Debian 13.8.
- ARM64: `sha256:5f8b13d35d1a428000191b5ef2e06a0be9f1070c62b1ae93e946179cfddc8245`, Debian 13.8.

### Remediation performed

The previous verified images used `cc-debian12:nonroot` and contained two HIGH findings:

| Advisory | Package | Installed | Fixed |
|---|---|---|---|
| `CVE-2026-136270` | `libc6` | `2.36-9+deb12u14` | `2.36-9+deb12u15` |
| `CVE-2026-84782` | `libssl3` | `3.0.20-1~deb12u2` | `3.0.22-1~deb12u2` |

The pinned runtime moved to `gcr.io/distroless/cc-debian13:nonroot` at index digest
`sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd`. The final images have no
critical/high findings. The builder remains `rust:1.100.1-bookworm`.

### Medium findings

There are 26 medium rows, representing eight unique advisories, all with **no fixed Debian 13 package at scan
time**:

| Advisory | Packages | Assessment |
|---|---|---|
| `CVE-2026-102010` | `gcc-14-base`, `libgcc-s1`, `libgomp1`, `libstdc++6` | libstdc++ heap `erase_if` DoS; `libstdc++`/`libgomp` are not referenced by the shipped binary |
| `CVE-2026-114690` | same four | libstdc++ parallel algorithm OOB; not referenced by the binary |
| `CVE-2026-114691` | same four | libstdc++ integer wrap; not referenced by the binary |
| `CVE-2026-115455` | same four | libstdc++ `std::bitset` stack overflow; not referenced by the binary |
| `CVE-2026-125709` | same four | libstdc++ streambuf state on I/O error; not referenced by the binary |
| `CVE-2026-95619` | same four | libstdc++ `new` integer overflow; not referenced by the binary |
| `CVE-2026-145112` | `libc6` | glibc `regcomp`/`regexec`; the CLI uses the Rust `regex` crate, not glibc regex |
| `CVE-2026-95690` | `libssl3t64` | OpenSSL DTLS DoS; OpenSSL is not referenced by the binary |

The shipped ELF binary dynamically references glibc and `libgcc_s.so.1` only. It does **not** reference
`libstdc++.so.6`, `libgomp.so.1` or `libssl.so.3`, so those package paths are present in the base but are not
reachable through the ArgusOS CLI. `libc6` itself is required; the remaining regex/glob medium/low findings are
not exercised by the Rust application path. No finding is suppressed.

### Low and unknown

- 12 low rows (nine unique advisories): glibc glob/regex/ASLR issues, libstdc++ `from_chars`, and an OpenSSL
  `EVP_EncodeBlock` overflow. All have no fixed Debian 13 package at scan time.
- 3 unknown rows: glibc `catopen`, `MB_CUR_MAX` CP1255, and crafted DNS response handling. All have no fixed
  Debian 13 package at scan time.

Raw sanitized reports are in `artifacts/security/`; `SCAN_SUMMARY.json` contains the machine-readable counts and
finding list.

### Dependency scans

| SBOM | Trivy result |
|---|---|
| Rust | **0 vulnerabilities** |
| npm `darwin-arm64` | **0 vulnerabilities** |
| Desktop | **0 vulnerabilities** |

`cargo audit` (CI run, advisory database 1,641 advisories, last updated 2026-12-11) reports **0 vulnerabilities**
and one informational unmaintained warning:

- `RUSTSEC-2026-0543` — `chrono 0.4.46`, unmaintained, no patched versions, no known vulnerability.
- Decision: accepted for this release candidate; revisit when the dependent stack replaces `chrono`.

## E. Provenance

Both Docker archives have GitHub build-provenance attestations with predicate type **SLSA v1**
(`https://slsa.dev/provenance/v1`).

| Item | Value |
|---|---|
| Workflow | `.github/workflows/docker-validation.yml` |
| Run | <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49112142669> |
| Signer identity | `https://github.com/MHK-ctrl/ArgusOS/.github/workflows/docker-validation.yml@refs/heads/main` |
| OIDC issuer | `https://token.actions.githubusercontent.com` |
| Source commit in statement | `c586a1c16cacea5d0f1bcd6d8751096ab73a482e` |
| Source visibility at signing | `public` |
| Transparency log | `https://rekor.sigstore.dev` |
| Verification tool | `gh` 2.97.0 |

| Archive | Attestation subject SHA-256 | Verification |
|---|---|---|
| `argusos-amd64.tar` | `6a5b7da1735bcf78b237fcb9a6d6ef045853ac9811a38cdf21c405571d558790` | **Valid** |
| `argusos-arm64.tar` | `bbe48882491957629c6cd4f852e8d968334bb920582946849156a69befad68db` | **Valid** |

The subject digests equal the actual archive SHA-256 values. Verification command:

```bash
gh attestation verify argusos-amd64.tar --repo MHK-ctrl/ArgusOS
gh attestation verify argusos-arm64.tar --repo MHK-ctrl/ArgusOS
```

The source-to-artifact mapping is:

`commit c586a1c → docker-validation.yml run 49112142669 → argusos-<arch>.tar → archive SHA-256 → SBOM → scan → SLSA v1 attestation`.

No registry digest exists because no image was pushed.

## F. Signing

| Item | State |
|---|---|
| Strategy | Keyless Sigstore blob signing with GitHub Actions OIDC; no stored private key |
| Workflow | `.github/workflows/sign-release.yml` (manual only, confirmation input `sign`) |
| Scope | Signs the two verified archives, not registry images |
| Trust policy | Identity `https://github.com/MHK-ctrl/ArgusOS/.github/workflows/sign-release.yml@refs/heads/main`; issuer `https://token.actions.githubusercontent.com` |
| Storage | Signature bundles uploaded as the `argusos-signatures` workflow artifact |
| Verification | `cosign verify-blob --bundle … --certificate-identity … --certificate-oidc-issuer …` |
| Actual signing | **Not run**; no signature claimed |
| Image signing | Not possible until an image is pushed and has a registry digest |

Why not run: keyless signing writes a permanent entry to the public Sigstore transparency log and is an external
publication action. The workflow is prepared and pinned, but v0.8 preserves the owner-approval boundary.

## G. npm

| Item | Value |
|---|---|
| Package | `@hamzakhan2006/argusos` |
| Version | `0.2.0` |
| Supported platform | `darwin-arm64` only (`os: darwin`, `cpu: arm64`) |
| Tarball | 2,019,134 bytes, 6 files |
| SHA-256 | `6e754c95b80bbc221235e43885f83c3e20d349cba429110e21b394a0754580a2` |
| Native binary | SQLite **3.54.1** |
| Launcher tests | **9 / 9** |
| Installation checks | **11 / 11** |
| Publication | **Not published** |

The tarball was unchanged from v0.7 because no Rust source or lockfile changed after the patched binary was built;
`git diff 060099b..c586a1c -- crates Cargo.toml Cargo.lock apps/desktop/src-tauri` is empty. The tarball was
re-verified in this milestone.

### Scope ownership

`@hamzakhan2006` **cannot be confirmed** without authentication:

- `npm view @hamzakhan2006/argusos` returns `E404` (no public package document);
- `npm whoami` returns `E401` (no authenticated session).

The owner must confirm scope ownership and configure a trusted publisher on npmjs.com before any publish.

### Trusted publishing

`.github/workflows/npm-publish.yml` is prepared, manual-only and dry-run by default. It:

- builds and tests on `macos-latest` (asserting arm64);
- refuses to overwrite an existing `0.2.0`;
- publishes only with `dry_run=false` and `confirmation=publish`;
- uses `id-token: write` and `npm publish --provenance` with no long-lived npm token.

No publish was attempted. npm provenance is not claimed until a real publish succeeds.

## H. Docker Hub

| Item | State |
|---|---|
| Expected namespace | `hamzakhan2006` |
| Namespace/public record | **Not confirmed**; Docker Hub API returned 404 for the user and repository |
| Login / repository creation | **Not performed** |
| Images pushed | **None** |
| Registry digest | **None** |
| Architecture coverage prepared | `linux/amd64` and `linux/arm64` from distinct verified image IDs |
| Multi-arch manifest readiness | Procedure prepared in `docs/deployment/DOCKER_BUILD_AND_PUBLICATION_RUNBOOK.md` |
| Publication status | **Not published** |

The runbook now requires loading and pushing the two distinct verified archives, recording each registry digest,
and creating the manifest from both digests. It explicitly forbids using one architecture's image twice. Local
image IDs are configuration digests; registry manifest digests will differ and must be recorded after push.

## I. GitHub release

| Item | State |
|---|---|
| Proposed version/tag | `v0.2.0` (application is already `0.2.0`; no bump) |
| Release notes | `docs/releases/v0.2.0.md` |
| Asset manifest | `docs/releases/v0.2.0-assets.md` |
| Target source commit | `c586a1c16cacea5d0f1bcd6d8751096ab73a482e` |
| Tag created | **No** |
| GitHub release created | **No** |
| Assets uploaded | **No** |

Prepared assets: both Docker archives, the npm tarball, five SBOMs, scan reports, checksums and provenance
instructions. Draft notes state that npm, Docker Hub and signing are not published. The release must not be
described as available until the owner creates and verifies it.

## J. Remaining owner decisions

1. **npm ownership and publication:** confirm `@hamzakhan2006` scope ownership, configure the trusted publisher,
   then authorize a real `npm publish --provenance`. No token is stored in the repository.
2. **Docker Hub namespace and publication:** confirm `hamzakhan2006` namespace ownership, authorize login,
   repository creation, two architecture pushes, manifest creation and post-push digest verification.
3. **Keyless signing:** authorize the public Sigstore/Rekor signing run for the archives, or provide an alternative
   signing policy. No signature is claimed until generated and verified.
4. **Image signing:** after an approved registry push, authorize `cosign sign`/`cosign attest` against the pushed
   image digest.
5. **GitHub release:** authorize creation of tag `v0.2.0` and the release with the prepared notes/assets.
6. **Residual-risk acceptance:** decide whether the 26 medium / 12 low / 3 unknown base-package findings are
   acceptable for the first public release, or wait for fixed Debian 13 packages. None is critical/high, and the
   unused library paths are documented.

The repository remains public. No npm package, Docker image, tag, GitHub release or signature was published.
