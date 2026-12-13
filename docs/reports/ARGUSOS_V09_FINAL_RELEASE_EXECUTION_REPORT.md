# ArgusOS v0.9 — Final release execution report

**Date:** 2026-12-13
**Application version:** `0.2.0`
**Repository:** <https://github.com/MHK-ctrl/ArgusOS> (public)
**Release:** <https://github.com/MHK-ctrl/ArgusOS/releases/tag/v0.2.0>
**Tag:** `v0.2.0`
**Tag target:** the commit containing this report
**Docker/source evidence commit:** `c586a1c16cacea5d0f1bcd6d8751096ab73a482e`

> **Distribution status updated after this report.** npm `@hamzakhan2006/argusos@0.2.0` and Docker Hub
> `hamza27khan/argusos:0.2.0` are now published, and registry image/manifest signatures are verified. See
> [`ARGUSOS_FINAL_DISTRIBUTION_COMPLETION_REPORT.md`](ARGUSOS_FINAL_DISTRIBUTION_COMPLETION_REPORT.md). The
> “blocked” statements below describe the historical v0.9 state before publication.

## A. Final verdict

**CONDITIONAL RELEASE** — the GitHub release, keyless archive signing, SBOMs, provenance and verification evidence
are published and verified. npm registry publication and Docker Hub publication are blocked by account-side
authentication/namespace conditions and are **not** claimed.

Completed:

- GitHub tag and release `v0.2.0` published with verified assets;
- keyless Sigstore signatures executed and independently verified for both Docker archives;
- SBOMs, scan evidence and SLSA v1 provenance retained and verified;
- final image findings reviewed against the current base digest and Debian tracker;
- installation, load and verification instructions published.

Blocked:

- npm registry publication: no authenticated npm session, unconfirmed scope ownership, no trusted publisher;
- Docker Hub publication: authenticated account is `hamza27khan`, not the intended `hamzakhan2006` namespace;
- Docker image signatures: impossible without a registry digest.

## B. Repository identity

| Item | Value |
|---|---|
| Repository | <https://github.com/MHK-ctrl/ArgusOS> |
| Visibility | **PUBLIC** |
| Branch | `main` |
| Docker/source evidence commit | `c586a1c16cacea5d0f1bcd6d8751096ab73a482e` |
| Release tag | `v0.2.0` |
| Tag target | commit containing this report |
| General CI | <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49114071523> — success |
| Docker validation | <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49112142669> — success |
| General CI at image commit | <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49112142725> — success |
| Signing workflow | <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49114984532> — success |
| npm dry run | <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49115048091> — success |

The Docker images were built from `c586a1c`, not from the later documentation/release commits. The release tag
contains documentation and evidence changes after that build; it does not change the Docker source identity.

## C. npm publication

| Item | Value |
|---|---|
| Package | `@hamzakhan2006/argusos` |
| Version | `0.2.0` |
| Registry URL | **No package document** — registry returns 404 |
| Authentication | **Blocked** — `npm whoami` returns `E401`; Brave npm.com shows Sign In |
| Scope ownership | **Unconfirmed** |
| Trusted publisher | **Not configured** |
| Published tarball | **Not published to npm** |
| Release asset tarball | 2,019,134 bytes, SHA-256 `6e754c95b80bbc221235e43885f83c3e20d349cba429110e21b394a0754580a2` |
| Platform | `darwin-arm64` only |
| Launcher / install checks | **9/9** and **11/11** |
| npm dry-run workflow | **success** (build/test only, no publish) |

The release asset tarball is installable locally with
`npm install -g ./hamzakhan2006-argusos-0.2.0.tgz`. It contains SQLite **3.54.1** and the patched native binary.
No registry install command is claimed.

## D. Docker publication

| Item | Value |
|---|---|
| Intended Docker Hub namespace | `hamzakhan2006` |
| Authenticated Docker Hub account | `hamza27khan` |
| Intended namespace public record | **Not found** (404) |
| Repository | **Does not exist** |
| Images pushed | **None** |
| Registry digests | **None** |
| Multi-arch manifest | **Not created** |
| Docker Hub URL | **None** |

Pushing to `hamza27khan` would be a different namespace and was not authorized, so no push was made. The verified
archives are public GitHub release assets instead:

