# ArgusOS Docker build and publication runbook

Status: **CI-verified; local execution unavailable**. The current Mac has no Docker runtime. Native AMD64/ARM64 builds and the 21/21 runtime contract have passed in GitHub Actions. Commands below remain for an owner-approved Docker-capable machine or CI runner. Do not publish anything without explicit approval.

## 1. Prerequisites

- Docker Engine/Desktop with Buildx (not installed on the current machine).
- At least 2 CPU/4 GB free; the build uses two Cargo jobs by default.
- `python3` on the host for `test-image.sh` SQLite inspection.
- The repository at this worktree, with the v0.2/v0.3/v0.4 changes preserved.
- No registry credentials are needed to build or test.

The image is a **headless one-shot CLI**, not the Tauri desktop app. Do not add X11, Wayland, VNC, a browser or a
server mode.

## 2. Local build

```bash
cd ~/Hamza/FREEBUFF_WORKSPACE/ArgusOS

# Native platform on Apple Silicon
./scripts/build-docker-image.sh

# Explicit platform/tag
ARGUS_IMAGE=argusos:0.2.0-arm64 \
ARGUS_DOCKER_PLATFORM=linux/arm64 \
./scripts/build-docker-image.sh
```

The script builds with `--load` only. It prints the local image ID, platform, size and build duration. It does not
log in, push or publish. If Docker is absent it exits 2 with `SKIP`; do not install Docker just to make the script
pass.

## 3. Local test

```bash
ARGUS_IMAGE=argusos:0.2.0-arm64 \
ARGUS_EXPECT_PLATFORM=linux/arm64 \
./packaging/docker/test-image.sh
```

The script runs **21 checks** (20 without `ARGUS_EXPECT_PLATFORM`) and prints them. It creates a unique named volume
and test container, refuses to reuse resources it did not create, and removes only its own resources. A missing
Docker runtime exits 2 and verifies nothing. A skipped check is never a pass.

For a quick manual smoke test:

```bash
docker run --rm argusos:0.2.0-arm64 --help
docker run --rm argusos:0.2.0-arm64 version
```

## 4. Data persistence

Create a named volume:

```bash
docker volume create argusos-data
```

Run a persistent command:

```bash
docker run --rm \
  --network none --read-only --cap-drop=ALL \
  --security-opt no-new-privileges \
  --pids-limit=64 --memory=512m --cpus=1 \
  --tmpfs /tmp:rw,noexec,nosuid,size=16m \
  -e ARGUS_HOME=/data \
  -v argusos-data:/data \
  argusos:0.2.0-arm64 status
```

A fresh volume should inherit `/data` owner UID/GID 65532 and mode 0700. Do not use root to repair a volume. If a
bind-mounted data directory is used, make it writable by UID 65532 yourself; the image will not chown host paths.

### Backup

Stop all containers using the volume first. Copy the whole `/data` tree, including `argus.sqlite3`, `-wal`, `-shm`,
`config.json`, activity and Linux secret files:

```bash
BACKUP="$PWD/argusos-backup-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$BACKUP"

docker create --name argusos-backup \
  -v argusos-data:/data \
  argusos:0.2.0-arm64 status >/dev/null
docker cp argusos-backup:/data/. "$BACKUP/"
docker rm argusos-backup >/dev/null

ls -la "$BACKUP"
```

The helper container is never started; `docker cp` reads the volume. Treat the backup as sensitive: it can contain
conversation data, memory, activity and Linux 0600 secret files.

### Inspect

```bash
docker volume inspect argusos-data
docker cp argusos-backup:/data/argus.sqlite3 /tmp/argus-inspect.sqlite3
sqlite3 /tmp/argus-inspect.sqlite3 'PRAGMA user_version; PRAGMA journal_mode;'
```

Use a temporary inspection copy. Do not expose the real volume to unrelated containers.

### Restore

Create/stop the target containers, then copy with the correct owner:

