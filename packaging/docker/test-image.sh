#!/usr/bin/env bash
# Exercise the locally built ArgusOS CLI image. Requires a working Docker daemon.
#
# A missing Docker runtime is a SKIP (exit 2), never a pass. A missing image is a
# failure. The script uses isolated resources and removes only what it created.
set -euo pipefail

IMAGE="${ARGUS_IMAGE:-argusos:0.2.0}"
EXPECT_PLATFORM="${ARGUS_EXPECT_PLATFORM:-}"
SUFFIX="${GITHUB_RUN_ID:-local}-$(date +%s)-$$"
VOLUME="argusos-test-${SUFFIX}"
CONTAINER_NAME="argusos-test-db-${SUFFIX}"
CONTAINER=""
CORPUS="$(mktemp -d "${TMPDIR:-/tmp}/argus-docker-corpus.XXXXXX")"
UNAPPROVED="$(mktemp -d "${TMPDIR:-/tmp}/argus-docker-unapproved.XXXXXX")"
DB_DIR="$(mktemp -d "${TMPDIR:-/tmp}/argus-docker-db.XXXXXX")"
CREATED_VOLUME=0
PASS=0

fail() { printf 'FAIL: %s\n' "$*" >&2; exit 1; }
ok() { PASS=$((PASS + 1)); printf 'ok %2d  %s\n' "$PASS" "$*"; }

cleanup() {
  if [ -n "${CONTAINER:-}" ]; then
    docker rm -f "$CONTAINER" >/dev/null 2>&1 || true
  fi
  if [ "$CREATED_VOLUME" = "1" ]; then
    docker volume rm "$VOLUME" >/dev/null 2>&1 || true
  fi
  rm -rf "$CORPUS" "$UNAPPROVED" "$DB_DIR"
}
trap cleanup EXIT INT TERM

if ! command -v docker >/dev/null 2>&1; then
  printf 'SKIP: Docker is not installed; image runtime was not verified.\n' >&2
  exit 2
fi
if ! docker info >/dev/null 2>&1; then
  printf 'SKIP: Docker daemon is unavailable; image runtime was not verified.\n' >&2
  exit 2
fi
if ! docker image inspect "$IMAGE" >/dev/null 2>&1; then
  fail "image '$IMAGE' not found; run ./scripts/build-docker-image.sh first"
fi
if ! command -v python3 >/dev/null 2>&1; then
  fail "python3 is required to inspect the SQLite journal mode and schema"
fi

# Refuse to reuse resources whose ownership we did not establish.
if docker volume inspect "$VOLUME" >/dev/null 2>&1; then
  fail "test volume already exists; refusing to reuse it: $VOLUME"
fi
if docker container inspect "$CONTAINER_NAME" >/dev/null 2>&1; then
  fail "test container already exists; refusing to reuse it: $CONTAINER_NAME"
fi

printf '# Launch budget\n\nThe launch budget for the local agent is 250 MB and container search must stay local.\n' \
  > "$CORPUS/launch.md"
printf 'unapproved document that must stay unreadable\n' > "$UNAPPROVED/secret.md"
# The container runs as UID 65532; mktemp directories are host-user-only by default.
# Make the read-only test mounts traversable so the application policy, not host
# permission denial, is what the broker test exercises.
chmod 0755 "$CORPUS" "$UNAPPROVED"
chmod 0644 "$CORPUS/launch.md" "$UNAPPROVED/secret.md"

docker volume create --label "com.argusos.test=1" "$VOLUME" >/dev/null
CREATED_VOLUME=1

RUN=(
  docker run --rm
  --network none
  --read-only
  --cap-drop=ALL
  --security-opt=no-new-privileges
  --pids-limit=64
  --memory=512m
  --cpus=1
  --tmpfs
  '/tmp:rw,noexec,nosuid,size=16m'
  -e ARGUS_HOME=/data
  -v "$VOLUME:/data"
  -v "$CORPUS:/workspace:ro"
  -v "$UNAPPROVED:/unapproved:ro"
  "$IMAGE"
)

