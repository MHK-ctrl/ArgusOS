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
    name: Rust engine (macOS arm64)
    runs-on: macos-14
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

## Notes

- The Tauri crate is **not** built in CI because WebKitGTK/WebKit bindings make macOS+Linux matrices heavy; the
  engine crates are platform-independent and are tested on both. A desktop build job will be added when Linux
  packaging lands.
- `cargo audit` is wired through `rustsec/audit-check`; failures open/annotate a security finding rather than
  silently passing.
- No secrets are required. No model is downloaded. Caches are keyed by lockfiles.
