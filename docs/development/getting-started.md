# Getting started (development)

## 1. Prerequisites

```bash
node --version      # 20+
npm --version
rustc --version     # stable; install via https://rustup.rs if missing
cargo --version
xcode-select -p     # macOS only, for the linker
```

Rust is installed **user-local** by rustup (`~/.cargo/bin`). If `cargo` is not on your PATH:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

No Docker, VM, database server or model download is needed.

## 2. Install and run

```bash
git clone <repo> ArgusOS && cd ArgusOS
cd apps/desktop
npm install
npm run tauri dev
```

The Tauri dev command starts Vite on port 1420 and opens a native window. First compile takes a few minutes; later
builds are incremental. For a lighter loop on UI only:

```bash
npm run dev        # http://localhost:1420 — read-only browser preview (fixture data)
```

## 3. Build

```bash
cd apps/desktop
npm run tauri build            # signed-by-you app + dmg (macOS)
npx tauri build --no-bundle    # just the binary, useful for benchmarks
```

CLI:

```bash
cargo build --release -p argus-cli     # target/release/argus (~3.7 MB)
```

## 4. Test

```bash
./scripts/check.sh                                  # everything
cargo test -p argus-storage -p argus-security \
           -p argus-providers -p argus-indexer -p argus-runtime
node --test packages/npm/argusos/test/*.test.js    # npm launcher
cd apps/desktop && npm run typecheck && npm test
```

The Tauri crate is excluded from the default test command because it needs platform WebView libraries; it is still
type-checked by the build.

## 4a. Distribution packaging

```bash
./scripts/build-npm-package.sh     # stages the real darwin-arm64 binary + tarball in dist/npm
./scripts/test-npm-package.sh      # isolated global-prefix install and CLI smoke tests

./scripts/build-docker-image.sh    # requires Docker; not available in this environment
./packaging/docker/test-image.sh   # 21 container checks, isolated volume
```

The npm tarball is built and tested locally but **not published**. The Docker image is not built or tested because
Docker is absent; the pinned multi-arch CI workflow is prepared but not executed. See `packaging/docker/README.md`,
`docs/reports/ARGUSOS_V04_*.md` and `docs/deployment/DOCKER_BUILD_AND_PUBLICATION_RUNBOOK.md`.

## 5. Data directory

| Platform | Path |
|---|---|
| macOS | `~/Library/Application Support/ArgusOS/` |
| Linux | `~/.local/share/argusos/` (or `$XDG_DATA_HOME/argusos`) |
| Override | `ARGUS_HOME=/some/dir` |

Contents: `config.json` (0600), `argus.sqlite3` (+ WAL), and `secrets/` on Linux. Delete the directory to reset;
there is no hidden state elsewhere.

## 6. Icons

Committed under `apps/desktop/src-tauri/icons/`. Regenerate after editing `icons/source.svg`:

```bash
cd apps/desktop && npx tauri icon src-tauri/icons/source.svg
```

## 7. Troubleshooting

| Symptom | Cause / fix |
|---|---|
| `cargo: command not found` | `export PATH="$HOME/.cargo/bin:$PATH"` |
| Port 1420 already in use | stop the other Vite instance (`lsof -i :1420`) |
| Window opens but screen is blank | `npm run build` first; check the Tauri console for asset path errors |
| `failed to load manifest` for a crate | you are running cargo outside the workspace root |
| Search returns nothing | no folder approved, or the folder was never indexed — check Neural Search |
| Chat says no provider | add one in Models; the mock provider is always present for diagnostics |
| macOS blocks the app on first launch | unsigned dev build; use right-click → Open, or run via `tauri dev` |
| Cloud provider refused | routing is `local-only`; change it in Models *deliberately* |

## 8. Where to start reading

1. `ARCHITECTURE.md`
2. `crates/argus-runtime/src/service.rs` (the service surface)
3. `crates/argus-security/src/paths.rs` and `broker.rs` (the security core)
4. `apps/desktop/src/lib/api.ts` (the IPC boundary)
