#!/usr/bin/env bash
# Build the native ArgusOS CLI and stage it into the npm package.
# Safe to re-run; it only replaces generated files inside the package and dist/npm.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PKG="$ROOT/packages/npm/argusos"
OUT_DIR="${ARGUS_NPM_OUT_DIR:-$ROOT/dist/npm}"
BIN="$ROOT/target/release/argus"
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"

fail() { printf 'error: %s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || fail "required command not found: $1"; }

need cargo
need npm
need node
need file
need tar

[ "$(uname -s)" = "Darwin" ] || fail "this package currently supports macOS only (found $(uname -s))"
[ "$(uname -m)" = "arm64" ] || fail "this package currently supports Apple Silicon arm64 only (found $(uname -m))"
[ -f "$PKG/package.json" ] || fail "missing package manifest: $PKG/package.json"

printf '== build release CLI ==\n'
cargo build --release -p argus-cli --locked

[ -x "$BIN" ] || fail "release binary is missing or not executable: $BIN"
file "$BIN" | grep -q 'Mach-O 64-bit executable arm64' \
  || fail "release binary is not a Mach-O arm64 executable: $BIN"

printf '== stage native binary ==\n'
mkdir -p "$PKG/vendor/darwin-arm64"
install -m 0755 "$BIN" "$PKG/vendor/darwin-arm64/argus"
install -m 0644 "$ROOT/LICENSE" "$PKG/LICENSE"
ls -lh "$PKG/vendor/darwin-arm64/argus"

printf '== package tests ==\n'
(cd "$PKG" && npm test)

printf '== scan package text for credentials ==\n'
if grep -RInE '(_authToken|BEGIN [A-Z ]*PRIVATE KEY|sk-[A-Za-z0-9]{10,}|ghp_[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16})' \
  "$PKG" --exclude='argus' --exclude-dir=vendor >/dev/null; then
  fail "package text contains a credential-looking value; refusing to pack"
fi
printf 'ok: no credential patterns in package text\n'

printf '== pack dry run ==\n'
mkdir -p "$OUT_DIR"
(cd "$PKG" && npm pack --dry-run)

printf '== build tarball ==\n'
TARBALL_NAME="$(cd "$PKG" && npm pack --pack-destination "$OUT_DIR" --json \
  | node -e 'let s="";process.stdin.on("data",d=>s+=d).on("end",()=>{const x=JSON.parse(s);process.stdout.write(x[0].filename)})')"
TARBALL="$OUT_DIR/$TARBALL_NAME"
[ -f "$TARBALL" ] || fail "npm pack did not produce a tarball"

printf '== inspect tarball ==\n'
CONTENTS="$(tar -tzf "$TARBALL")"
printf '%s\n' "$CONTENTS"
printf '%s\n' "$CONTENTS" | grep -qx 'package/vendor/darwin-arm64/argus' \
  || fail "tarball is missing the native binary"
printf '%s\n' "$CONTENTS" | grep -qx 'package/bin/argus.js' \
  || fail "tarball is missing the launcher"
printf '%s\n' "$CONTENTS" | grep -qx 'package/LICENSE' \
  || fail "tarball is missing LICENSE"
if printf '%s\n' "$CONTENTS" | grep -Eq '(^|/)(target|node_modules|\.git|\.env)(/|$)'; then
  fail "tarball contains a forbidden build/secret path"
fi
tar -tvzf "$TARBALL" | grep -E '^-rwx.*package/vendor/darwin-arm64/argus$' >/dev/null \
  || fail "native binary is not executable inside the tarball"

printf '\n== artifact ==\n'
ls -lh "$TARBALL"
printf 'tarball: %s\n' "$TARBALL"
printf 'next: ./scripts/test-npm-package.sh %q\n' "$TARBALL"
