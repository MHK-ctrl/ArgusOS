# ArgusOS 0.2.0 supply-chain evidence

This directory contains public, sanitized evidence for the final v0.2.0 distribution. It contains no credentials,
user data, local filesystem paths or private reports.

## SBOMs (`artifacts/sbom/`)

All files are CycloneDX 1.7 JSON, validated against the official schema. Six files cover the immutable 0.2.0 artifacts plus the current npm 0.2.1 packaging patch.

| File | Subject |
|---|---|
| `argusos-0.2.0-rust.cdx.json` | Rust workspace dependencies from `Cargo.lock` |
| `argusos-0.2.0-desktop.cdx.json` | Tauri/React desktop dependencies |
| `argusos-0.2.0-npm-darwin-arm64.cdx.json` | npm 0.2.0 package, native binary and bundled SQLite |
| `argusos-0.2.1-npm-darwin-arm64.cdx.json` | npm 0.2.1 packaging patch, native binary and SQLite |
| `argusos-0.2.0-linux-amd64.cdx.json` | Docker image `sha256:939d6047…` |
| `argusos-0.2.0-linux-arm64.cdx.json` | Docker image `sha256:5f8b13d3…` |

Each image SBOM records the image ID, platform, archive SHA-256, native binary SHA-256, bundled SQLite version,
source commit and scan-report name.

Validate hashes:

```bash
cd artifacts/sbom
shasum -a 256 -c SHA256SUMS
```

## Scans (`artifacts/security/`)

`SCAN_SUMMARY.json` records the scanner, database timestamp, image IDs, archive hashes and per-severity counts.
The raw Trivy JSON reports are included for independent inspection.

Final results for both architectures:

- **0 critical**
- **0 high**
- **26 medium**
- **12 low**
- **3 unknown**

The remaining findings are base-image packages with no fixed Debian 13 package at scan time. The shipped binary
dynamically references glibc and `libgcc_s`; it does not reference `libstdc++`, `libgomp` or OpenSSL. See the final
distribution report for reachability notes and the accepted-risk rationale.

```bash
cd artifacts/security
shasum -a 256 -c SHA256SUMS
jq '{scanner,images:[.images[]|{platform,image_id,counts}]}' SCAN_SUMMARY.json
```

## Signatures (`artifacts/signatures/`)

The Docker archives have keyless Sigstore bundles created by `.github/workflows/sign-release.yml` run
<https://github.com/MHK-ctrl/ArgusOS/actions/runs/49114984532>. The published Docker Hub AMD64 image, ARM64 image
and multi-arch manifest have keyless signatures created by `.github/workflows/docker-publish.yml` run
<https://github.com/MHK-ctrl/ArgusOS/actions/runs/49122472161>. Cosign v3.1.6 independently verified the archives
and all three registry digests. See `artifacts/signatures/README.md`.

```bash
cd artifacts/signatures
shasum -a 256 -c SHA256SUMS
cosign verify-blob \
  --bundle argusos-amd64.tar.sigstore.json \
  --certificate-identity "https://github.com/MHK-ctrl/ArgusOS/.github/workflows/sign-release.yml@refs/heads/main" \
  --certificate-oidc-issuer "https://token.actions.githubusercontent.com" \
  argusos-amd64.tar
cosign verify \
  --certificate-identity "https://github.com/MHK-ctrl/ArgusOS/.github/workflows/docker-publish.yml@refs/heads/main" \
  --certificate-oidc-issuer "https://token.actions.githubusercontent.com" \
  hamza27khan/argusos@sha256:6fd2045bb9282b3bd896b621f017ce7da35f8c060210d345be50f6d9fe666427
```

## Provenance (`artifacts/provenance/`)

The Docker archives have GitHub build-provenance attestations (SLSA v1), bound to:

- source commit `c586a1c16cacea5d0f1bcd6d8751096ab73a482e`;
- workflow `.github/workflows/docker-validation.yml@refs/heads/main`;
- run <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49112142669>;
- OIDC issuer `https://token.actions.githubusercontent.com`.

Verification was performed with `gh` 2.97.0 against both downloaded archives. Re-run it with the archive in hand:

```bash
gh attestation verify argusos-amd64.tar --repo MHK-ctrl/ArgusOS
gh attestation verify argusos-arm64.tar --repo MHK-ctrl/ArgusOS
```

The attestation subject SHA-256 must equal:

- AMD64: `6a5b7da1735bcf78b237fcb9a6d6ef045853ac9811a38cdf21c405571d558790`
- ARM64: `bbe48882491957629c6cd4f852e8d968334bb920582946849156a69befad68db`

The archives, both Docker Hub image digests and the multi-arch manifest are signed with independently verified
keyless bundles.
