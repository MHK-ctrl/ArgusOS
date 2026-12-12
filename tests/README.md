# Tests

Tests live next to the code they cover, so a change and its evidence are reviewed together.

| Suite | Location | Count (v0.1) |
|---|---|---|
| Storage, FTS5, migrations, memory, activity | `crates/argus-storage/src/tests.rs` | 17 |
| Path policy, broker, redaction, secrets | `crates/argus-security/src/{paths,broker,redact,secrets}.rs` | 20 |
| Provider adapters and routing | `crates/argus-providers/src/{mock,openai,registry}.rs` | 10 |
| Indexer, exclusions, extraction, chunking | `crates/argus-indexer/src/{tests,chunk,exclusions,extract}.rs` | 11 |
| Service integration (index→search→chat→memory→proposals→permissions) | `crates/argus-runtime/src/tests.rs` | 9 |
| Frontend formatting/excerpt/diff utilities | `apps/desktop/src/lib/format.test.ts` | 7 |

Run everything:

```bash
./scripts/check.sh
```

Or individually:

```bash
cargo test -p argus-storage -p argus-security -p argus-providers -p argus-indexer -p argus-runtime
cd apps/desktop && npm test
```

## Not yet automated

- End-to-end UI tests in a real WebKit window (no WebDriver harness wired).
- A dedicated offline CI job (the local flows make no network calls, but it is not enforced by a test).
- Concurrency/TOCTOU tests around path resolution.
- Prompt-injection end-to-end against a live model (requires a model; not downloaded).
- Visual regression (screenshots are manual QA evidence, not CI gates).

Performance numbers are produced by `scripts/bench.sh`; they are recorded in `PERFORMANCE.md` rather than asserted in
unit tests, because timings on shared hardware are not a stable assertion.
