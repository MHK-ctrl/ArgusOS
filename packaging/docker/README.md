# ArgusOS CLI container

This directory contains the packaging for a **headless ArgusOS CLI image**. It is the same Rust runtime and the same
`argus` commands used by the desktop application, without the Tauri window, React frontend, Node.js or any desktop
tooling.

> **Status: published on Docker Hub and as GitHub release archives.** The public multi-arch image is
> `hamza27khan/argusos:0.2.0`. Docker is not installed on the current development machine, so the image has **not
> been built or executed locally**. Native `linux/amd64` and `linux/arm64` builds and the full **21/21** runtime
> contract have passed on GitHub-hosted native runners; native pull/runtime checks also passed against Docker Hub.
> The registry images and manifest have independently verified keyless signatures.
>
> The images contain bundled SQLite **3.54.1** after the `RUSTSEC-2026-0459` remediation. See
> `docs/reports/ARGUSOS_FINAL_DISTRIBUTION_COMPLETION_REPORT.md`.

| Gate | Status |
|---|---|
| Dockerfile and base contents reviewed | Yes |
| Image built locally | **No** (Docker unavailable) |
| Native amd64/arm64 images built in CI | **Yes** |
| 21 runtime checks per architecture | **21 / 21 each** |
| CI workflow configured | Yes |
| CI workflow executed | **Yes** |
| Keyless archive signatures | **Yes, Cosign `Verified OK`** |
| Docker image + manifest signatures | **Yes, Cosign verify passed** |
| Published to Docker Hub | **Yes** (`hamza27khan/argusos:0.2.0`) |
| Attached to GitHub release | **Yes** |

## What the image contains

- The native `argus` CLI built from this repository at version **0.2.0**.
- A minimal Linux runtime (glibc, libgcc and CA roots from distroless `cc-debian13`).
- The Apache-2.0 license.
- A non-root `65532:65532` user and a writable `/data` directory.

Both base images are pinned by version tag **and** multi-architecture digest in the Dockerfile
(`rust:1.100.1-bookworm` and `gcr.io/distroless/cc-debian13:nonroot`).

## What it does not contain

- The Tauri desktop application or any GUI/X11/Wayland/VNC/browser stack.
- Node.js, npm, Rust, Cargo, Clang or build caches.
- The React frontend or any web server.
- Models or model weights.
- Credentials, API keys, `.env` files, SQLite development databases or user data.
- A server mode. The container is a **one-shot CLI**, not a daemon.

## Install the image locally

```bash
./scripts/build-docker-image.sh
```

The script builds for the native platform (`linux/arm64` on Apple Silicon) and tags `argusos:0.2.0`. It needs a
working Docker daemon and Buildx. If Docker is missing, the script exits with status 2 and an explicit skip message
instead of pretending the image exists. On success it prints the local image ID, platform, size and build duration;
there is still no registry digest until an owner-approved push.

Verify the built image with the full one-shot contract:

```bash
./packaging/docker/test-image.sh
```

The script performs **21 checks** (20 when no expected platform is supplied), including the CLI surface,
configured non-root user, hardened run profile, persistence, SQLite WAL mode and schema, broker denial for an
unapproved mounted folder, exit-code propagation, credential hygiene and absence of a shell. It never deletes a
pre-existing volume or container and exits 2 when Docker is unavailable.

The workflow publishes per-architecture image IDs, sizes, archive SHA-256 values, CycloneDX SBOMs and Trivy
reports as build artifacts. The final distribution report records the exact verified registry identities.

The published multi-arch image is:

```text
hamza27khan/argusos:0.2.0
```

```bash
docker pull hamza27khan/argusos:0.2.0
```

The `hamza27khan` namespace was explicitly approved by the owner for the public release.

## Run

```bash
docker run --rm argusos:0.2.0 --help
docker run --rm argusos:0.2.0 version
docker run --rm argusos:0.2.0 status
docker run --rm argusos:0.2.0 doctor
docker run --rm argusos:0.2.0 search "sqlite fts5"
```

Each command opens the SQLite database, performs the action and exits. Do not add a command that waits forever;
there is no service to keep alive.

## Persistent data

All ArgusOS state belongs in `/data`, which is also `ARGUS_HOME`. Use a named volume so the container filesystem
remains disposable and read-only:

```bash
docker volume create argusos-data

docker run --rm \
  --network none \
  --read-only \
  --cap-drop=ALL \
  --security-opt no-new-privileges \
  --pids-limit=64 \
  --memory=512m \
  --cpus=1 \
  --tmpfs /tmp:rw,noexec,nosuid,size=16m \
  -e ARGUS_HOME=/data \
  -v argusos-data:/data \
  argusos:0.2.0 status
```

