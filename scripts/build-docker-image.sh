#!/usr/bin/env bash
# Build the local ArgusOS CLI image for one native platform. Never pushes.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
IMAGE="${ARGUS_IMAGE:-argusos:0.2.0}"
PLATFORM="${ARGUS_DOCKER_PLATFORM:-linux/arm64}"
DOCKERFILE="$ROOT/packaging/docker/Dockerfile"

fail() { printf 'error: %s\n' "$*" >&2; exit 1; }

if ! command -v docker >/dev/null 2>&1; then
  printf 'SKIP: Docker is not installed; the image was not built.\n' >&2
  exit 2
fi

[ -f "$DOCKERFILE" ] || fail "missing Dockerfile: $DOCKERFILE"

if ! docker info >/dev/null 2>&1; then
  printf 'SKIP: Docker is installed but its daemon is unavailable.\n' >&2
  printf 'The image was not built. Do not start or reconfigure the daemon automatically.\n' >&2
  exit 2
fi

docker buildx version >/dev/null 2>&1 || {
  printf 'SKIP: docker buildx is unavailable.\n' >&2
  exit 2
}

case "$PLATFORM" in
  linux/arm64|linux/amd64) ;;
  *) fail "unsupported platform '$PLATFORM' (expected linux/arm64 or linux/amd64)" ;;
esac

if [ "$PLATFORM" = "linux/amd64" ] && [ "$(uname -m)" != "x86_64" ]; then
  printf 'warning: linux/amd64 on %s may use emulation; verify before publishing.\n' "$(uname -m)" >&2
fi

printf 'image:    %s\n' "$IMAGE"
printf 'platform: %s\n' "$PLATFORM"
printf 'dockerfile: %s\n' "$DOCKERFILE"

START="$(date +%s)"
docker buildx build \
  --platform "$PLATFORM" \
  --load \
  --build-arg "CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2}" \
  -f "$DOCKERFILE" \
  -t "$IMAGE" \
  "$ROOT"
END="$(date +%s)"

SIZE_BYTES="$(docker image inspect "$IMAGE" --format '{{.Size}}')"
IMAGE_ID="$(docker image inspect "$IMAGE" --format '{{.Id}}')"
IMAGE_PLATFORM="$(docker image inspect "$IMAGE" --format '{{.Os}}/{{.Architecture}}')"

printf '\nbuilt local image: %s\n' "$IMAGE"
printf 'image id: %s\n' "$IMAGE_ID"
printf 'image platform: %s\n' "$IMAGE_PLATFORM"
printf 'image size: %s bytes (%.1f MiB)\n' "$SIZE_BYTES" "$(awk -v b="$SIZE_BYTES" 'BEGIN { print b/1048576 }')"
printf 'build time: %s seconds\n' "$((END - START))"
printf 'next: ./packaging/docker/test-image.sh\n'
printf 'note: local only; no registry login, push or publication was performed.\n'
