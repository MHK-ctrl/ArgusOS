#!/usr/bin/env bash
# Install the built npm tarball into an isolated prefix and exercise the real CLI.
# Never touches the user's global npm prefix or real ARGUS_HOME.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARBALL="${1:-}"
PREFIX="$(mktemp -d "${TMPDIR:-/tmp}/argus-npm-test.XXXXXX")"
DATA_DIR="$PREFIX/data"
DOCS="$PREFIX/docs with spaces"
OUTSIDE="$PREFIX/outside"
PASS=0

fail() { printf 'FAIL: %s\n' "$*" >&2; exit 1; }
ok() { PASS=$((PASS + 1)); printf 'ok %2d  %s\n' "$PASS" "$*"; }
cleanup() { rm -rf "$PREFIX"; }
trap cleanup EXIT

need() { command -v "$1" >/dev/null 2>&1 || fail "required command not found: $1"; }
need node
need npm
need tar

if [ -z "$TARBALL" ]; then
  TARBALL="$(find "$ROOT/dist/npm" -maxdepth 1 -type f -name "*.tgz" -print 2>/dev/null | sort | tail -1)"
fi
[ -n "$TARBALL" ] && [ -f "$TARBALL" ] || fail "no tarball found; run ./scripts/build-npm-package.sh first"
case "$TARBALL" in
  /*) ;;
  *) TARBALL="$PWD/$TARBALL" ;;
esac

printf '== install tarball into isolated prefix ==\n'
printf 'tarball: %s\n' "$TARBALL"
printf 'prefix:  %s\n' "$PREFIX"
npm install --global --offline --no-audit --no-fund --ignore-scripts \
  --prefix "$PREFIX" "$TARBALL"
[ -x "$PREFIX/bin/argus" ] || fail "npm did not create an executable prefix/bin/argus"
ok "npm installed an executable argus bin"

export PATH="$PREFIX/bin:$PATH"
command -v argus >/dev/null || fail "argus is not on PATH"
ok "installed argus is discoverable on PATH"

mkdir -p "$OUTSIDE" "$DOCS"
printf '# Launch budget\n\nThe launch budget for the local agent is 250 MB and indexing must stay under one second.\n' \
  > "$DOCS/launch.md"
cd "$OUTSIDE"

OUT="$(argus --help)"
printf '%s\n' "$OUT" | grep -q 'Local-first AI workspace' || fail "argus --help did not print the CLI help"
ok "argus --help"

OUT="$(argus version)"
[ "$OUT" = "argus 0.2.0" ] || fail "argus version returned: $OUT"
ok "argus version -> $OUT"

OUT="$(argus --version)"
[ "$OUT" = "argus 0.2.0" ] || fail "argus --version returned: $OUT"
ok "argus --version -> $OUT"

OUT="$(ARGUS_HOME="$DATA_DIR" argus status)"
printf '%s\n' "$OUT" | grep -q 'ArgusOS 0.2.0' || fail "status did not report 0.2.0"
printf '%s\n' "$OUT" | grep -q 'schema v2' || fail "status did not report schema v2"
printf '%s\n' "$OUT" | grep -q "$DATA_DIR" || fail "status did not use the isolated ARGUS_HOME"
ok "argus status (isolated data directory, schema v2)"

OUT="$(ARGUS_HOME="$DATA_DIR" argus doctor)"
printf '%s\n' "$OUT" | grep -q 'data directory' || fail "doctor did not check the data directory"
printf '%s\n' "$OUT" | grep -q 'database' || fail "doctor did not check the database"
printf '%s\n' "$OUT" | grep -q 'FAIL' && fail "doctor reported a failing check"
ok "argus doctor (no failing checks)"

ARGUS_HOME="$DATA_DIR" argus folders add "$DOCS" --label "npm test" >/dev/null
ARGUS_HOME="$DATA_DIR" argus index >/dev/null
OUT="$(ARGUS_HOME="$DATA_DIR" argus search 'launch budget')"
printf '%s\n' "$OUT" | grep -q 'launch.md' || fail "search did not find the indexed document"
ok "folder path with spaces + index + query with spaces"

OUT="$(ARGUS_HOME="$DATA_DIR" argus status)"
printf '%s\n' "$OUT" | grep -q 'documents   1' || fail "database did not persist one document"
ok "SQLite data persisted across separate CLI invocations"

set +e
ARGUS_HOME="$DATA_DIR" argus definitely-not-a-command >/dev/null 2>&1
CODE=$?
set -e
[ "$CODE" -ne 0 ] || fail "invalid command unexpectedly exited 0"
ok "native CLI error exit code propagated ($CODE)"

npm ls --global --prefix "$PREFIX" --depth=0 @hamzakhan2006/argusos >/dev/null
ok "npm metadata reports the installed package"

printf '\nPASS: %d npm installation checks\n' "$PASS"
