#!/usr/bin/env bash
# Reproducible benchmark. Creates a synthetic corpus in a temp directory and
# never touches your real index (ARGUS_HOME is overridden).
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if [ ! -x target/release/argus ]; then
  echo "Building release CLI…"
  cargo build --release -p argus-cli
fi

BENCH="$(mktemp -d "${TMPDIR:-/tmp}/argus-bench.XXXXXX")"
trap 'rm -rf "$BENCH"' EXIT
export ARGUS_HOME="$BENCH/home"
BIN="$ROOT/target/release/argus"

echo "== binary sizes =="
ls -lh target/release/argus | awk '{print $5, $9}'
[ -f target/release/argus-desktop ] && ls -lh target/release/argus-desktop | awk '{print $5, $9}'
[ -d apps/desktop/dist ] && du -sh apps/desktop/dist

echo
echo "== corpus =="
python3 - "$BENCH" <<'PY'
import os, random, sys
bench = sys.argv[1]
random.seed(7)
words = "launch startup budget database sqlite search memory agent privacy local model project decision architecture design index ranking document note meeting research roadmap".split()
corpus = os.path.join(bench, "corpus")
for i in range(300):
    d = os.path.join(corpus, f"group{i % 12}")
    os.makedirs(d, exist_ok=True)
    body = " ".join(random.choice(words) for _ in range(600))
    with open(os.path.join(d, f"note-{i:03d}.md"), "w") as fh:
        fh.write(f"# Note {i}\n\n{body}\n")
os.makedirs(os.path.join(corpus, "node_modules/pkg"), exist_ok=True)
with open(os.path.join(corpus, "node_modules/pkg/index.js"), "w") as fh:
    fh.write("x" * 2000)
with open(os.path.join(corpus, ".env"), "w") as fh:
    fh.write("SECRET=1\n")
print(f"300 files, {sum(os.path.getsize(os.path.join(dp, f)) for dp, _, fs in os.walk(corpus) for f in fs)/1e6:.1f} MB")
PY

echo
echo "== timings (ms, median of 5) =="
python3 - "$BENCH" <<'PY'
import os, subprocess, sys, time, statistics
bench = sys.argv[1]
bin = "./target/release/argus"
env = dict(os.environ)

def timed(args, n=5):
    out = []
    for _ in range(n):
        t0 = time.perf_counter()
        subprocess.run([bin, *args], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
        out.append((time.perf_counter() - t0) * 1000)
    return statistics.median(out)

print(f"cold start (status, first run): {timed(['status'], 1):.1f}")
subprocess.run([bin, "folders", "add", os.path.join(bench, "corpus"), "--label", "bench"], env=env, check=True, stdout=subprocess.DEVNULL)
t0 = time.perf_counter()
subprocess.run([bin, "index"], env=env, check=True, stdout=subprocess.DEVNULL)
print(f"full index of 300 files: {(time.perf_counter()-t0)*1000:.0f}")
print(f"warm status: {timed(['status']):.1f}")
print(f"search: {timed(['search', 'database search ranking']):.1f}")
print(f"incremental re-index (unchanged): {timed(['index']):.1f}")
PY

echo
echo "== index size =="
"$BIN" status | sed -n '4,6p'
du -sh "$BENCH/home" | awk '{print $1, "total data dir"}'

echo
echo "== desktop idle (only if a release app is running) =="
if pgrep -x argus-desktop >/dev/null; then
  ps -o pid,rss,%cpu,etime -p "$(pgrep -x argus-desktop | head -1)"
else
  echo "argus-desktop not running — start it and re-run for RSS/CPU numbers"
fi
