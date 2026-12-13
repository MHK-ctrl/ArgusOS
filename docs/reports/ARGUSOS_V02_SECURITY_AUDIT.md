# ArgusOS v0.2 — Independent security audit

Scope: credential handling, filesystem authorization/TOCTOU, the capability broker, prompt-injection boundaries,
audit redaction, and the approval workflow. Source was inspected at `86d21c0` and re-tested after remediation.

Severity scale: **High** = confidentiality/integrity boundary defeated or standing access granted; **Medium** =
boundary weakened or user promise false; **Low** = defence-in-depth or test-coverage gap.

---

## F-01 — macOS credential exposed in process arguments (High)

**Location:** `crates/argus-security/src/secrets.rs`, `KeychainStore::set`.

**Reproduction:** `security add-generic-password ... -w <secret>` was spawned with the value in argv. While the
child runs, the same user can read `/proc`-equivalent data on macOS via `ps -eww` and see the provider key. Any
process audit/log capturing argv would also retain it.

**Impact:** credential disclosure to any process running as the same user (including a compromised agent-adjacent
process) and to any argv-capturing tooling.

**Confirmed:** yes, by reading the spawn call and the `security(1)` invocation.

**Remediation:** the value is written to the tool's **stdin** (it prompts twice: value + confirmation), never
argv. Errors report only the tool exit status. Values containing newlines are rejected. No plaintext file is
created. macOS keeps using the Keychain; the Linux fallback remains a 0600 file and is reported honestly by
`doctor`.

**Regression evidence:**

- `secrets::tests::keychain_roundtrip_has_no_argv_path` (opt-in, `ARGUS_KEYCHAIN_TEST=1`) performs a real
  Keychain set/get/delete through the stdin path and asserts the store description states “never argv”.
- Manual: gated test passed in 0.10 s; `doctor` now prints
  “macOS Keychain via /usr/bin/security (secret passed on stdin, never argv)”.
- The only argv now present is `-l <key name>` (a non-secret label such as `provider:local`).

**Residual:** the secret exists briefly in the parent process's pipe buffer (not observable via process listings)
and in the Keychain daemon. An existing development credential item may remain in the login keychain; it was **not
deleted** because removing a user-visible credential without confirmation is out of scope.

---

## F-02 — Approvals were permanent and reusable (High)

**Location:** `ArgusService::resolve_permission` (v0.1).

**Reproduction:** approve any request, then repeat the same operation days later; the grant row had
`expires_at = NULL` and `note = "approved in-app"`, and the broker accepted it forever.

**Impact:** “approve this operation” silently became standing access to that path, contradicting the UI promise.

**Confirmed:** yes.

**Remediation:** approvals are now one-shot, expire after 10 minutes, and are consumed by the successful read
(`consume_one_shot_grants` deletes the exact `(agent, capability, scope, one-shot)` grant). Expired grants are
deleted opportunistically before every evaluation. Tests:
`approval_is_one_shot_and_tied_to_the_exact_path`, `denial_and_expiry_leave_access_closed`.

---

## F-03 — Approval could widen the approved-folder boundary (High)

**Location:** `ArgusService::policy_for` (v0.1) added every filesystem grant's scope as a path root.

**Reproduction:** request access to a file outside all approved folders, approve it, and the grant became a new
root. Additionally the broker returned `NeedsApproval` for outside-root paths, so the UI would offer an approval
the user could not meaningfully scope.

**Impact:** privilege escalation by approval (single-file root, or errors when the granted path was a file, since
roots must be directories).

**Confirmed:** yes.

**Remediation:** roots are derived **only** from approved folders. The broker now hard-denies any path outside
them with “outside every approved folder”, and the UI states that approval cannot widen the boundary. Wildcard
grants cannot override this (test `a_grant_cannot_widen_access_outside_the_root` now expects `Denied`).

---

## F-04 — Proposal apply: content swap and temp-path redirect (Medium)

**Location:** `ArgusService::apply_proposal` (v0.1).

**Reproduction A:** create a proposal for a file, modify the file, apply — v0.1 overwrote the new content without
noticing, discarding the user's intermediate edit.
**Reproduction B:** create a symlink at the predictable temporary path (`<file>.argus-tmp`), then apply — v0.1's
`std::fs::write` followed the link and the subsequent rename moved the link into place.

**Impact:** reviewed diff no longer matched what was written; a write could be redirected outside the approved
folder.

**Confirmed:** yes (both paths are deterministic).

**Remediation:**

1. At apply time the path is re-resolved against the current policy and a symlink target is rejected.
2. The current file content must equal the proposal's recorded `before`; otherwise the proposal is rejected with
   “the file changed after this proposal was created”.
3. The new content is written to a `create_new` temporary file in the same directory (fails if anything,
   including a symlink, already exists there), `sync_all`, then atomically renamed.
4. Failures remove the temp file and leave the proposal pending.

**Regression tests:** `proposal_is_rejected_if_the_file_changed_after_review`,
`proposal_cannot_be_redirected_by_a_preexisting_temp_symlink`, `proposal_refuses_a_symlink_target`.

**Residual:** the interval between the final `resolve` and `rename` is not protected by an OS-level
capability/`openat` chain; a same-user attacker with write access to the directory could still race. The content
check and `create_new` reduce this to a narrow window; it is **not** claimed to be full TOCTOU immunity.

---

## F-05 — Agent file reads bypassed the broker (Medium)

