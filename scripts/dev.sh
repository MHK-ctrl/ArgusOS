#!/usr/bin/env bash
# Start the desktop app in development mode, with preflight checks.
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

command -v node >/dev/null || { echo "node 20+ is required"; exit 1; }
command -v cargo >/dev/null || {
  echo "Rust is required. Install user-local: https://rustup.rs"
  exit 1
}

cd "$ROOT/apps/desktop"
if [ ! -d node_modules ]; then
  echo "Installing frontend dependencies (first run)…"
  npm install --no-audit --no-fund
fi

echo "Starting ArgusOS (Vite on :1420 + native window)…"
exec npm run tauri dev
