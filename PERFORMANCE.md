# Performance

Performance is a requirement, not a marketing claim. This file records **measured** numbers and the budget the
project intends to hold. Reproduce with `./scripts/bench.sh`.

Machine: MacBook M3, 18 GB unified memory, macOS 27.2.1 (arm64), 296 GB free at build time.
Build used for the numbers below: `cargo build --release` (frontend: `vite build`).

> **v0.2.0 (2026-12-13):** measured deltas after the security milestone are in
> [`docs/reports/ARGUSOS_V02_RESOURCE_REGRESSION.md`](docs/reports/ARGUSOS_V02_RESOURCE_REGRESSION.md).
> Summary: CLI 3.7 MiB, desktop 7.2 MiB, JS 99.0 KB gzip, cold start 664 ms (fresh DB with v2 migration),
> idle 102.6 MB RSS / 0.0 % CPU, index 88 ms, search 6.6 ms (same-machine v0.1 rerun: 101 ms / 7.0 ms).

## Budgets (targets, not promises)

| Metric | Budget | v0.1 measured |
|---|---|---|
| Desktop idle RAM (RSS) | < 250 MB | 102.7 MB (release, idle 12 s) |
| Desktop idle CPU | ~0% | 0.0% (`ps` and 3-sample `top`) |
| Desktop cold start to window | < 2 s | 578 ms |
| CLI cold start | < 100 ms | 5.1 ms first run, 3.9 ms median |
| Search latency (median, 300 docs) | < 50 ms | 6.9 ms (process start included) |
| Incremental re-index (300 unchanged files) | < 200 ms | 6.5 ms |
| Release CLI binary | < 10 MB | 3.6 MB |
| Frontend bundle (JS+CSS, gzip) | < 200 KB | 97.3 KB JS + 5.0 KB CSS (gzip) |
| Models loaded at startup | 0 | 0 — no model process is ever started by ArgusOS |
| Idle network activity | none | none — no polling, no telemetry |

## Indexing throughput

Corpus: 300 Markdown files, 2.4 MB on disk (plus a `node_modules` directory and a `.env` that must be skipped).

```
$ argus index
indexed fld_… (cancel token unused)
real 0.09 s
$ argus status
documents   300 (300 with text, 1200 chunks, 1.3 MB indexed)
database    2.2 MB
```

So ~2.4 MB / 0.09 s ≈ **26 MB/s** of source text on this machine, with an index that is ~1.7× the indexed text
(FTS5 + chunks). That is fast enough to treat indexing as an explicit, interruptible action rather than a daemon.

## Search

`argus search "database search ranking"` over the 300-document corpus: **6.9 ms median** wall clock, including
process start, SQLite open, FTS5 query, snippet generation and human-readable rendering. In the desktop app the
database is already open, so the query itself is a fraction of that.

## Memory and CPU (desktop)

- Release build (`npx tauri build --no-bundle`), isolated `ARGUS_HOME`, measured on the machine above:
  **578 ms** from process start to a window titled “ArgusOS”; **102.7 MB RSS** after 12 s idle; **0.0% CPU**
  (`ps -o rss,%cpu` and a 3-sample `top -stats cpu` both report 0.0).
- Debug build behaves the same for CPU (**104–110 MB RSS**, 0.0%); the difference is mostly WebKit, not our code.
- `top` reports ~26 MB of private memory for the process; the larger figure is the shared WebKit/AppKit footprint.
- No model is loaded; no provider process is spawned. The only threads are the UI event loop and short-lived
  worker threads for chat/index, which exit when the work ends.

## Distribution footprints (v0.3)

Measured locally; the Docker image is absent, so no image size or container start time is claimed.

| Artifact / metric | Result |
|---|---|
| Native release CLI | **3,846,080 bytes (3.7 MiB)** |
| npm tarball (`darwin-arm64`) | **1,993,751 bytes (1.9 MiB)** compressed, 3.9 MiB unpacked |
| Installed npm package | **3.7 MiB**, 6 files |
| npm launcher `argus version` | **0.060 s avg** over 5 runs (includes Node start) |
| Fresh `ARGUS_HOME` after `status` | **188 KiB** (`argus.sqlite3` 188,416 bytes + `config.json`) |
| npm packaging (warm) | **2 s** |
| Release rebuild after CLI change | **16.08 s**, two jobs |
| CLI-only workspace graph check | **34.65 s**, 265 MiB target (macOS; not Linux) |
| npm install + 11 checks | **2 s** |
| Docker image / compressed size | **not measured** (Docker unavailable) |

## What is intentionally *not* done

- No whole-disk scan, no filesystem watcher, no background re-index timer.
- No semantic embedding at startup; the embedding interface is a design, not code.
- No animated canvas/WebGL background; the only ambient effect is a static CSS gradient.
- No recharts/three/framer-motion in the frontend bundle. Icons come from `lucide-react` (tree-shaken).
- Log rotation and cache limits are not implemented yet (there is no cache and the activity log grows only with
  user actions; the UI offers “Clear log”).

## Reproducing

```bash
./scripts/bench.sh          # uses ARGUS_HOME in a temp dir, creates a 300-file synthetic corpus
```

The script never touches your real index. It prints: binary sizes, cold/warm CLI timings, index time, search
latency, database size, and (if a release desktop binary exists) app RSS/CPU samples.