A fresh named volume inherits the image's `/data` ownership (`65532:65532`) so the non-root process can write its
SQLite database, WAL files, configuration, activity log and (on Linux) 0600 secret files. Do not fix permission
problems by running as root. If you use a bind mount for `/data`, you are responsible for making it writable by UID
65532; the image will not `chown` host paths.

SQLite uses WAL mode. The `-wal` and `-shm` files live next to `argus.sqlite3` in `/data`; keep the whole directory
together when copying or backing it up.

## Read-only host folders

Mount only the documents ArgusOS should see, read-only by default:

```bash
docker run --rm \
  --network none \
  --read-only \
  --cap-drop=ALL \
  --security-opt no-new-privileges \
  --tmpfs /tmp:rw,noexec,nosuid,size=16m \
  -e ARGUS_HOME=/data \
  -v argusos-data:/data \
  -v "$PWD/sample-documents:/workspace:ro" \
  argusos:0.2.0 folders add /workspace --label "sample documents"
```

Then index and search in separate invocations:

```bash
docker run --rm ... -v "$PWD/sample-documents:/workspace:ro" argusos:0.2.0 index
docker run --rm ... -v "$PWD/sample-documents:/workspace:ro" argusos:0.2.0 search "example query"
```

The mount is the **only** host folder visible. Never mount `/`, `$HOME`, `~/.ssh`, keychains, credential stores or
the Docker socket. The image's `PermissionBroker` and approved-folder policy still apply inside the container:
mounting a folder does not approve it, and approvals cannot widen the approved roots. A bind mount does grant the
container whatever access the mount flags allow; that is a Docker boundary, separate from ArgusOS's application
policy.

Read-only mounts are suitable for indexing and search. File-write proposals need a writable target; if you enable
them, mount only a dedicated writable folder, never a broad home directory.

## Network

The documented default is `--network none`. ArgusOS is local-first and does not silently fall back to a cloud
provider.

If you deliberately remove that restriction, the container can reach whatever the Docker network allows. Docker
networking is **not** an egress firewall, and ArgusOS does not ship one. Cloud routing remains an explicit policy
choice (`argus config set-policy ...`); keys must be provided through the application, not baked into the image.
On Linux, secrets are stored in 0600 files under `/data`, which is weaker than macOS Keychain. Do not put
credentials in `docker run -e`, `--env-file` committed to Git, or image `ENV`/`ARG` values.

## Security model

The image applies conservative defaults:

- non-root UID/GID `65532:65532`;
- read-only root filesystem in the documented commands;
- `--cap-drop=ALL` and `no-new-privileges`;
- no privileged mode, host PID/network namespace or Docker socket;
- PID, memory and CPU limits;
- a 16 MiB `noexec,nosuid` tmpfs for `/tmp`;
- no shell, package manager or build tools in the final image;
- no credentials in image layers.

Containers share the host kernel. Docker isolation is not a substitute for ArgusOS's application-level
PermissionBroker, and the broker is not a kernel sandbox. See `SECURITY.md`,
`docs/security/THREAT_MODEL.md`, `docs/reports/ARGUSOS_V04_DOCKERFILE_AUDIT.md` and the v0.3 container review in
`docs/reports/ARGUSOS_V03_CONTAINER_SECURITY_REVIEW.md`.

The runtime is the pinned distroless `cc-debian13:nonroot` index. Registry package metadata and the image scan
show glibc, `libgcc_s`, `libstdc++`, CA roots and `nonroot:65532`; distroless intentionally provides no shell or
package manager. This is **base-image content evidence**, not a substitute for the full runtime contract. See
`docs/reports/ARGUSOS_FINAL_DISTRIBUTION_COMPLETION_REPORT.md`.

## Architectures

| Platform | Status |
|---|---|
| `linux/arm64` | **Verified in CI**: native build, 21/21 checks |
| `linux/amd64` | **Verified in CI**: native build, 21/21 checks |

Both images were built on native GitHub-hosted runners (`ubuntu-24.04-arm` and `ubuntu-24.04`). No multi-arch
manifest exists until an owner-approved registry publication. Do not advertise a multi-arch manifest before that
publication.

## Resource requirements

The runtime is intentionally tiny, but SQLite and a small Rust binary still need room:

- memory limit: 512 MiB is comfortable for CLI indexing/search;
- CPU: 1 CPU is enough for one-shot commands; indexing large folders benefits from more;
- data volume: proportional to the indexed corpus and SQLite WAL.

CI-measured image sizes: **26.7 MiB (`linux/amd64`)** and **36.4 MiB (`linux/arm64`)**. The native macOS CLI is
about 3.7 MiB. The runtime adds glibc, libgcc, CA roots and SQLite 3.54.1 statically in the binary, without a shell,
Node or Rust.

