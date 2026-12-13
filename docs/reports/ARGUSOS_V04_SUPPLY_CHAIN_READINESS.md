# ArgusOS v0.4 — supply-chain readiness

Date: 2026-12-13. **Planning and static evidence only.** No image, SBOM, vulnerability scan, signature or provenance
attestation exists. No registry login, push or signing operation was performed.

> **Superseded for current status by v0.8.** SBOM generation, image scanning and SLSA v1 provenance are now
> implemented and verified. See
> [`ARGUSOS_V08_SUPPLY_CHAIN_AND_DISTRIBUTION_READINESS.md`](ARGUSOS_V08_SUPPLY_CHAIN_AND_DISTRIBUTION_READINESS.md).
> This v0.4 report remains as historical planning evidence.

## Status matrix

| Capability | Status | Evidence / gap |
|---|---|---|
| Base image pinning | **Implemented** | Both base images pinned by version tag and multi-arch digest in the Dockerfile |
| Base content inspection | **Locally inspected** | arm64 and amd64 Distroless layers downloaded read-only and checked for glibc/libgcc/CA/nonroot/no shell |
| Dependency inventory | **Available as Cargo.lock** | No generated SBOM yet |
| Image SBOM | **Not generated** | Syft/Trivy not installed locally; CI step not enabled |
| Vulnerability scan | **Not run** | Grype/Trivy/cargo-audit unavailable; no result to report |
| Local image digest | **Not available** | No image built; CI will record local image ID/archive SHA-256 |
| Registry digest | **Not available** | No push, no registry repository |
| Image signing | **Not implemented** | Cosign/keyless identity not configured; no signature |
| Provenance attestation | **Not implemented** | Buildx provenance/SLSA not configured; no attestation |
| CI supply-chain gates | **Not configured** | Validation workflow builds/tests only; runbook documents future steps |
| Published artifact | **None** | No Docker Hub or npm publication |

## Base-image provenance

```text
rust:1.100.1-bookworm
  index digest sha256:e8e9a26557403bec5a37ba8b0c3f57ec0992f984ade7dee820071ab418a86b85

gcr.io/distroless/cc-debian12:nonroot
  index digest sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f
  arm64 manifest sha256:9ae6393649d0c55122c66fe6d4803b0d85b2d7b60b2b09b690ce80c086f40a83
  amd64 manifest sha256:777e96cf322c46bc32aca926c263624c4dc8d7cf37e2fa65ba2c7e697318ebbb
```

The digests were resolved from public registry metadata and the Distroless layers were inspected for required
libraries, CA roots, the `nonroot` account and absence of a shell. This is **not** a signature verification; no
`cosign verify` or equivalent was run. Pinning by digest means a tag retarget does not silently change the build
base, but the owner still needs to verify provenance under release policy.

## Dependency inventory

- `Cargo.lock` pins the Rust dependency graph (307 lines in the CLI tree output).
- `cargo tree -p argus-cli --target aarch64-unknown-linux-gnu` confirms:
  - no OpenSSL/native-tls;
  - rustls + ring + webpki-roots;
  - bundled SQLite via `libsqlite3-sys`/`cc`.
- The runtime image contains no package manager or userland application dependencies.
- No generated SPDX/CycloneDX document, license report or CVE inventory exists.

## Planned SBOM and scan commands

These are **not executed**. They require a built image and established tools. Pin tool images/digests before a
production run.

```bash
# SPDX JSON SBOM for the locally built image
syft "$IMAGE" -o spdx-json=argusos.spdx.json

# Vulnerability scan of the SBOM
grype "sbom:argusos.spdx.json" -o json=argusos-vulnerabilities.json

# Optional second scanner / CycloneDX
trivy image --format cyclonedx --output argusos.cyclonedx.json "$IMAGE"
```

A future CI job should fail the release on an agreed severity threshold, attach the SBOM/scan reports, and record
the tool version and database timestamp. No threshold has been agreed, so no scanner result is claimed.

## Planned signature and provenance

Signing requires a registry reference and an approved identity. It must not be added as an unapproved secret.

```bash
# Sign only after an owner-approved push and identity decision.
cosign sign --yes "$REGISTRY_IMAGE@$IMAGE_DIGEST"

# Produce/attach an SBOM attestation.
cosign attest --yes --predicate argusos.spdx.json \
  --type spdxjson "$REGISTRY_IMAGE@$IMAGE_DIGEST"

# Build with BuildKit provenance in the release pipeline.
docker buildx build \
  --platform linux/amd64,linux/arm64 \
  --provenance=mode=max \
  --sbom=generator=builtin \
  --tag "$REGISTRY_IMAGE:0.2.0" \
  --push \
  -f packaging/docker/Dockerfile .
```

`--sbom=generator=builtin` and `--provenance` are BuildKit capabilities; they were not executed here. Keyless
Cosign may require GitHub OIDC (`id-token: write`) and a confirmed identity policy; no signing secret belongs in the
repository.

## Required before a production Docker Hub release

1. Owner-approved Docker-capable environment and native arm64/amd64 builds.
2. Both architecture test suites pass; emulation, if used, is labelled.
3. SBOM generated and attached (SPDX or CycloneDX).
4. Vulnerability scan completed with an agreed severity gate and database timestamp.
5. Image digest recorded and independently verified.
6. SBOM and/or provenance attestations attached.
7. Image signed and signature verified from a clean machine.
8. Confirmed namespace, repository ownership and release tags.
9. Immutable `0.2.0` tag, moving `0.2` alias, `latest` only while newest.
10. Clean-machine pull, run and data-volume check.

## Current answer

**No supply-chain artifact exists.** The only completed supply-chain work is digest pinning, read-only base-content
inspection and dependency-graph review. SBOM, scanning, signing and provenance are **planned, not executed**. Do not
describe the image as scanned, signed or attested.
