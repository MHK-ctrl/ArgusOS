# ArgusOS v0.3 — Docker implementation

Date: 2026-12-13. Scope: a headless, one-shot CLI image. **The image was not built or run**: Docker is not installed
on this machine and no alternate container runtime is available. This report separates design/static review from
verified runtime evidence.

## Files

| File | Purpose |
|---|---|
| `packaging/docker/Dockerfile` | Multi-stage CLI-only image |
| `.dockerignore` | Small, secret-free context |
| `packaging/docker/test-image.sh` | 14 runtime/security checks (requires Docker) |
| `scripts/build-docker-image.sh` | Native-platform build via Buildx, size report, no push |
| `packaging/docker/compose.yaml` | Optional one-shot Compose helper with the same defaults |
| `packaging/docker/README.md` | User and publication documentation |

## Build stage

```dockerfile
ARG RUST_VERSION=1.100.1
ARG RUST_IMAGE_DIGEST=sha256:e8e9a26557403bec5a37ba8b0c3f57ec0992f984ade7dee820071ab418a86b85
FROM rust:${RUST_VERSION}-bookworm@${RUST_IMAGE_DIGEST} AS build
ARG CARGO_BUILD_JOBS=2
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN sed -i '/apps\/desktop\/src-tauri/d' Cargo.toml \
    && cargo build --release -p argus-cli \
    && test -x target/release/argus
```

- Rust **1.100.1**, the actual local toolchain, on Debian bookworm. The tag and the multi-arch index digest are both
  pinned; the digest was resolved read-only from Docker Hub.
- Only `Cargo.toml`, `Cargo.lock`, `crates/` and the license enter the context. The desktop member is removed from the
  copied manifest so Cargo resolves the CLI graph, not Tauri.
- `CARGO_BUILD_JOBS` defaults to **2**; the build script also passes it as a build arg.
- No secrets, `.env`, model, frontend or `target/` directory is copied.
- The build uses the existing `release` profile (`opt-level = "z"`, thin LTO, one codegen unit, strip, abort).

**Graph check performed on macOS:** a temporary copy of the workspace with the desktop member removed built
`cargo build --release -p argus-cli` successfully in **34.65 s** with two jobs (265 MiB target directory) and produced
an executable `argus`. A second check with a deliberately empty desktop `src/lib.rs` found no compiled Tauri artifacts.
This validates the Cargo graph, **not** Linux linkage.

## Runtime stage

```dockerfile
FROM gcr.io/distroless/cc-debian12:nonroot@sha256:9dac0a79194e45a7da0158a9c6da57b217585af0786db3845d1f0ec1a0dd182f AS runtime
COPY --from=build --chown=65532:65532 /src/target/release/argus /usr/local/bin/argus
COPY --from=build --chown=65532:65532 /out/data /data
COPY --chown=65532:65532 LICENSE /usr/share/doc/argusos/LICENSE
ENV ARGUS_HOME=/data HOME=/data
WORKDIR /workspace
VOLUME ["/data"]
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/argus"]
CMD ["--help"]
```

- Base: `gcr.io/distroless/cc-debian12:nonroot`, tag and index digest pinned. It supplies glibc, libgcc and CA roots
  without a shell, package manager, Node, Rust, Cargo or frontend tooling.
- The application payload is the binary and license only; the base supplies libc/libgcc/CA roots and minimal
  metadata. No source, build cache, model, GUI stack or server is present.
- **UID/GID 65532:65532** and no `USER root` anywhere. The image does not start as root.
- `/data` is pre-created with 65532 ownership. Docker initialises a fresh named volume with that ownership, so the
  non-root process can create SQLite/WAL/config files. A bind-mounted `/data` must be made writable by UID 65532 by
  the operator; the image never runs root to `chown` a host path.
- `ARGUS_HOME=/data` matches the CLI's real environment override. `HOME=/data` avoids writes outside the volume.
- `/workspace` is a neutral working directory for explicitly mounted documents.
- Direct entrypoint; `CMD ["--help"]` means a bare `docker run` prints help and exits. There is no server mode and no
  healthcheck.
- `/tmp` is expected as a small `noexec,nosuid` tmpfs in documented commands. SQLite's main state stays in `/data`;
  no application code writes to `/tmp` directly (searched the runtime/CLI/storage crates).

## Persistent data and SQLite

- The database, WAL/SHM files, `config.json`, activity log and Linux 0600 secret files live under `/data`.
- Named-volume workflow is documented, with `--read-only` root and only `/data` writable.
- SQLite WAL is expected to work on a normal named volume; it would also work on a writable bind mount. This is
  **not runtime verified** in this environment.