## Updating and removing

```bash
# Rebuild the local image after a new build
./scripts/build-docker-image.sh

# Remove the local image
docker image rm argusos:0.2.0

# Remove the data volume only when you intend to erase all ArgusOS data
docker volume rm argusos-data
```

A future registry update would pull a new immutable version tag; `hamza27khan/argusos:0.2.0` is the current public image.

## Backup and recovery

Stop all containers using the volume, then copy the whole `/data` contents (including `argus.sqlite3`,
`-wal`, `-shm`, `config.json`, activity and secret files). A SQLite backup made while the database is open should
use the SQLite backup API or a filesystem snapshot; copying only the main database file can miss WAL content.
Exact `docker cp --chown` backup/restore commands are in
`docs/deployment/DOCKER_BUILD_AND_PUBLICATION_RUNBOOK.md`.

Do not restore a newer schema into an older binary. v0.2 migrates schema v1 to v2 additively; downgrades are not
supported.

## Compose

`compose.yaml` encodes the same security defaults for a one-shot command:

```bash
docker compose -f packaging/docker/compose.yaml run --rm argus status
docker compose -f packaging/docker/compose.yaml run --rm \
  -v "$PWD/sample-documents:/workspace:ro" argus folders add /workspace
```

It defines no long-running service. Compose is optional; the `docker run` examples remain the source of truth.

## CI validation and artifacts

`.github/workflows/docker-validation.yml` runs both native jobs on every Docker packaging change. It:

- builds `linux/amd64` on `ubuntu-24.04` and `linux/arm64` on `ubuntu-24.04-arm` as separate native matrix jobs;
- runs the 21-check image script with the expected platform;
- records image ID, platform, size, version, archive SHA-256, build/test logs and metadata;
- generates a CycloneDX image SBOM and a Trivy vulnerability report for each archive;
- requests a GitHub build-provenance attestation for each image archive;
- saves the image archive and all evidence with `actions/upload-artifact` for 14 days;
- never logs in, pushes, publishes or creates a registry repository.

The latest successful run, its SBOM/scan artifacts and attestation link are available from GitHub Actions.

Local image loading from a CI artifact:

```bash
docker load -i argusos-arm64.tar
docker image inspect argusos:0.2.0-arm64-ci
```

The workflow produces SBOMs, image vulnerability scans and GitHub build-provenance attestations. Keyless archive
signing was executed in `.github/workflows/sign-release.yml` run `49114984532`; both bundles verify with Cosign and
are attached to the GitHub release. Registry publication was executed in `.github/workflows/docker-publish.yml`
run `49122472161`; both architecture images and the multi-arch manifest are signed and independently verified. The
npm package is published to its public registry. The Rust dependency audit is green with 0 vulnerabilities and one
informational unmaintained warning.

## Published Docker Hub image

The public multi-arch image is <https://hub.docker.com/r/hamza27khan/argusos>.

```bash
docker pull hamza27khan/argusos:0.2.0
docker run --rm --network none --read-only --cap-drop=ALL \
  --security-opt no-new-privileges \
  -e ARGUS_HOME=/data -v argusos-data:/data \
  hamza27khan/argusos:0.2.0 version
```

| Platform | Registry digest |
|---|---|
| `linux/amd64` | `sha256:91cffa63b413f7b1826afb2d141db99d83e515756cf282a6c822d07fb6b2728c` |
| `linux/arm64` | `sha256:2030d42f8f88a46133c2e1eb1af8fda07a8f1ee77c4a7cc46f582e8134ba6091` |
| Multi-arch manifest | `sha256:6fd2045bb9282b3bd896b621f017ce7da35f8c060210d345be50f6d9fe666427` |

Only the immutable `0.2.0` tag and architecture-specific tags are published; no moving `0.2` or `latest` tag was
created. Never retag a published version with different contents.

Verify the manifest signature:

```bash
cosign verify \
  --certificate-identity "https://github.com/MHK-ctrl/ArgusOS/.github/workflows/docker-publish.yml@refs/heads/main" \
  --certificate-oidc-issuer "https://token.actions.githubusercontent.com" \
  hamza27khan/argusos@sha256:6fd2045bb9282b3bd896b621f017ce7da35f8c060210d345be50f6d9fe666427
```

No OCI source or documentation URL label is set because this checkout has no verified public repository URL.
Add `org.opencontainers.image.source` and `.documentation` only after the owner confirms real URLs.

## License

Apache-2.0. The image includes the repository `LICENSE` at `/usr/share/doc/argusos/LICENSE`.
