# ArgusOS v0.4 — Docker test plan

Date: 2026-12-13. **Planned and reviewed, not executed.** No image exists locally and Docker is not installed.

## Contract

`packaging/docker/test-image.sh` tests a **one-shot, non-root, read-only-root CLI container**. A missing Docker
runtime exits **2** with `SKIP`; a missing image or failed check exits nonzero. A skipped test is never counted as a
pass.

The script currently contains **21 checks**: 20 core checks plus a conditional architecture check. A run without
`ARGUS_EXPECT_PLATFORM` performs 20. It requires `python3` on the host for the SQLite inspection; if Python is
missing the script fails rather than silently skipping WAL verification.

## Checks

| # | Check | What it proves | Status |
|---:|---|---|---|
| 1 | Configured non-root UID/GID `65532:65532` | Image config; actual process UID is not independently observable without adding a shell/tool | **Not run** |
| 2 | Direct `argus` entrypoint | No shell wrapper/supervisor | **Not run** |
| 3 | OCI version and license labels | `0.2.0`, Apache-2.0 metadata | **Not run** |
| 4 | No credential-looking env, entrypoint or command | No API key/token/password in image config | **Not run** |
| 5 | Hardened run profile | `--network none`, `--read-only`, `--cap-drop=ALL`, no-new-privileges, PID/memory/CPU limits, tmpfs | **Not run** |
| 6 | Image starts and `--help` works | Entrypoint executes under the hardened profile | **Not run** |
| 7 | `version` | Native `argus 0.2.0` | **Not run** |
| 8 | `--version` | Native version flag | **Not run** |
| 9 | `status` | SQLite/config open under read-only root and no network | **Not run** |
| 10 | `doctor` | No failing checks in the container | **Not run** |
| 11 | Read-only `/workspace` approved | Folder approval works on a read-only mount | **Not run** |
| 12 | Index | Read-only corpus is scanned | **Not run** |
| 13 | Search | Indexed document is returned | **Not run** |
| 14 | Unapproved folder denied | Mounting `/unapproved` does not grant access; broker denies outside approved roots | **Not run** |
| 15 | SQLite persists | A second container reads the same named volume | **Not run** |
| 16 | WAL + schema v2 | Copy `/data` out; `PRAGMA journal_mode=wal`, `user_version=2` | **Not run** |
| 17 | Exit-code propagation | Invalid CLI command returns nonzero from the container | **Not run** |
| 18 | No credential-looking CLI output | Status output has no key/token/bearer pattern | **Not run** |
| 19 | No `/bin/sh` | Distroless runtime has no shell | **Not run** |
| 20 | Clean one-shot exit | Final `status` exits 0; no daemon remains | **Not run** |
| + | Expected platform | `linux/arm64` or `linux/amd64` matches `ARGUS_EXPECT_PLATFORM` | **Not run** |

## Safety properties

- Creates a unique volume/container name from `GITHUB_RUN_ID` or a timestamp and PID.
- Refuses to reuse an existing volume or container; does not delete resources whose ownership it did not establish.
- Cleanup removes only the test volume, test container, and temporary corpus/unapproved/database directories.
- Never mounts the home directory, SSH directory, keychain, Docker socket, entire host filesystem, or real project
  data.
- Uses a temporary read-only corpus and an unapproved read-only folder.
- Does not read personal credentials or query a real provider.
- Does not run as root; does not modify host directory ownership.
- All CLI invocations use `--network none`, `--read-only`, `--cap-drop=ALL`, `no-new-privileges`, resource limits
  and a tmpfs.
- No image is removed by the test script.

## Known verification limitations

1. **No Docker**: all 21 checks are unexecuted.
2. **Actual process UID**: Distroless has no `id`/shell. Check 1 verifies image configuration, not a live UID. A
   future test could add a tiny read-only UID probe, but that adds surface for one check.
3. **Read-only root/tmpfs/network**: checks rely on the run flags being present and the CLI succeeding. That is
   runtime evidence only after execution; no static claim substitutes for it.
4. **WAL extraction** depends on `docker cp` from a stopped container and host `python3`; not yet exercised.
5. **Unapproved-folder denial** uses `permissions read research /unapproved/secret.md`; it expects the hard
   outside-root denial, not an approval prompt.
6. **Schema migration fixture**: the suite verifies schema v2 in a fresh named volume. It does not inject a real v1
   database into the container; the v0.2 Rust migration test covers v1→v2 separately.
7. **Architecture**: a native test only exercises one platform. Both matrix legs must run in CI.
8. **No SBOM/vulnerability scan/signature**: the image test does not cover supply-chain properties.

## Expected result format

```text
ok  1  image is configured for non-root UID/GID 65532:65532
...
ok 20  one-shot container exits cleanly

PASS: 21 container checks
```

Exit 0 means all planned checks ran and passed. Exit 2 means Docker was absent and **nothing was verified**. Any
other nonzero code is a failure.

## Current evidence status

| Status | Value |
|---|---|
| Script reviewed | Yes |
| `bash -n` | Pass |
| `shellcheck` | Pass (0 findings) |
| Docker image built | **No** |
| Checks executed | **0 / 21** |
| Runtime verified | **No** |