| Platform | Image ID | Size | Archive SHA-256 | Runtime |
|---|---|---|---:|---|
| `linux/amd64` | `sha256:939d6047bcee48d324e518f0f5d52bc8c4ed09bf0d0e2616775c35c0b2bd6370` | 32,072,852 bytes | `6a5b7da1735bcf78b237fcb9a6d6ef045853ac9811a38cdf21c405571d558790` | **21/21** |
| `linux/arm64` | `sha256:5f8b13d35d1a428000191b5ef2e06a0be9f1070c62b1ae93e946179cfddc8245` | 42,271,357 bytes | `bbe48882491957629c6cd4f852e8d968334bb920582946849156a69befad68db` | **21/21** |

Users load them with `docker load -i argusos-amd64.tar` or `argusos-arm64.tar`. There is no `docker pull` command.

## E. Vulnerability assessment

| Item | Value |
|---|---|
| Scanner | Trivy **0.77.0** |
| Database updated | **2026-12-13 07:11:10 UTC** |
| AMD64 | **0 critical, 0 high**, 26 medium, 12 low, 3 unknown |
| ARM64 | **0 critical, 0 high**, 26 medium, 12 low, 3 unknown |
| Base | `gcr.io/distroless/cc-debian13:nonroot`, Debian 13.8 |
| Base digest | `sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd` (unchanged) |

Remediated in v0.8:

- `CVE-2026-136270` (`libc6`) and `CVE-2026-84782` (`libssl3`) were removed by moving from Debian 12 to Debian 13.

Remaining medium findings (all open / minor or postponed in Debian’s tracker; no fixed trixie package at scan
time):

| Advisory | Package(s) | Reachability / decision |
|---|---|---|
| `CVE-2026-102010` | gcc/libstdc++/libgomp packages | Unused by the shipped binary; no fixed package |
| `CVE-2026-114690` | gcc/libstdc++/libgomp packages | Unused; no fixed package |
| `CVE-2026-114691` | gcc/libstdc++/libgomp packages | Unused; no fixed package |
| `CVE-2026-115455` | gcc/libstdc++/libgomp packages | Unused; no fixed package |
| `CVE-2026-125709` | gcc/libstdc++/libgomp packages | Unused; no fixed package |
| `CVE-2026-95619` | gcc/libstdc++/libgomp packages | Unused; no fixed package |
| `CVE-2026-145112` | `libc6` | glibc regex path; CLI uses Rust `regex`; no fixed package |
| `CVE-2026-95690` | `libssl3t64` | OpenSSL not referenced by the binary; postponed |

The shipped ELF binary dynamically references glibc and `libgcc_s.so.1` only; it does not reference
`libstdc++.so.6`, `libgomp.so.1` or `libssl.so.3`. Low/unknown findings are base-package issues with no fixed
Debian 13 package. No critical/high finding is knowingly shipped. No finding is suppressed or downgraded.

`cargo audit`: **0 vulnerabilities**; one informational unmaintained `chrono 0.4.46` warning
(`RUSTSEC-2026-0543`) with no patched release. Decision: accepted with documented residual risk.

## F. SBOM and provenance

All five SBOMs are CycloneDX 1.7 JSON, schema-validated and published under `artifacts/sbom/`:

- `argusos-0.2.0-rust.cdx.json`
- `argusos-0.2.0-desktop.cdx.json`
- `argusos-0.2.0-npm-darwin-arm64.cdx.json`
- `argusos-0.2.0-linux-amd64.cdx.json`
- `argusos-0.2.0-linux-arm64.cdx.json`

Image SBOMs record the image ID, platform, archive SHA-256, binary SHA-256, SQLite version and source commit. The
Docker archives have SLSA v1 provenance from `docker-validation.yml@refs/heads/main` run `49112142669`, verified
with `gh attestation verify` against the exact archive digests.

Archive-to-source mapping:

`c586a1c → docker-validation.yml run 49112142669 → argusos-<arch>.tar → SHA-256 → SBOM → scan → provenance → signature`.

## G. Signing

Archive signing was executed through `.github/workflows/sign-release.yml` run `49114984532` using GitHub Actions
OIDC and the public Sigstore transparency log.

