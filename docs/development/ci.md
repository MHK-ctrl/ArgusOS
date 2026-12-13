# Continuous integration

ArgusOS must build and pass tests without a GPU, a model download, Docker or a VM.

```yaml
name: CI

on:
  push:
    branches: [main]
  pull_request:

permissions:
  contents: read

jobs:
  rust-engine:
    name: Rust engine (macOS)
    runs-on: macos-latest
    permissions:
      contents: read
      checks: write   # audit-check creates a check run
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
      - uses: Swatinem/rust-cache@v2
        with:
          workspaces: ". -> target"
      - name: Format
        run: cargo fmt --all -- --check
      - name: Clippy
        run: cargo clippy --workspace --all-targets -- -D warnings
      - name: Test engine crates
        env:
          CARGO_BUILD_JOBS: 2
        run: |
          cargo test \
            -p argus-storage \
            -p argus-security \
            -p argus-providers \
            -p argus-indexer \
            -p argus-runtime
      - name: Audit dependencies
        uses: rustsec/audit-check@v2
        with:
          token: ${{ secrets.GITHUB_TOKEN }}

  frontend:
    name: Frontend (typecheck, test, build)
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with:
          node-version: 22
          cache: npm
          cache-dependency-path: apps/desktop/package-lock.json
      - run: npm ci
        working-directory: apps/desktop
      - run: npm run typecheck
        working-directory: apps/desktop
      - run: npm test
        working-directory: apps/desktop
      - run: npm run build
        working-directory: apps/desktop
      - name: Test npm package launcher
        run: node --test packages/npm/argusos/test/*.test.js
      - name: Audit dependencies (high severity)
        run: npm audit --audit-level=high
        working-directory: apps/desktop

  linux-engine:
    name: Rust engine (Linux)
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
      - name: Test engine crates on Linux
        run: |
          cargo test \
            -p argus-storage \
            -p argus-security \
            -p argus-providers \
            -p argus-indexer \
            -p argus-runtime
```

## Docker validation

`.github/workflows/docker-validation.yml` is a separate, pinned workflow. It builds `linux/amd64` and `linux/arm64`
on native GitHub runners, runs the 21-check image test, and uploads per-architecture image archives and metadata.
It has no registry credentials, does not log in, push or publish, and does not use `pull_request_target`.

The workflow **executed successfully** on commit `060099b…`: native AMD64 and ARM64 builds each passed 21/21
runtime checks, and the security audit reported 0 vulnerabilities. The arm64 runner label is available; if it is
not in a future repository, use an explicitly labelled emulation fallback. See `packaging/docker/README.md` and
`.github/workflows/docker-validation.yml`.

## Notes

- The Tauri crate is **not** built in CI because WebKitGTK/WebKit bindings make macOS+Linux matrices heavy; the
  engine crates are platform-independent and are tested on both. A desktop build job will be added when Linux
  packaging lands.
- `cargo audit` is wired through `rustsec/audit-check`; failures open/annotate a security finding rather than
  silently passing.
- No secrets are required. No model is downloaded. Caches are keyed by lockfiles.
