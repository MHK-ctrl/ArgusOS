# Security

ArgusOS is built on the assumption that **the model can be wrong, can be manipulated, and can be talked into
asking for the wrong thing.** Security decisions therefore live outside the model.

This document reflects **v0.2.0**. The independent audit that produced these changes is in
[`docs/reports/ARGUSOS_V02_SECURITY_AUDIT.md`](docs/reports/ARGUSOS_V02_SECURITY_AUDIT.md).

## What is enforced in this build

| Control | Implementation | Tested |
|---|---|---|
| Capability model (`filesystem.*`, `network.access`, `process.execute`, `clipboard.*`, `application.launch`) | `argus-core::permissions` | unit |
| Hard denial of `process.execute`, `application.launch`, `clipboard.*` | `argus-security::broker` | unit |
| Canonical-path scope check; `..`, symlink and prefix collisions rejected | `argus-security::paths` | unit |
| **Opened-descriptor verification** for reads (`F_GETPATH` / `/proc/self/fd`, regular file only, `O_NONBLOCK`) | `PathPolicy::open_read` | unit (incl. FIFO, symlink) |
| Credential filenames and key material denied everywhere | deny-list in `paths.rs`, indexer | unit |
| **One-shot approvals**: persisted, exact path, 10-minute expiry, consumed by one read | `approvals` table + broker + service | unit + integration |
| **Folders are the hard boundary**; an approval can never widen it; outside-root is `Deny` | broker + `policy_for` | unit + integration |
| **Agent reads go through the broker**, not a direct policy call | `AgentService::agent_read_file` | integration |
| Write proposals: no write before approval; content must be unchanged; symlink target refused; `create_new` temp + atomic rename | `apply_proposal` | integration (content swap, temp symlink) |
| Cancellation: chat + agent runs, prompt stream stop, state cleaned up, pending approvals invalidated | runtime + providers | unit + integration |
| Credential storage: Keychain via **stdin**, never argv; Linux 0600 file (weaker, reported) | `argus-security::secrets` | opt-in keychain test |
| Audit redaction before insert | `argus-security::redact` | unit + integration |
| Local-only routing default; cloud refused unless policy changed *and* provider selected; no silent fallback | `argus-providers::registry` | unit + integration |

## What is **not** enforced

- **No kernel sandbox on macOS.** Path checks are application-level. A bug in ArgusOS, or code execution inside
  the Tauri WebView, would bypass them. The Settings screen and `status` say so.
- **No bubblewrap adapter on Linux yet.** The same application-level checks apply.
- **No network egress firewall.** Cloud policy is a routing decision, not a packet filter.
- **TOCTOU is narrowed, not eliminated.** Reads verify the opened FD's real path; writes verify unchanged content
  and use `create_new` + rename. A same-user attacker with directory write access can still race the final
  resolve/rename. No `openat` capability chain exists.
- **No encrypted database.** Use FileVault / LUKS.
- **MCP integrations are not shipped.**

A passing test suite is not a security certification.

## Approval model (v0.2)

1. An agent (via the Agent Hub or CLI) asks for `filesystem.read` on a path.
2. The broker answers `Allow`, `NeedsApproval` or `Deny`.
   - Outside every approved folder, or a protected filename → **Deny** (no approval can widen folders).
3. A `NeedsApproval` becomes a row in `approvals`, expiring in 10 minutes.
4. The user approves or denies explicitly. Approval creates a **one-shot** grant for that exact path.
5. The next successful read consumes the grant; a second read needs a new approval.
6. Denials and expiries leave the file untouched and are audited.

Approvals persist across processes/restarts (schema v2) and are deleted on use or expiry.

## Distribution packaging (v0.3)

The npm package and container ship the **CLI only**. They do not include the desktop app or change the broker,
path policy, credential deny-list or routing defaults.

- The npm package contains a native macOS arm64 binary and a launcher that spawns it directly (no shell). It
  contains no credentials and no data. The binary is unsigned/notarised only if the owner signs the release.
- The container runs as non-root UID 65532 on a read-only root filesystem with all capabilities dropped and no
  network in documented commands. Docker shares the host kernel; bind mounts expose exactly the mounted paths,
  and mounting a folder does not approve it in ArgusOS.
- No image layer, `ENV` or `ARG` contains a credential. Secrets remain in the application's store: macOS Keychain
  or, on Linux, a 0600 file under `/data` (documented weaker fallback).
- Docker networking is not an egress firewall. If a user removes `--network none`, cloud reachability is governed
  by Docker networking and the user's routing policy, not by a packet filter.

See `docs/reports/ARGUSOS_V03_CONTAINER_SECURITY_REVIEW.md` and `packaging/docker/README.md`.

As of v0.9, the container images are **built and runtime-verified in GitHub Actions** for native `linux/amd64`
and `linux/arm64` (21/21 checks each). The runtime base moved to pinned distroless `cc-debian13:nonroot`
(Debian 13.8) after image scanning found two fixed HIGH CVEs in the previous Debian 12 base. Both final images now
report **0 critical/high**, 26 medium, 12 low and 3 unknown base-package findings. Debian’s tracker marks the
remaining advisories as open / minor or postponed with no fixed trixie package. The shipped binary dynamically
references `libgcc_s` and glibc but not `libstdc++`, `libgomp` or OpenSSL, so the unused base-package paths are not
reachable through the CLI.

Each image run publishes a CycloneDX SBOM and a Trivy report; `artifacts/sbom/` and `artifacts/security/` contain
the schema-validated public evidence. GitHub build-provenance attestations are generated and verified against the
archive digests. **Keyless archive signatures were executed and independently verified**; the bundles are in
`artifacts/signatures/` and attached to the GitHub release. There is **no Docker image signature** because no image
was pushed, so no registry digest exists. The bundled SQLite was updated to **3.54.1** to fix
`RUSTSEC-2026-0459`; `cargo audit` reports 0 vulnerabilities and one informational unmaintained `chrono` warning.
Docker is still not installed on the development Mac. The npm package
[`@hamzakhan2006/argusos@0.2.0`](https://www.npmjs.com/package/@hamzakhan2006/argusos) and the Docker Hub image
[`hamza27khan/argusos:0.2.0`](https://hub.docker.com/r/hamza27khan/argusos) are publicly published. The registry
images and multi-arch manifest have verified keyless Cosign signatures. The first `0.2.0` npm publication used the
owner’s 2FA-authenticated session; the subsequent `0.2.1` packaging patch was published through GitHub Actions
OIDC, validated the trusted publisher, and carries verified SLSA provenance. See
`docs/reports/ARGUSOS_FINAL_HARDENING_AND_DISTRIBUTION_CLOSURE_REPORT.md`.

## Reporting a vulnerability

Do not open a public issue. Use GitHub's private vulnerability reporting
(**Security → Advisories → Report a vulnerability**) once it is enabled on the public repository. If private reporting
is not yet available, contact the repository owner privately through GitHub and ask for a private channel. Include
reproduction steps and the affected version. Acknowledge target: 72 hours.

## Operational guidance

1. Approve the narrowest folders that make sense; never `$HOME`.
2. Keep routing at *local-only* unless you intend to send context to a vendor.
3. Review Activity after delegating work; approvals and denials are recorded.
4. Treat every model output as a draft, not a fact.
