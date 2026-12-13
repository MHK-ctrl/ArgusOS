# ArgusOS v0.3 — test evidence

Date: 2026-12-13. All commands below were run locally unless explicitly marked **not executed**. Docker is not
installed, so no container claim is made.

## Environment

```text
macOS 27.2.1, arm64, 19.3 GB physical memory
rustc 1.100.1 (20ddd0171 2026-11-25)
cargo 1.100.1 (3acc79c0c 2026-11-05)
node v26.0.0
npm 11.12.1
docker: command not found
podman/colima/buildah/nerdctl/finch/Apple container: not installed
```

Git baseline remains `86d21c02dc0efdf79876100f205b2ff669e46c2b`; the v0.2 changes were preserved. No commit, tag or
push was made.

## 1. Repository gate

```bash
./scripts/check.sh
```

Result: **exit 0**, `All checks passed.` The gate ran:

```text
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p argus-storage -p argus-security -p argus-providers -p argus-indexer -p argus-runtime
node --test packages/npm/argusos/test/*.test.js
cd apps/desktop && npm run typecheck && npm test && npm run build
```

Rust test totals (exact `test result` lines):

| Crate | Passed | Failed |
|---|---:|---:|
| `argus-indexer` | 18 | 0 |
| `argus-providers` (unit) | 12 | 0 |
| `argus-providers` (`http_fixture` integration) | 7 | 0 |
| `argus-runtime` | 25 | 0 |
| `argus-security` | 21 | 0 |
| `argus-storage` | 12 | 0 |
| **Total** | **95** | **0** |

Doc-tests: 0. Frontend: **7/7 Vitest tests pass**, `tsc --noEmit` clean, Vite build succeeds
(`index-fStV99yf.js` 328.58 kB / 98.97 kB gzip; CSS 25.20 kB / 5.15 kB gzip).

## 2. npm launcher tests

```bash
node --test packages/npm/argusos/test/*.test.js
```

Result: **9/9 pass, 0 fail** (about 0.8 s):

```text
✔ forwards arguments literally without a shell
✔ forwards stdin to the native process
✔ returns the native exit code
✔ fails clearly when the packaged binary is missing
✔ forwards SIGTERM to the native process and exits with its code
✔ resolves the darwin-arm64 binary inside the package
✔ rejects platforms without a verified binary
✔ only advertises the tested platform
✔ package root is absolute and stable
```

The args test includes spaces, double/single quotes, `$HOME`, a semicolon and Unicode. The signal test sends SIGTERM
to the launcher and verifies the fake native process receives it and its exit code is propagated.

## 3. npm build and tarball

```bash
./scripts/build-npm-package.sh
```

Result: **exit 0**, warm run **2 s** (release binary already built). The script:

1. built `argus-cli` in release mode with `--locked`;
2. verified `Mach-O 64-bit executable arm64`;
3. staged the 3,846,080-byte binary (0755) and Apache-2.0 license;
4. ran the 9 launcher tests;
5. scanned package text for credential patterns (`ok: no credential patterns`);
6. ran `npm pack --dry-run` and built the tarball;
7. verified required files, executable mode and forbidden paths.

`npm pack --dry-run`:

```text
name: @hamzakhan2006/argusos
version: 0.2.0
filename: hamzakhan2006-argusos-0.2.0.tgz
package size: 2.0 MB
unpacked size: 3.9 MB
total files: 6
```

Actual artifact:

```text
~/Hamza/FREEBUFF_WORKSPACE/ArgusOS/dist/npm/hamzakhan2006-argusos-0.2.0.tgz
1,993,751 bytes (1.9 MiB)
sha256 0008059301337d4f5979d287fb34bdf9c83a50aa76b2e4de349fbfe40ef55597
sha512 42e76a648cc150b14ac16657077200b653eaf40b7ace6557994967e5efddfe8e3c0d1b1352e8160254629cd30f5ccda646041f546984b9ccf222e55bcd841501
```

Tarball contents (no source, tests, target, node_modules, databases or secrets):

```text
-rwxr-xr-x  package/vendor/darwin-arm64/argus
-rw-r--r--  package/LICENSE
-rw-r--r--  package/bin/argus.js
-rw-r--r--  package/lib/launcher.js
-rw-r--r--  package/package.json
-rw-r--r--  package/README.md
```

