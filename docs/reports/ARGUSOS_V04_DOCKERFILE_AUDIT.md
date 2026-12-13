# ArgusOS v0.4 — Dockerfile and runtime audit

Date: 2026-12-13. Scope: the headless `argus-cli` image only. Docker is unavailable locally, so this is a static and
base-image content audit; no Linux binary was produced and no container was run.

## Target and dependency graph

| Item | Finding |
|---|---|
| CLI package | `argus-cli` |
| Binary | `argus` from `crates/argus-cli/src/main.rs` |
| Version | `0.2.0` |
| Desktop member | `apps/desktop/src-tauri` |
| Runtime base | `gcr.io/distroless/cc-debian12:nonroot` (unchanged) |
| Builder | `rust:1.100.1-bookworm` |

`cargo tree -p argus-cli --target aarch64-unknown-linux-gnu` resolves the CLI graph successfully without a Linux
standard library build. Relevant findings:

- **No OpenSSL / native-tls.** `reqwest` uses `rustls`, `hyper-rustls`, `rustls`, `ring`, `rustls-pki-types` and
  `webpki-roots`.
- **SQLite is bundled** through `rusqlite` → `libsqlite3-sys` → `cc`; no runtime `libsqlite3.so` package is needed.
- `libc` is used for Unix path/FD checks.
- `ring` compiles its own C/assembly support; remaining dynamic dependencies are the normal glibc/libgcc set.
- `cargo tree` is dependency metadata, not proof of Linux linkage (`ldd`/`readelf` could not run without a Linux
  binary).

## Workspace preparation

The build stage copies only `Cargo.toml`, `Cargo.lock`, `crates/` and the license. It removes the desktop workspace
member **inside the build layer**:

```dockerfile
RUN grep -q 'apps/desktop/src-tauri' Cargo.toml \
    && sed -i '/apps\/desktop\/src-tauri/d' Cargo.toml \
    && ! grep -q 'apps/desktop/src-tauri' Cargo.toml \
    && cargo build --release -p argus-cli \
    && test -x target/release/argus \
    && test "$(head -c 4 target/release/argus | od -An -t x1 | tr -d ' \n')" = "7f454c46"
```

Findings:

- The repository manifest is **not** modified; the edit exists only in the image build layer.
- The `grep` pre/post-check makes a silent manifest drift fail the build.
- The ELF-header check (`7f454c46`) prevents a macOS/Mach-O or mis-targeted binary from entering the runtime stage
  without relying on an extra `file` package.
- `cargo build` is intentionally **not `--locked`**. Removing the desktop member makes the committed lockfile
  contain desktop-only packages; Cargo prunes those entries in the throwaway layer. Retained versions come from
  the committed lockfile. A future reproducibility improvement is a dedicated CLI-only manifest/lockfile or a
  generated, verified lock inside CI.
- No Tauri source is copied. A local macOS graph experiment with the desktop member removed built `argus-cli`
  successfully and produced no Tauri artifacts; it does not verify Linux linkage.
- The build stage has network access for crates and uses two jobs by default. No secrets are injected.
- `.dockerignore` excludes `.git`, `target`, `dist`, `node_modules`, `apps/desktop`, `packages`, `docs`, tests,
  scripts, env/key/database files and archives; only Cargo manifests, crates and `LICENSE` are copied.

## Runtime base contents

The pinned Distroless `cc-debian12:nonroot` **arm64 and amd64 layer sets** were downloaded read-only from GCR and
inspected (18 layers each, about 8.6 MiB compressed for arm64). Findings for both architectures:

| Requirement | Evidence |
|---|---|
| glibc | `lib/<arch>-linux-gnu/libc.so.6`, `ld-linux-*.so` |
| libgcc | `lib/<arch>-linux-gnu/libgcc_s.so.1` |
| C++ runtime | `usr/lib/<arch>-linux-gnu/libstdc++.so.6` |
| CA certificates | `/etc/ssl/certs/ca-certificates.crt` (224,449 bytes) |
| Non-root account | `/etc/passwd`: `nonroot:x:65532:65532` |
| Shell | **no `/bin/sh` or `/bin/bash`** |
| Package manager / Node / Rust | absent from the runtime base |
| Uncompressed base files | ~32.7 MiB (arm64) |

This is **base content evidence**, not a container runtime test. It supports compatibility with a Rust binary that
needs glibc/libgcc and CA roots; it does not prove the final ArgusOS binary loads.

## Dockerfile findings and fixes

| ID | Finding | Severity | Action |
|---|---|---|---|
| D-01 | No local Docker runtime; image cannot be built or run | Release blocker | CI workflow prepared; local status remains unverified |
| D-02 | Desktop-member removal was a single unguarded `sed` | Medium (maintenance) | Added pre/post `grep` and ELF verification |
| D-03 | `/data` inherited default directory mode | Low | Set `chmod 0700` on the build-stage data directory |
| D-04 | Build output lacked machine-readable image metadata | Low | Build script now prints image ID, platform, size and duration |
| D-05 | No command in image to inspect UID | Test limitation | Config user is checked; process UID cannot be observed without adding a shell/tool |
| D-06 | Build lockfile is pruned without `--locked` | Low/medium reproducibility | Documented; dedicated CLI lockfile is a future improvement |
| D-07 | No SBOM, scan, signature or provenance | Supply-chain blocker | Documented in readiness report/runbook; not claimed |
| D-08 | Native arm64 CI runner availability is an environment assumption | CI risk | Workflow uses `ubuntu-24.04-arm`; emulation fallback must be labelled |

No runtime base replacement was made. The Distroless image is the smallest maintainable base that provides the
required glibc/libgcc/CA content without adding a shell or package manager.

## Data directory and persistence

- `/data` is created in the build stage with UID/GID **65532** and mode **0700**, then copied into the runtime.
- `ARGUS_HOME=/data` and `HOME=/data` are set; the CLI's real environment override was exercised locally.
- A fresh named volume should inherit the image directory's owner/mode. A bind-mounted `/data` must be writable by
  UID 65532; the image does not chown host paths and never runs as root at runtime.
- SQLite WAL mode and schema migration are not verified in a container. The test suite now copies `/data` from a
  stopped container and checks `PRAGMA journal_mode=wal` and `user_version=2` when Docker is available.
- The native CLI creates `argus.sqlite3` and `config.json` under `ARGUS_HOME`; a fresh directory was 188 KiB after
  `status` in v0.3 measurements.

## Entrypoint, signals and filesystem

- Direct `ENTRYPOINT ["/usr/local/bin/argus"]`; default `CMD ["--help"]`.
- No server, daemon, healthcheck or long-lived PID 1 behaviour. A one-shot CLI exits with its own code.
- Signal handling is the native CLI's default; there is no supervisor to forward signals.
- All documented/tested commands use `--read-only`, a 16 MiB `noexec,nosuid` `/tmp` tmpfs, and `/data` as the only
  writable persistent path.
- Application code contains no direct `/tmp` writes (test fixtures only). SQLite may use `/tmp` for transient
  storage; documented runs provide it.
- `/workspace` is a neutral read-only document mount point, not an approved root by itself.

## Compatibility conclusion

Static evidence supports compatibility: the builder matches the Distroless glibc generation, SQLite is bundled, TLS
uses rustls/webpki roots, and CA certificates are present. **The final binary's Linux linkage and runtime behavior
remain unverified** until an image is built and the 21-check suite passes.

**Audit verdict: no kernel/runtime blocker identified in the design; D-01 remains the release blocker.**