IMAGE_ID="$(docker image inspect "$IMAGE" --format '{{.Id}}')"
IMAGE_SIZE="$(docker image inspect "$IMAGE" --format '{{.Size}}')"
PLATFORM_CFG="$(docker image inspect "$IMAGE" --format '{{.Os}}/{{.Architecture}}')"
printf 'image:    %s\n' "$IMAGE"
printf 'image id: %s\n' "$IMAGE_ID"
printf 'size:     %s bytes\n' "$IMAGE_SIZE"
printf 'platform: %s\n' "$PLATFORM_CFG"
printf 'volume:   %s\n' "$VOLUME"

# ---------------------------------------------------------------- image metadata

USER_CFG="$(docker image inspect "$IMAGE" --format '{{.Config.User}}')"
[ "$USER_CFG" = "65532:65532" ] || fail "image user is '$USER_CFG', expected 65532:65532"
ok "image is configured for non-root UID/GID 65532:65532"

ENTRYPOINT_CFG="$(docker image inspect "$IMAGE" --format '{{json .Config.Entrypoint}}')"
printf '%s' "$ENTRYPOINT_CFG" | grep -q 'usr/local/bin/argus' \
  || fail "unexpected entrypoint: $ENTRYPOINT_CFG"
ok "direct argus entrypoint"

VERSION_LABEL="$(docker image inspect "$IMAGE" --format '{{index .Config.Labels "org.opencontainers.image.version"}}')"
LICENSE_LABEL="$(docker image inspect "$IMAGE" --format '{{index .Config.Labels "org.opencontainers.image.licenses"}}')"
[ "$VERSION_LABEL" = "0.2.0" ] || fail "wrong OCI version label: $VERSION_LABEL"
[ "$LICENSE_LABEL" = "Apache-2.0" ] || fail "wrong OCI license label: $LICENSE_LABEL"
ok "OCI version/license labels"

if [ -n "$EXPECT_PLATFORM" ]; then
  [ "$PLATFORM_CFG" = "$EXPECT_PLATFORM" ] \
    || fail "image platform is '$PLATFORM_CFG', expected '$EXPECT_PLATFORM'"
  ok "image architecture matches $EXPECT_PLATFORM"
fi

ENV_CFG="$(docker image inspect "$IMAGE" --format '{{json .Config.Env}}')"
CMD_CFG="$(docker image inspect "$IMAGE" --format '{{json .Config.Cmd}}')"
if printf '%s%s%s' "$ENV_CFG" "$ENTRYPOINT_CFG" "$CMD_CFG" \
  | grep -Eiq 'api[_-]?key|token|secret|password|bearer '; then
  fail "image environment/entrypoint/command contains a credential-looking value"
fi
ok "no credential-looking environment, entrypoint or command"

# This checks the test profile itself as well as documenting the invariants every
# invocation below relies on.
RUN_STR=" ${RUN[*]} "
for flag in \
  '--network none' \
  '--read-only' \
  '--cap-drop=ALL' \
  '--security-opt=no-new-privileges' \
  '--pids-limit=64' \
  '--memory=512m' \
  '--cpus=1' \
  '--tmpfs'; do
  case "$RUN_STR" in
    *"$flag"*) ;;
    *) fail "hardened run profile is missing '$flag'" ;;
  esac
done
ok "hardened one-shot run profile: no network, read-only root, caps dropped, limits, tmpfs"

# -------------------------------------------------------------------- CLI surface

OUT="$("${RUN[@]}" --help)"
printf '%s' "$OUT" | grep -q 'Local-first AI workspace' || fail "--help did not print CLI help"
ok "image starts and argus --help works"

OUT="$("${RUN[@]}" version)"
[ "$OUT" = "argus 0.2.0" ] || fail "version returned: $OUT"
ok "argus version -> $OUT"

OUT="$("${RUN[@]}" --version)"
[ "$OUT" = "argus 0.2.0" ] || fail "--version returned: $OUT"
ok "argus --version -> $OUT"

OUT="$("${RUN[@]}" status)"
printf '%s' "$OUT" | grep -q 'ArgusOS 0.2.0' || fail "status did not report 0.2.0"
printf '%s' "$OUT" | grep -q 'schema v2' || fail "status did not report schema v2"
ok "argus status under read-only root and no network"