```bash
docker create --name argusos-restore \
  -v argusos-data:/data \
  argusos:0.2.0-arm64 status >/dev/null
docker cp --chown=65532:65532 "$BACKUP/." argusos-restore:/data
docker rm argusos-restore >/dev/null

docker run --rm ... -v argusos-data:/data argusos:0.2.0-arm64 status
```

Do not restore a newer schema into an older binary. v0.2 migrates v1→v2 additively; downgrades are unsupported.
Keep the whole directory together; copying only the main database can miss WAL content.

## 5. Multi-platform build

Build each platform separately and test each image:

```bash
# Native arm64
ARGUS_IMAGE=argusos:0.2.0-arm64 \
ARGUS_DOCKER_PLATFORM=linux/arm64 \
./scripts/build-docker-image.sh
ARGUS_IMAGE=argusos:0.2.0-arm64 \
ARGUS_EXPECT_PLATFORM=linux/arm64 \
./packaging/docker/test-image.sh

# amd64 (may be emulated on Apple Silicon; label the result honestly)
ARGUS_IMAGE=argusos:0.2.0-amd64 \
ARGUS_DOCKER_PLATFORM=linux/amd64 \
./scripts/build-docker-image.sh
ARGUS_IMAGE=argusos:0.2.0-amd64 \
ARGUS_EXPECT_PLATFORM=linux/amd64 \
./packaging/docker/test-image.sh
```

The prepared CI uses native `ubuntu-24.04` and `ubuntu-24.04-arm` runners. If the arm64 runner label is unavailable,
use an explicitly emulated arm64 build and record it as emulated; never describe QEMU output as native hardware.

## 6. CI artifacts and handoff

The workflow is `.github/workflows/docker-validation.yml`. It executed successfully for v0.8 commit
`c586a1c…` in run <https://github.com/MHK-ctrl/ArgusOS/actions/runs/49112142669>. It:

- runs native `linux/amd64` and `linux/arm64` jobs;
- per-platform artifacts are named `argusos-amd64` and `argusos-arm64`;
- each contains `argusos-<arch>.tar`, its `.sha256`, `metadata.txt`, `build.log`, `test.log`,
  `argusos-<arch>.cdx.json`, `argusos-<arch>.trivy.json` and `trivy-version.txt`;
- `metadata.txt` records platform, version, local image ID, size, archive format, SBOM/scan names and
  `published=false`;
- GitHub build-provenance attestations are attached to both archives and can be verified with
  `gh attestation verify`.

Load an archive locally:

```bash
docker load -i argusos-arm64.tar
docker image ls
docker image inspect argusos:0.2.0-arm64-ci
```

The archive is a Docker image archive. The public registry image is documented in section 7.

## 7. Published Docker Hub release

The owner approved `hamza27khan/argusos` as the public Docker Hub identity. The verified archives were published
by `.github/workflows/docker-publish.yml` in run
<https://github.com/MHK-ctrl/ArgusOS/actions/runs/49122472161>. The repository is public:

<https://hub.docker.com/r/hamza27khan/argusos>

| Reference | Registry digest |
|---|---|
| `hamza27khan/argusos:0.2.0-amd64` | `sha256:91cffa63b413f7b1826afb2d141db99d83e515756cf282a6c822d07fb6b2728c` |
| `hamza27khan/argusos:0.2.0-arm64` | `sha256:2030d42f8f88a46133c2e1eb1af8fda07a8f1ee77c4a7cc46f582e8134ba6091` |
| `hamza27khan/argusos:0.2.0` | `sha256:6fd2045bb9282b3bd896b621f017ce7da35f8c060210d345be50f6d9fe666427` |

The multi-arch manifest contains exactly `linux/amd64` and `linux/arm64`. No moving `0.2` or `latest` tag was
created. Native AMD64/ARM64 pull and runtime verification passed in
<https://github.com/MHK-ctrl/ArgusOS/actions/runs/49122825213>.

```bash
docker pull hamza27khan/argusos:0.2.0
docker run --rm --network none --read-only --cap-drop=ALL \
  --security-opt no-new-privileges \
  -e ARGUS_HOME=/data -v argusos-data:/data \
  hamza27khan/argusos:0.2.0 version
```

