#!/usr/bin/env bash
# Full local gate: formatting, lints, tests, frontend checks.
# Deliberately uses two build jobs so a laptop stays usable.
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

echo "== cargo fmt --check =="
cargo fmt --all -- --check

echo "== cargo clippy (workspace, all targets) =="
cargo clippy --workspace --all-targets -- -D warnings

echo "== cargo test (engine crates) =="
cargo test \
  -p argus-storage \
  -p argus-security \
  -p argus-providers \
  -p argus-indexer \
  -p argus-runtime

echo "== npm launcher =="
node --test "$ROOT"/packages/npm/argusos/test/*.test.js

echo "== frontend =="
cd apps/desktop
if [ ! -d node_modules ]; then
  npm install --no-audit --no-fund
fi
npm run typecheck
npm test
npm run build

echo
echo "All checks passed."