| Item | Value |
|---|---|
| Cosign verifier | **v3.1.6** |
| Certificate identity | `https://github.com/MHK-ctrl/ArgusOS/.github/workflows/sign-release.yml@refs/heads/main` |
| OIDC issuer | `https://token.actions.githubusercontent.com` |
| Certificate issuer | `CN=sigstore-intermediate,O=sigstore.dev` |
| AMD64 archive | `6a5b7da1…`, log index 4376477167, `Verified OK` |
| ARM64 archive | `bbe48882…`, log index 4376478064, `Verified OK` |
| Bundles | `artifacts/signatures/` and GitHub release assets |
| Docker image signatures | **Not available** — no registry digest |
| Multi-arch manifest signature | **Not available** — no manifest published |

The signed message digests equal the archive SHA-256 values. No long-lived private key or signing secret exists.

## H. GitHub release

| Item | Value |
|---|---|
| Release URL | <https://github.com/MHK-ctrl/ArgusOS/releases/tag/v0.2.0> |
| Tag | `v0.2.0` |
| Tag target | commit containing this report |
| Release notes | `docs/releases/v0.2.0.md` |
| Verification guide | `docs/releases/v0.2.0-verification.md` |
| Assets | Docker archives, npm tarball, five SBOMs, scan summary, signature bundles, `VERIFY.md`, `SHA256SUMS` |
| Internal reports attached | **No** |
| npm/Docker Hub availability | **Not claimed** |

Primary asset checksums:

| Asset | SHA-256 |
|---|---|
| `argusos-amd64.tar` | `6a5b7da1735bcf78b237fcb9a6d6ef045853ac9811a38cdf21c405571d558790` |
| `argusos-arm64.tar` | `bbe48882491957629c6cd4f852e8d968334bb920582946849156a69befad68db` |
| `hamzakhan2006-argusos-0.2.0.tgz` | `6e754c95b80bbc221235e43885f83c3e20d349cba429110e21b394a0754580a2` |

## I. Remaining blockers

1. **npm publication**
   - Required: sign in to npm as the owner of `@hamzakhan2006`, confirm scope ownership, configure the trusted
     publisher for `MHK-ctrl/ArgusOS` workflow `npm-publish.yml`, then run with `dry_run=false`,
     `confirmation=publish`.
   - Blocked by: no authenticated npm session; registry returns 404 for the package; `npm whoami` returns 401.
   - Completed: tarball built, tested, checksummed, attached to the release, and dry-run workflow validated.

2. **Docker Hub publication**
   - Required: sign in to the `hamzakhan2006` namespace (or explicitly authorize `hamza27khan/argusos`), create the
     project repository, push both verified archives, record registry digests, create the multi-arch manifest.
   - Blocked by: authenticated account is `hamza27khan`; intended `hamzakhan2006` namespace has no public record;
     no repository secret exists.
   - Completed: both images built/tested natively, scanned, SBOMmed, signed as archives and attached to the release.

3. **Docker image signatures**
   - Required: push the images, resolve immutable digests, run `cosign sign`/`cosign attest` against the digests.
   - Blocked by: no registry push followed from blocker 2.
   - Completed: archive signatures and SLSA provenance are verified.

## J. Final status

| Item | Prepared | Executed | Published | Independently verified |
|---|---|---|---|---|
| GitHub release `v0.2.0` | Yes | Yes | **Yes** | Yes (release/tag) |
| Keyless archive signatures | Yes | **Yes** | **Yes** (release assets) | **Yes** (`Verified OK`) |
| SBOMs | Yes | Yes | **Yes** (repository + release) | **Yes** (schema + checksums) |
| Provenance | Yes | Yes | **Yes** (GitHub attestations) | **Yes** (`gh attestation verify`) |
| Docker archives | Yes | Yes | **Yes** (GitHub release) | **Yes** (21/21 + checksums) |
| npm tarball | Yes | Yes | **GitHub release only** | **Yes** (9/9 + 11/11) |
| npm registry package | Yes | No | **No** | No |
| Docker Hub images | Yes | No | **No** | No |
| Docker image signatures | No | No | **No** | No |

The project is publicly released with documented limitations. npm and Docker Hub are not claimed as available.