Keyless image and manifest signatures were created by `docker-publish.yml`; independent verification passed:

```bash
cosign verify \
  --certificate-identity "https://github.com/MHK-ctrl/ArgusOS/.github/workflows/docker-publish.yml@refs/heads/main" \
  --certificate-oidc-issuer "https://token.actions.githubusercontent.com" \
  hamza27khan/argusos@sha256:6fd2045bb9282b3bd896b621f017ce7da35f8c060210d345be50f6d9fe666427
```

The push uses a scoped Docker Hub repository token stored only as the Actions secret `DOCKERHUB_TOKEN`. Rotate or
revoke it after the release. Never retag published bytes.

## 8. Supply-chain gates

The v0.8 pipeline executes the artifact-level gates:

- Syft produces a CycloneDX 1.7 image SBOM, uploaded with each archive.
- Trivy scans each archive; the final images report **0 critical/high**, 26 medium, 12 low and 3 unknown.
- GitHub build-provenance attestations (SLSA v1) are attached to both archives and verified with
  `gh attestation verify`.
- Public sanitized evidence is in `artifacts/sbom/`, `artifacts/security/` and `artifacts/provenance/`.

```bash
# Verify the public evidence.
cd artifacts/sbom && shasum -a 256 -c SHA256SUMS
cd ../security && shasum -a 256 -c SHA256SUMS
gh attestation verify argusos-amd64.tar --repo MHK-ctrl/ArgusOS
gh attestation verify argusos-arm64.tar --repo MHK-ctrl/ArgusOS
```

Keyless archive signing was executed in `.github/workflows/sign-release.yml` run
<https://github.com/MHK-ctrl/ArgusOS/actions/runs/49114984532> using GitHub Actions OIDC and the public Sigstore
transparency log. Both signatures independently verify with Cosign v3.1.6. Bundles are in
`artifacts/signatures/` and attached to the GitHub release.

```bash
cosign verify-blob \
  --bundle argusos-amd64.tar.sigstore.json \
  --certificate-identity "https://github.com/MHK-ctrl/ArgusOS/.github/workflows/sign-release.yml@refs/heads/main" \
  --certificate-oidc-issuer "https://token.actions.githubusercontent.com" \
  argusos-amd64.tar
```

The published architecture images and multi-arch manifest were signed with keyless Cosign against their exact
registry digests. Both architecture images and the manifest returned successful Cosign verification.

```bash
# Verify an architecture image or the manifest by digest.
cosign verify \
  --certificate-identity "https://github.com/MHK-ctrl/ArgusOS/.github/workflows/docker-publish.yml@refs/heads/main" \
  --certificate-oidc-issuer "https://token.actions.githubusercontent.com" \
  hamza27khan/argusos@sha256:<IMAGE_OR_MANIFEST_DIGEST>
```

Do not add signing secrets to the repository. Prefer keyless OIDC over a long-lived private key. Docker Hub
publication requires a scoped repository token stored only as an Actions secret; rotate or revoke it after release.

## 9. Security limitations

- Containers share the host kernel/VM; Docker is not a virtual machine.
- A read-only bind mount still exposes the mounted host data to the container.
- An operator can override `--user`, `--privileged`, network and mounts; the image cannot enforce host flags.
- `--network none` is a documented default, not an egress firewall. Removing it permits network access.
- Linux secrets live in 0600 files under `/data`, weaker than macOS Keychain.
- `/data` is writable and unencrypted.
- The configured non-root UID is 65532; actual process UID is not independently observable in a shell-less
  Distroless image without adding a probe.
- The archives, both registry image digests and the multi-arch manifest have verified keyless Sigstore signatures.
- Neither architecture has been built or runtime-tested locally; verification is from native GitHub runners and
  Docker Hub pull tests.
- A Docker mount does **not** approve a folder. The ArgusOS PermissionBroker and one-shot approvals remain
  authoritative.

Do not describe the container as a complete security sandbox or a desktop replacement.