## 4. Isolated npm installation

```bash
./scripts/test-npm-package.sh
```

Result: **11/11 checks, exit 0, 2 s**. It installed the tarball with `npm install --global --prefix <mktemp>` from
outside the repository and used an isolated `ARGUS_HOME`:

```text
added 1 package in 157ms
ok  1  npm installed an executable argus bin
ok  2  installed argus is discoverable on PATH
ok  3  argus --help
ok  4  argus version -> argus 0.2.0
ok  5  argus --version -> argus 0.2.0
ok  6  argus status (isolated data directory, schema v2)
ok  7  argus doctor (no failing checks)
ok  8  folder path with spaces + index + query with spaces
ok  9  SQLite data persisted across separate CLI invocations
ok 10  native CLI error exit code propagated (2)
ok 11  npm metadata reports the installed package
PASS: 11 npm installation checks
```

Measured package/data footprint:

| Metric | Result |
|---|---|
| Installed package size | **3.7 MiB**, 6 files |
| Fresh `ARGUS_HOME` after `status` | **188 KiB** (`argus.sqlite3` 188,416 bytes + `config.json` 432 bytes, mode 0600) |
| After indexing a one-file corpus | **188 KiB** |
| `argus version` via Node launcher | **0.060 s avg** over 5 runs |
| Tarball build (warm) | 2 s |
| Install + 11-check test | 2 s |

The isolated prefix test prepends its temporary `bin` to `PATH`. A normal global install would use npm's default
prefix `/opt/homebrew`, whose `bin` is already on this machine's `PATH`; no global install was performed.

The 60 ms includes Node startup and is not comparable to the direct native binary.

## 5. Platform declaration

`package.json` has `os: ["darwin"]`, `cpu: ["arm64"]`. Npm's installed `npm-install-checks` implementation was
exercised with explicit environments:

```text
darwin-arm64: allowed by npm platform check
linux-x64:    EBADPLATFORM (Unsupported platform)
linux-arm64:  EBADPLATFORM (Unsupported platform)
darwin-x64:   EBADPLATFORM (Unsupported platform)
```

This verifies the manifest against npm's own check. An actual npm install on a Linux host was **not** possible.
The launcher's unsupported-platform path is covered by the unit tests, which reject `linux-x64` and `darwin-x64`.

## 6. Docker

```bash
docker version
# zsh: command not found: docker

./scripts/build-docker-image.sh
# SKIP: Docker is not installed; the image was not built.
# exit 2

./packaging/docker/test-image.sh
# SKIP: Docker is not installed; image runtime was not verified.
# exit 2
```

**Not executed:** image build, image size, compressed size, startup time, non-root runtime, read-only root, volume
persistence, WAL on a named volume, `/workspace` mount, search in the image, network isolation, capability drop,
`no-new-privileges`, clean shutdown. The 14 checks in `test-image.sh` remain unverified.

Static checks that did run:

- Compose YAML parsed with Python `yaml.safe_load`: one service; `user: 65532:65532`,
  `network_mode: none`, `read_only: true`, `cap_drop: [ALL]`, `no-new-privileges:true`.
- Base tags/digests confirmed read-only against Docker Hub and GCR metadata.
- Workspace graph experiment on macOS: removing the desktop member and running
  `cargo build --release -p argus-cli` succeeded; no Tauri artifacts were compiled. This does not verify Linux
  linkage.
- macOS binary linkage (`otool -L`): only `libiconv` and `libSystem`; Linux linkage remains unverified.

## 7. Hygiene

- No npm publish, Docker push, Docker Hub repository creation or registry login.
- No credential/token contents read or displayed.
- No model downloaded or run; no Ollama/OpenCode integration.
- No commit, tag, push or deploy.
- `git diff --check` and final diff/status are recorded in the implementation report.
- `docs/reports` and the Freebuff UI source remain untouched (Freebuff pre-existing dirty state unchanged).

## Summary

| Area | Result |
|---|---|
| Rust/frontend gate | **pass** (95 + 7) |
| npm launcher | **pass** (9) |
| npm tarball | **built**, 6 files, 1.9 MiB |
| npm install/run outside repo | **pass** (11) |
| Linux npm package | not built |
| Docker image | **not built** (Docker absent) |
| Docker runtime/security checks | **not executed** |
| Publicly published artifacts | **none** |
