# ArgusOS v0.2 — Resource regression

This compares v0.1 and v0.2 on the same machine with the **same benchmark script**. The v0.1 side was built from
the baseline commit in an isolated copy; the v0.2 side is the current working tree. Both runs used a fresh
`ARGUS_HOME` and the same 300-file / 1.4 MB synthetic corpus.

- Machine: MacBook M3, 18 GB unified memory, macOS 27.2.1 arm64.
- v0.1: `git archive 86d21c0` → temp dir → `./scripts/bench.sh` (release CLI).
- v0.2: current tree → `./scripts/bench.sh` (release CLI).
- Warm timings are medians of 5. Index time is one timed run. Desktop numbers are separate single samples with
  an isolated `ARGUS_HOME`.
- Binary sizes are `ls -lh` values (MiB). Frontend sizes are from `vite build`.

| Metric | v0.1 | v0.2 | Change |
|---|---|---|---|
| Release CLI binary | 3.6 MiB | **3.7 MiB** | +0.1 MiB (+2.8 %) |
| Frontend JS (gzip) | 97.17 KB | **98.97 KB** | +1.80 KB (+1.9 %) |
| Frontend CSS (gzip) | 5.15 KB | **5.15 KB** | flat |
| `apps/desktop/dist` | 348 KB | **364 KB** | +16 KB (+4.6 %) |
| App cold start → window (single sample) | 578 ms | **664–672 ms** (two runs) | +86–94 ms, not a controlled comparison |
| App idle RSS (30 s) | 102.7 MB | **102.6 MB** | flat |
| App idle CPU (30 s) | 0.0 % | **0.0 %** (`ps`; `top` samples 0.0 after startup) | flat |
| CLI warm `status` | 4.1 ms | **3.7 ms** | −0.4 ms |
| Full index, 300 files / 1.4 MB | 101 ms | **88 ms** | −13 ms (−12.9 %) |
| Search (`database search ranking`) | 7.0 ms | **6.6 ms** | −0.4 ms |
| Incremental re-index (300 unchanged) | 6.5 ms | **6.5 ms** | flat |
| Database after 300 docs | 2.2 MB | **2.2 MB** | flat |
| Models downloaded | 0 | **0** | — |
| Rust tests | 67 | **95** | +28 |
| Frontend tests | 7 | **7** | — |

## Interpretation

- **No heavy dependency was added.** The only new crate is `libc` (unix-only and already transitive); a
  `security-framework` experiment was added and then removed. UI growth is the approval dialog and the new
  Agent Hub/Settings states.
- **Index/search did not regress.** In this controlled rerun v0.2 was slightly faster on both; the differences
  are within run-to-run noise. The throttled progress callback (100 files / 250 ms) adds no measurable cost to
  this corpus.
- **Idle memory/CPU are unchanged.** No model, watcher, scheduler, polling timer or background network activity
  was added.
- **Desktop startup is inconclusive.** These are single samples taken at different times; they include
  page-cache/OS launch variance. The v0.2 runs used a fresh database and created the v2 `approvals` table, but
  this was not isolated from launch variance, so the +86–94 ms is **not** attributed to the migration. A
  warm-start comparison belongs in v0.3.
- **The “first run after build” number is not a product metric.** It varied from 340 ms (v0.1, freshly built
  temp copy) to 10 ms (v0.2, repeatedly launched binary) because it is dominated by OS cache/signature work. It
  is deliberately omitted from the table.
- The test suite grew substantially (95 vs 67) with no runtime cost for the normal app.

## Reproduce

```bash
# v0.2
./scripts/bench.sh

# v0.1, without touching the working tree
mkdir -p /tmp/argus-v01
git archive 86d21c0 | tar -x -C /tmp/argus-v01
cd /tmp/argus-v01 && ./scripts/bench.sh
```

The script builds the release CLI if needed, creates a 300-file corpus in a temp dir, overrides `ARGUS_HOME`,
prints binary sizes, warm timings, index/search/incremental latency, index size, and (if the release app is
running) RSS/CPU. It never touches the user's real index.