- A fresh data directory costs about **188 KiB** after `status` and remains 188 KiB after indexing a one-file corpus
  (WAL is checkpointed on clean close). This was measured with the native CLI, not the container.

## One-shot CLI behaviour

```bash
docker run --rm argusos:0.2.0 --help
docker run --rm argusos:0.2.0 version
docker run --rm argusos:0.2.0 status
docker run --rm argusos:0.2.0 doctor
docker run --rm argusos:0.2.0 search "sqlite fts5"
```

Every invocation opens the SQLite database, runs one command and exits. The documented commands add:

```text
--network none --read-only --cap-drop=ALL --security-opt no-new-privileges
--pids-limit=64 --memory=512m --cpus=1
--tmpfs /tmp:rw,noexec,nosuid,size=16m
-e ARGUS_HOME=/data -v argusos-data:/data
```

Host documents are mounted explicitly and read-only (`-v "$PWD/docs:/workspace:ro"`), then approved with
`folders add /workspace`, indexed and searched. Mounting is not approval; the broker and approved-root policy still
apply inside the container.

## Compose decision

A small `compose.yaml` **is included** because it materialises the same security defaults (non-root, read-only root,
cap-drop, no network, limits, tmpfs, named volume) and makes one-shot runs less error-prone:

```bash
docker compose -f packaging/docker/compose.yaml run --rm argus status
```

It defines a single service with no restart policy and no long-running command. `docker compose up` is not the
documented workflow. Host mounts are added per `run` (`-v ...`), so the default cannot expose the home directory or
the Docker socket. If Compose is unavailable, the `docker run` examples are complete on their own.

## Multi-architecture

Both base images are pinned as multi-arch OCI indexes containing `linux/amd64` and `linux/arm64`. The Dockerfile has
no architecture-specific paths and uses Cargo's target-native build, so Buildx can build either platform; a
non-native target would rely on the builder's emulation (QEMU), which was not installed or configured.

| Platform | Status |
|---|---|
| `linux/arm64` | Dockerfile designed; **not built/tested** |
| `linux/amd64` | Dockerfile designed; **not built/tested** |

No multi-arch manifest exists. Do not claim either architecture until `test-image.sh` passes per platform.

## Build/test commands

```bash
# Native arm64 on Apple Silicon
./scripts/build-docker-image.sh

# Full image checks (requires the image above)
./packaging/docker/test-image.sh

# Explicit amd64 experiment (may emulate; not run here)
ARGUS_DOCKER_PLATFORM=linux/amd64 ./scripts/build-docker-image.sh
```

Both scripts exit **2** with a clear SKIP when Docker is missing, rather than pretending the image exists. In this
environment:

```text
$ ./scripts/build-docker-image.sh
SKIP: Docker is not installed; the image was not built.
exit=2

$ ./packaging/docker/test-image.sh
SKIP: Docker is not installed; image runtime was not verified.
exit=2
```

## Static verification performed

- Dockerfile stage order, variable scope, digest substitution and `COPY --from` paths reviewed.
- `.dockerignore` excludes `.git`, `target`, `dist`, `node_modules`, `apps/desktop`, `docs`, `tests`, `scripts`,
  `*.md`, env/key/database files and archives; `LICENSE` and `Cargo.*` remain.
- Compose YAML parsed successfully; service has `user: 65532:65532`, `network_mode: none`, `read_only: true`,
  `cap_drop: [ALL]` and `no-new-privileges:true`.
- `test-image.sh` implementation reviewed: unique timestamp/PID volume name, refusal to reuse an existing volume,
  trap cleanup that deletes only the volume it created, isolated corpus directory, no home/Docker-socket mounts.
- Base image tags/digests were confirmed against public registry metadata (Docker Hub `1.100.1-bookworm`; GCR
  distroless `cc-debian12:nonroot`).

## Not verified

- Image build success, Linux linkage, final image size, compressed size, layer count, startup time, memory use.
- SQLite WAL on a Docker named volume and non-root writes to `/data`.
- Read-only root compatibility, tmpfs behavior, capability/security-option behavior.
- `test-image.sh`'s 14 checks have **not executed**.
- `linux/amd64` build and any multi-arch manifest.

These are blockers for a Docker Hub publication, not a reason to describe the image as ready.

## Resource expectations (not measurements)

The native macOS binary is 3.7 MiB. Distroless `cc-debian12` adds glibc/libgcc/CA roots but no package manager or
shell. The final image should be far smaller than a Debian-slim image with a Rust build, but **no image size is
claimed** until built. 512 MiB memory, one CPU and 64 PIDs are conservative CLI limits, not tuned benchmarks.
