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

The workflow is `.github/workflows/docker-validation.yml`. It is **configured, not executed**. Once the owner commits
and pushes and dispatches the workflow:

- per-platform artifacts are named `argusos-amd64` and `argusos-arm64`;
- each contains `argusos-<arch>.tar`, its `.sha256`, `metadata.txt`, `build.log` and `test.log`;
- `metadata.txt` records platform, version, local image ID, size, archive format and `published=false`.

Load an archive locally:

```bash
docker load -i argusos-arm64.tar
docker image ls
docker image inspect argusos:0.2.0-arm64-ci
```

The archive is a Docker image archive, not a registry digest. No image exists on Docker Hub.

## 7. Docker Hub release (owner-approved only)

Namespace and repository ownership must be confirmed. No namespace is invented here.

```bash
# 1. Build and test both platforms first.
# 2. Authenticate interactively; never paste a token into a script.
docker login

# 3. Publish a multi-arch manifest only after both platform tests passed.
docker buildx build \
  --platform linux/amd64,linux/arm64 \
  --tag <DOCKERHUB_NAMESPACE>/argusos:0.2.0 \
  --tag <DOCKERHUB_NAMESPACE>/argusos:0.2 \
  --tag <DOCKERHUB_NAMESPACE>/argusos:latest \
  --push \
  -f packaging/docker/Dockerfile \
  .

# 4. Verify from a clean machine.
docker pull <DOCKERHUB_NAMESPACE>/argusos:0.2.0
docker run --rm <DOCKERHUB_NAMESPACE>/argusos:0.2.0 version
docker buildx imagetools inspect <DOCKERHUB_NAMESPACE>/argusos:0.2.0
```

Recommended tags: immutable `0.2.0`, moving `0.2`, `latest` only while 0.2 is newest. Never retag published bytes.
No push or repository creation is part of this milestone.

## 8. Supply-chain gates (not executed)

Before a production release:

```bash
syft "$IMAGE" -o spdx-json=argusos.spdx.json
grype "sbom:argusos.spdx.json" -o json=argusos-vulnerabilities.json
trivy image --format cyclonedx --output argusos.cyclonedx.json "$IMAGE"

# After an approved registry push:
cosign sign --yes "$REGISTRY_IMAGE@$IMAGE_DIGEST"
cosign attest --yes --predicate argusos.spdx.json --type spdxjson \
  "$REGISTRY_IMAGE@$IMAGE_DIGEST"
```

BuildKit provenance/SBOM should be enabled in the release pipeline. No SBOM, scan, signature or attestation exists
today. Do not add signing secrets to the repository.

## 9. Security limitations

- Containers share the host kernel/VM; Docker is not a virtual machine.
- A read-only bind mount still exposes the mounted host data to the container.
- An operator can override `--user`, `--privileged`, network and mounts; the image cannot enforce host flags.
- `--network none` is a documented default, not an egress firewall. Removing it permits network access.
- Linux secrets live in 0600 files under `/data`, weaker than macOS Keychain.
- `/data` is writable and unencrypted.
- The configured non-root UID is 65532; actual process UID is not independently observable in a shell-less
  Distroless image without adding a probe.
- The image is unsigned until the signing gate is implemented.
- Neither architecture has been built or runtime-tested locally.
- A Docker mount does **not** approve a folder. The ArgusOS PermissionBroker and one-shot approvals remain
  authoritative.

Do not describe the container as a complete security sandbox or a desktop replacement.
