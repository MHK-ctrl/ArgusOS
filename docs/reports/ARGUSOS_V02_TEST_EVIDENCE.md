# ArgusOS v0.2 — Test evidence

All commands were run in `~/Hamza/FREEBUFF_WORKSPACE/ArgusOS` on macOS 27.2.1 arm64, rust
1.100.1, Node 26.0.0. No test result below is inferred; each line is from an actual run during this milestone.

## Full gate

```text
$ ./scripts/check.sh
== cargo fmt --check ==                                  ✓
== cargo clippy (workspace, all targets) -D warnings ==   ✓ (0 warnings)
== cargo test (engine crates) ==
   argus-indexer  18 passed
   argus-providers 12 passed + 7 integration passed
   argus-runtime  25 passed
   argus-security 21 passed
   argus-storage  12 passed
   → 95 Rust tests, 0 failed
== frontend ==
   tsc --noEmit                                         0 errors
   vitest                                               7 passed
   vite build                                           success
All checks passed.
```

Frontend build: `dist/index.html 0.52 kB`, CSS 25.20 kB (gzip 5.15), JS 328.58 kB (gzip **98.97**), dist 364 KB.

## Security / authorization

| Test | What it proves | Result |
|---|---|---|
| `paths::denies_traversal` / `denies_symlink_escape` / `prefix_collision` | canonical-path boundary | pass |
| `paths::open_read` path (via tools tests) | opened-FD identity is re-checked | pass |
| `tools::refuses_to_read_a_fifo` | a FIFO cannot block or leak the reader | pass |
| `broker::a_grant_cannot_widen_access_outside_the_root` | grants cannot widen folders | pass (now expects `Denied`) |
| `broker::credentials_are_denied_even_with_a_wildcard_grant` | key material stays denied | pass |
| `approval_is_one_shot_and_tied_to_the_exact_path` | approve → one read → second read denied; other file denied | pass |
| `denial_and_expiry_leave_access_closed` | deny/expired grant do not authorize | pass |
| `approvals_survive_a_process_restart` | SQLite-backed approvals work across processes | pass |
| `expired_approvals_cannot_be_resolved` | expiry enforced, row removed | pass |
| `proposal_is_rejected_if_the_file_changed_after_review` | review is bound to content | pass |
| `proposal_cannot_be_redirected_by_a_preexisting_temp_symlink` | temp-path symlink is refused; outside file untouched | pass |
| `proposal_refuses_a_symlink_target` | symlink target cannot be replaced | pass |
| `agent_cannot_read_outside_approved_folders` | out-of-root read denied and audited | pass |
| `v1_database_upgrades_to_v2_without_data_loss` | migration compatibility | pass |
| `secrets::keychain_roundtrip_has_no_argv_path` (opt-in) | native roundtrip through stdin | pass (`ARGUS_KEYCHAIN_TEST=1`) |
| `redact::*` (6 tests) | assignment/bearer/PEM/JSON redaction | pass |

Not claimed: complete TOCTOU immunity between final `resolve` and `rename`; kernel sandboxing.

## Cancellation

| Test | Result |
|---|---|
| `cancellation_before_the_run_starts_is_persisted` | pass |
| `cancellation_during_streaming_stops_the_run_without_saving_output` | pass |
| `cancel_after_completion_is_a_noop_and_slots_are_cleaned_up` | pass |
| `chat_cancellation_state_is_removed_after_the_turn` | pass |
| `mock::a_sink_returning_false_stops_the_stream_promptly` | pass |

## Provider streaming (deterministic local HTTP, no network/model/key)

`crates/argus-providers/tests/http_fixture.rs`, 7/7 pass:

1. multi-chunk streaming with Unicode and usage;
2. malformed JSON, `event:` lines and unexpected objects skipped without aborting;
3. HTTP 401 reported as `Rejected`, error contains status but **not** the API key;
4. interrupted stream returns the partial text without panic;
5. cancellation stops at the first refused delta;
6. `/models` health check returns ok with latency;
7. the key never appears in the request line/URL.

## CLI approval flow (real process boundaries)

```text
$ argus permissions request research <approved>/decision.md
approval required: “research” wants filesystem.read access to …/decision.md
request: apr_…
$ argus permissions read research <…>/decision.md
denied: … approve this operation in the Agent Hub first
$ argus permissions list
apr_…  research  filesystem.read  …/decision.md
$ argus permissions approve apr_…
approved apr_… (one operation, ten minutes)
$ argus permissions read research <…>/decision.md
allowed (28 bytes)
Decision: SQLite with FTS5.
$ argus permissions read research <…>/decision.md
denied: … approve this operation in the Agent Hub first      # grant consumed
$ argus permissions request research /etc/hosts
denied: permission denied: /private/etc/hosts is outside every approved folder
```

## Index progress / retention

| Test | Result |
|---|---|
| `progress_is_reported_and_never_exceeds_the_final_count` (130 files) | pass |
| `retention_preview_and_delete_are_bounded_to_old_conversations` | pass |
| `retention_requires_a_preview_and_a_valid_window` | pass |

## Manual verification

- Release desktop app launched with an isolated `ARGUS_HOME`; window titled “ArgusOS” (1280×840); schema reported
  **v2**; clean exit (`pkill` → not running).
- Real-window QA: ⌘1 Command Center, ⌘2 Neural Search, ⌘3 Projects, ⌘4 Agent Hub (broker panel visible), ⌘5
  Memory, ⌘6 Models, ⌘7 Activity, ⌘8 Settings, ⌘K command palette — captured from the Tauri window.
- Browser preview (same production bundle, labelled): approval dialog (agent, capability, exact path, one read /
  10 min, implication, Deny / Approve), approve → “Read once” → content, Settings retention preview → destructive
  confirm.
- `argus status` / `argus doctor` after v2 migration; no data loss in the upgrade test.

## Failures found and fixed during this milestone

1. First FIFO test hung: `open` blocked before the regular-file check. Fixed with `O_NONBLOCK`; test now passes.
2. `/dev/fd/N` is not a readable symlink on macOS; opened-FD verification returned no path. Fixed with `fcntl
   F_GETPATH`.
3. `security` needs the password twice on stdin; a single line failed confirmation. Fixed by writing the value
   twice (verified manually, then in the gated test).
4. A native-keychain experiment made a unit test take ~9 s and touched the real login keychain; it was gated and
   the default test was changed to a no-argv CLI path.
5. Approvals were in-memory; the CLI demonstrated the request vanished between invocations. Fixed with migration
   v2 and a restart test.
6. Clippy/format findings (needless return, `let_and_return`, complex type, format drift) were fixed rather than
   suppressed.