**Location:** `ArgusService::agent_read_file` (v0.1) called `read_text_file(policy)` directly.

**Impact:** no grant was ever consulted, so one-shot approvals were meaningless for actual reads; any code path
holding the service could read anything inside an approved folder regardless of the permission model.

**Confirmed:** yes.

**Remediation:** reads now go through `PermissionBroker::evaluate` with the agent's grants: `Deny` → denied,
`NeedsApproval` → denied with “approve this operation in the Agent Hub first”, `Allow` → “allowed” and the grant
is consumed. Out-of-root requests are hard-denied, so the broker remains the sole authority.

**Regression tests:** approval lifecycle tests, `agent_cannot_read_outside_approved_folders`,
`approval_is_one_shot_and_tied_to_the_exact_path`.

---

## F-06 — Pending approvals were lost between processes (Medium)

**Discovered by** the new CLI flow: `permissions request` in one process, `permissions approve` in the next →
“not found”.

**Impact:** the desktop app and CLI could not resolve each other's requests; an app restart silently discarded
pending decisions; expiry could not be enforced across restarts.

**Remediation:** migration **v2** adds an `approvals` table (`id, agent_id, capability, resource, reason,
created_at, expires_at`). `take_approval` deletes-and-returns inside one transaction, so an approval cannot be
used twice. Expired rows are pruned. This is additive; v1 data is untouched, and a v1 database upgrades in place
(test `v1_database_upgrades_to_v2_without_data_loss`).

**Rollback:** v0.1 binaries ignore the extra table (their `user_version` check passes). Downgrade loses pending
approvals only.

---

## F-07 — Cancellation (Medium)

**Location:** `ArgusService::{start_chat, cancel_chat, run_agent}`.

**Impact:** (a) chat cancellation flags were inserted and never removed — an unbounded map over a long session;
(b) agent runs could not be stopped at all, even though they may stream for a minute.

**Remediation:**

- Provider sinks now return `bool` (“continue?”); mock and OpenAI adapters stop reading and drop the connection
  on `false`.
- `CancelSlot`/`RunCancelSlot` RAII guards remove map entries on every exit path (success, failure, cancellation,
  panic-free early return).
- `start_agent_run` + `cancel_run(run_id)`; cancellation marks the run `cancelled`, stores no partial result,
  invalidates that agent's pending approvals, and writes a `cancelled` activity entry.
- UI exposes Stop while a run is active; completed/failed/cancelled are visually distinct.

**Tests:** cancellation before start, during streaming, after completion, repeated cancellation, slot cleanup
(chat and run), and provider-level prompt stop.

**Residual:** a remote provider stops at the next chunk boundary; it cannot be interrupted inside a blocked
socket read. No protected write can be left partial (proposals are separate and atomic).

---

## F-08 — Index progress absent (Medium, usability/transparency)

Confirmed: only `indexFinished` was emitted. Fixed with a throttled `Progress` callback (every 100 files or
250 ms), `indexProgress` events keyed by folder, UI display of scanned/added/skipped, and a test asserting
snapshots never exceed the final count.

---

## F-09 — Retention implied automatic deletion (Medium, misleading promise)

Confirmed: `prune_conversations` existed but nothing called it; the Settings hint implied automatic cleanup.

Fixed with explicit `preview_retention` (read-only count) and `apply_retention` (days ≥ 1, conversations +
messages only, activity-logged), surfaced as “Preview cleanup” → destructive confirm. No scheduler/daemon was
added. Tests cover the cutoff boundary, cascade, and the days = 0 rejection.

---

## F-10 — Streaming adapter untested (Low, evidence gap)

Fixed with a deterministic loopback HTTP fixture (no network, no key): multi-chunk + Unicode + usage, malformed
and unexpected events, HTTP 401 without key leakage, interrupted stream, cancellation at first delta, `/models`
health check, and “key never in the request line”. Seven integration tests.

---

## F-11 — No approval experience (Low → safety-relevant)

Fixed with a token-styled dialog (approve/deny, one-read/ten-minute scope, reversibility, implication text,
loading/error states) and a broker panel in Agent Hub. The complete flow is also available in the CLI
(`permissions request|list|approve|deny|read`) and was exercised end-to-end.

---

## Prompt-injection boundary

Retrieved documents/memories remain untrusted data in `<source>` / `<project_memory>` fences. Enforcement is
**not** the prompt: even with a hijacked model, file access must pass the broker on canonical paths, and
`agent_cannot_read_outside_approved_folders` exercises the out-of-root denial. No test feeds a live model an
injection string (no model is run in this milestone), so containment is an architectural property here, not an
empirical model evaluation. There is no LLM in the loop by design.

**Residual:** a model can still repeat a secret that was legitimately inside an approved source; content is not
secret-scanned.

---

## Audit-log redaction

`redact_json` runs before insert. Redaction tests cover assignment-style secrets, bearer tokens, PEM blocks, and
sensitive JSON keys; integration tests assert an activity export contains no `sk-` value after a provider error.
Error strings from providers include HTTP status and a bounded body, never the credential.

## Remaining limitations (unchanged or newly documented)

macOS userspace enforcement only; no kernel sandbox; no egress firewall; Linux secret file store is weaker than
Keychain; pending approvals expire in 10 minutes but are not yet surfaced as a global notification when the user
is on another screen; network-capability approvals are not wired to a consumer yet.
