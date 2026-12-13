# ArgusOS v0.3 — container security review

Date: 2026-12-13. Target: `packaging/docker/Dockerfile` and the documented run profiles. **Runtime controls have not
been exercised** because Docker is absent. This review separates design intent from verified behaviour and does not
certify the image.

## Scope and trust boundaries

| Boundary | What is inside | What is outside |
|---|---|---|
| ArgusOS application | CLI process, SQLite, PermissionBroker, approved folders | model/provider, host files not mounted |
| Container | `/usr/local/bin/argus`, `/data`, tmpfs `/tmp`, read-only root | Docker daemon, host kernel/VM, host filesystem |
| Docker host | daemon, images, volumes, bind mounts | container process after escape |

ArgusOS's PermissionBroker remains the authority for **which approved folder** an agent may read. Docker is an outer
packaging boundary for **which host paths and kernel capabilities** exist at all. Neither replaces the other.

## Intended controls

| Control | Implementation | Status |
|---|---|---|
| Non-root user | `USER 65532:65532`; no root stage in runtime | In Dockerfile; **not runtime-verified** |
| Read-only root | documented `--read-only`; app state only in `/data` | In commands/test script; **not runtime-verified** |
| Capabilities | documented/tested `--cap-drop=ALL` | Not runtime-verified |
| Privilege escalation | `--security-opt no-new-privileges` | Not runtime-verified |
| PID/memory/CPU limits | `--pids-limit=64 --memory=512m --cpus=1` | Not runtime-verified |
| No host namespaces | no `--pid=host`, `--network=host`, `--privileged` in docs/test/Compose | Static review |
| No Docker socket | no `/var/run/docker.sock` mount in docs/test/Compose | Static review |
| Minimal runtime | distroless `cc-debian12:nonroot`; no shell/package manager/Node/Rust | Static review; not built |
| Temporary files | `/tmp` tmpfs `rw,noexec,nosuid,size=16m` | Not runtime-verified |
| Credentials | no `ENV`/`ARG` secrets; test rejects credential-looking env names; no keys baked in | Test script ready; not run |
| Network default | `--network none`; Compose `network_mode: none` | Not runtime-verified |
| Mount default | only `/data`; host docs explicit read-only; no home/SSH/keychain/socket | Docs/test static review |
| Base pinning | Rust and distroless tags **and** multi-arch digests pinned | Digests resolved read-only |

## Findings

### C-01 — No container build or runtime verification (release blocker)

Docker is not installed; no alternate runtime exists. Consequently the image, non-root execution, read-only root,
volume ownership, WAL persistence, network isolation and all 14 checks in `packaging/docker/test-image.sh` are
**unverified**. This is the primary blocker to a Docker Hub publication.

### C-02 — Host flags are operator-controlled, not enforced by the image

The image defaults to non-root and the docs use conservative flags, but an operator can still run it with
`--user 0`, `--privileged`, a host network/PID namespace or a writable home mount. The image cannot prevent a
deliberately unsafe invocation. Documentation states the safe profile; it is not a policy engine.

### C-03 — Bind mounts expose host data before ArgusOS sees it

A read-only `/workspace` mount lets the container read those files, and an explicit `folders add /workspace` makes
that mount an approved root. Mounting `/`, `$HOME`, `~/.ssh`, keychains or credential directories would expose them
to any process in the container, even though the broker still denies unapproved paths. The docs forbid broad mounts
and recommend a dedicated folder. A **writable** bind mount is required only for file proposals, and should be a
dedicated folder, never a home directory.

### C-04 — Docker networking is not an egress firewall

`--network none` prevents network access in the documented profile. If the operator removes it, the container can
use the Docker network; ArgusOS does not filter packets. Cloud routing remains an explicit application policy and
keys are not baked into the image. Do not describe Docker networking as a complete egress control.

### C-05 — Linux secret storage is a 0600 file inside the volume

On Linux, the CLI uses `FileSecretStore`: 0600 files under `/data/secrets` (0700 directory). Anyone who can read the
volume or its backups can read those secrets. This is weaker than macOS Keychain and is unchanged by
containerization. Docker secrets/env injection is not integrated; `-e API_KEY=...` would expose the value in image
inspection and process environments and is not recommended.

### C-06 — Container shares the host's Linux kernel/VM

On macOS, Docker Desktop runs a Linux VM; containers share that VM's kernel. A kernel or runtime escape is outside
ArgusOS's control. On Linux hosts, containers share the host kernel directly. Docker is not a virtual machine
boundary and is not claimed as one.

### C-07 — No image signing, SBOM or provenance attestation

Base images are pinned by digest and the lockfile pins crates, but the final image is not signed, has no SBOM and no
SLSA provenance. A future release should add signing/attestation and scan the built image.

### C-08 — `/data` is intentionally writable and unencrypted

SQLite needs write access. Volume permissions and host disk encryption are the operator's responsibility. ArgusOS
does not encrypt the database. Backups must include WAL/SHM and secret files and should be protected accordingly.

### C-09 — Distroless reduces tooling but is not a sandbox

Removing a shell and package manager reduces convenience for an attacker and image size, but does not prevent code
execution in the CLI process. Application-level path checks still fail open only through a bug/exploit; there is no
kernel sandbox.

### C-10 — Compose does not add enforcement

`compose.yaml` encodes the safe flags for convenience. Users can override `network_mode`, `user`, mounts or limits.
It is not a mandatory policy and does not run as a service.

## PermissionBroker behaviour in a container

No broker code is container-specific. Canonical paths are resolved **inside** the container namespace:

- `/workspace/...` is a normal absolute path; it is denied until the folder is explicitly approved.
- Approvals are one-shot, exact-path and expire after ten minutes; they cannot widen roots.
- A host path not mounted at all is unreachable regardless of approval.
- A mounted path outside every approved folder is still a hard `Deny`.
- Mounting a folder, or approving it, does not grant write access; file writes remain proposals requiring review.

The outer mount is therefore a **necessary but not sufficient** condition for access. This preserves the v0.2
security model and does not weaken path validation for container convenience.

## Test plan (not executed)

`packaging/docker/test-image.sh` is designed to verify:

1. image starts (`--help`);
2. help;
3. version;
4. status;
5. doctor;
6. configured non-root UID/GID;
7. database creation in `/data`;
8. persistence across `--rm` containers via a named volume;
9. read-only host folder approval/indexing;
10. search over a test corpus;
11. no network required (`--network none`);
12. read-only root compatibility;
13. no credential-looking env or log content;
14. one-shot clean exit.

It uses a unique volume name, refuses to reuse an existing volume, and deletes only the volume it created. It never
mounts the real project directory as writable data and never reads user secrets. Until this passes, those items are
**not** verified.

## Verdict

The design follows least privilege at the container boundary and preserves the application broker. It is **not
release-ready**: C-01 blocks any image claim, and C-02 through C-07 must be documented as residual risks. No image
has been published or pushed.