OUT="$("${RUN[@]}" doctor)"
printf '%s' "$OUT" | grep -q 'data directory' || fail "doctor did not check the data directory"
printf '%s' "$OUT" | grep -q 'database' || fail "doctor did not check the database"
if printf '%s' "$OUT" | grep -q 'FAIL'; then
  fail "doctor reported a failing check"
fi
ok "argus doctor (no failing checks)"

# --------------------------------------------------------------- folders / broker

OUT="$("${RUN[@]}" folders add /workspace --label docker-test)"
printf '%s' "$OUT" | grep -q 'approved' || fail "folder approval failed: $OUT"
ok "read-only /workspace mounted and approved"

"${RUN[@]}" index >/dev/null
ok "indexed the read-only mounted corpus"

OUT="$("${RUN[@]}" search 'launch budget')"
printf '%s' "$OUT" | grep -q 'launch.md' || fail "search did not find launch.md"
ok "search returned the indexed document"

OUT="$("${RUN[@]}" permissions read research /unapproved/secret.md)"
printf '%s' "$OUT" | grep -q '^denied:' || fail "unapproved read was not denied: $OUT"
printf '%s' "$OUT" | grep -q 'outside every approved folder' \
  || fail "unapproved read did not report the folder boundary: $OUT"
ok "unapproved mounted folder denied by the application broker"

# ------------------------------------------------------------- persistence / WAL

OUT="$("${RUN[@]}" status)"
printf '%s' "$OUT" | grep -q 'documents   1' || fail "SQLite data did not persist in the named volume"
ok "SQLite data persisted across container removal/recreation"

CONTAINER="$CONTAINER_NAME"
docker run --name "$CONTAINER" \
  --network none --read-only --cap-drop=ALL \
  --security-opt=no-new-privileges --pids-limit=64 --memory=512m --cpus=1 \
  --tmpfs /tmp:rw,noexec,nosuid,size=16m \
  -e ARGUS_HOME=/data -v "$VOLUME:/data" \
  "$IMAGE" status >/dev/null
docker cp "$CONTAINER:/data/." "$DB_DIR" >/dev/null
docker rm -f "$CONTAINER" >/dev/null
CONTAINER=""

DB_REPORT="$(python3 - "$DB_DIR/argus.sqlite3" <<'PY'
import sqlite3
import sys

connection = sqlite3.connect(sys.argv[1])
mode = connection.execute("PRAGMA journal_mode").fetchone()[0]
schema = connection.execute("PRAGMA user_version").fetchone()[0]
print(f"{mode} {schema}")
PY
)"
WAL_MODE="${DB_REPORT%% *}"
SCHEMA_VERSION="${DB_REPORT##* }"
[ "$WAL_MODE" = "wal" ] || fail "database journal mode is '$WAL_MODE', expected wal"
[ "$SCHEMA_VERSION" = "2" ] || fail "database schema is '$SCHEMA_VERSION', expected 2"
ok "SQLite WAL mode is active and schema v2 is present"

# ------------------------------------------------------------------ exit/redaction

set +e
"${RUN[@]}" definitely-not-a-command >/dev/null 2>&1
EXIT_CODE=$?
set -e
[ "$EXIT_CODE" -ne 0 ] || fail "invalid command unexpectedly exited 0"
ok "native CLI error exit code propagated ($EXIT_CODE)"

if printf '%s' "$OUT" | grep -Eiq 'sk-[A-Za-z0-9]|api[_-]?key|bearer '; then
  fail "credential-looking content appeared in status output"
fi
ok "no credential-looking content in CLI output"

set +e
docker run --rm --network none --read-only --cap-drop=ALL \
  --security-opt=no-new-privileges --entrypoint /bin/sh "$IMAGE" -c true >/dev/null 2>&1
SHELL_CODE=$?
set -e
[ "$SHELL_CODE" -ne 0 ] || fail "image unexpectedly contains /bin/sh"
ok "distroless runtime has no /bin/sh"

# Every invocation above is a fresh --rm container. A successful final command
# proves the one-shot CLI exits cleanly; there is no server to keep running.
"${RUN[@]}" status >/dev/null
ok "one-shot container exits cleanly"

printf '\nPASS: %d container checks\n' "$PASS"
