# Architecture decisions

Short records of the decisions that shape the codebase, with the reasoning and the cost. New decisions should be
added here rather than buried in a commit message.

---

## ADR-001 — Tauri 2 instead of Electron

**Context:** The desktop shell must stay light on an 18 GB M1/M3 laptop, run React + TypeScript, and later ship on
Linux. Electron ships a full Chromium; Tauri uses the system WebView.

**Decision:** Tauri 2 with a Rust command layer.

**Consequences:** + install footprint is ~3.6 MB CLI / a few tens of MB app instead of ~200 MB; + native IPC and a
real Rust core; − the WebView is WebKit on macOS and WebKitGTK on Linux, so CSS must be tested on both; − Tauri
requires a Rust toolchain to build (installed user-local; no sudo).

**Status:** accepted, implemented.

---

## ADR-002 — SQLite + FTS5 before any vector database

**Context:** Semantic search is the differentiator, but a vector store adds a service, a model, and an embedding
dimension decision before the basics are proven.

**Decision:** v0.1 uses one SQLite file with FTS5. `argus-indexer` extracts text and chunks it; ranking is `bm25`
plus recency. An embedding interface is designed but not implemented.

**Consequences:** + zero daemons, fast startup, portable file, offline by construction; + honest retrieval quality
(no semantic claims before benchmarks); − no synonym/meaning recall yet; the roadmap includes an optional local
embedding backend behind a feature flag.

**Status:** accepted, implemented.

---

## ADR-003 — Statically linked SQLite (`rusqlite` bundled)

**Decision:** Build SQLite into the binary instead of using the system library.

**Consequences:** + identical FTS5 behaviour on macOS and Linux; + no “works on my machine” library mismatch; −
slightly longer first compile; the core crate exposes a `sqlite` feature only so that `From<rusqlite::Error>` is
compiled where the storage layer asks for it.

**Status:** accepted.

---

## ADR-004 — One service, two surfaces

**Decision:** All business logic lives in `argus-runtime::ArgusService`. Tauri commands and the CLI are thin
adapters.

**Consequences:** + the CLI can test and script everything the GUI can; + no drift between surfaces; − every new
feature must be expressed as a service method, which is a useful forcing function.

**Status:** accepted.

---

## ADR-005 — Capability broker with canonical-path enforcement

**Context:** Prompt injection is not hypothetical; a model must never decide its own permissions.

**Decision:** `Capability` enums + `PathPolicy` (canonicalize, reject `..`, component-wise prefix check, deny-list
for credentials) + `PermissionBroker`. Decisions are `Allow`, `NeedsApproval`, `Deny`. Hard denials cannot be
overridden by a grant.

**Consequences:** + the security property is testable independent of any model; + denials are auditable; − on macOS
this is userspace enforcement only, which is stated in the UI and docs.

**Status:** accepted, implemented, application-level only on macOS.

---

## ADR-006 — No shell execution capability

**Decision:** `process.execute` is a declared capability but every request is denied in this build. Agents cannot
run commands, and no “sandboxed shell” is advertised.

**Consequences:** + removes an entire class of RCE/prompt-injection impact; − some agent tasks (build, test) cannot
be automated yet; the roadmap adds a bubblewrap-based executor on Linux with an explicit approval per command.

**Status:** accepted (deliberate limitation).

---

## ADR-007 — Write proposals instead of direct writes

**Decision:** `propose_write` stores a before/after diff; `apply_proposal` is the only writer and re-checks the path
scope at apply time.

**Consequences:** + destructive edits are reviewable; + unapproving a folder invalidates pending proposals; − two
steps for the user; the UI shows a diff summary.

**Status:** accepted, implemented.

---

## ADR-008 — Local-only routing by default, no silent fallback

**Decision:** `RoutingPolicy::{LocalOnly, ExplicitOnly, CloudAllowed}`; the router refuses a cloud provider under
`LocalOnly` with a clear message. A provider error is returned, never retried elsewhere.

**Consequences:** + privacy default is the safe one; + offline behaviour is predictable; − a user with only a cloud
key must change a setting deliberately (by design).

**Status:** accepted, implemented, tested.

---

## ADR-009 — Secrets in the OS keychain, never in SQLite

**Decision:** Store provider credentials in the macOS Keychain via `/usr/bin/security`; fall back to a 0600 file on
Linux and say so in `doctor`. Nothing secret is written to config, SQLite, activity or logs.

**Consequences:** + no plaintext secrets at rest on macOS; − the CLI call passes the value as argv (same-user
visibility); a Keychain API binding is a later improvement; − Linux fallback is weaker and documented as such.

**Status:** accepted.

---

## ADR-010 — Mock provider is first-class

**Decision:** Ship a deterministic, offline “mock” provider that streams a clearly-labelled non-LLM reply.

**Consequences:** + the whole chat pipeline (IPC streaming, persistence, cancellation, citations) is testable and
demoable with zero downloads; + no fake claims, because the reply says it is a mock; − it is not an assistant, and
the UI makes that obvious.

**Status:** accepted.

---

## ADR-011 — Retrieval: precise `AND`, then `OR` fallback, then filenames

**Context:** People ask full questions; documents contain keywords. A strict `AND` over all tokens returns nothing.

**Decision:** Quote every token as an FTS5 phrase; try `AND`; if empty, retry `OR` over non-stopword tokens; if still
empty, fall back to a filename `LIKE`. All input is tokenized, so FTS5 operators in a query are inert.

**Consequences:** + natural questions find documents; + no injection through MATCH syntax; − an `OR` fallback can
surface partial matches, mitigated by bm25 ordering and visible excerpts.

**Status:** accepted, tested.

---

## ADR-012 — Partial `.gitignore`, documented as partial

**Decision:** Support literal names, `*.ext` and `dir/` prefixes from the root `.gitignore`; ignore negations (a
negated pattern stays ignored, which is the safe side). Document it in `exclusions.rs`.

**Consequences:** + common cases work; − nested/negated patterns are not honoured yet; the exclusion list (build
dirs, caches, credentials) is the primary defence, not `.gitignore`.

**Status:** accepted.

---

## ADR-013 — Browser preview is read-only and labelled

**Decision:** When the frontend runs outside Tauri, it uses fixture data and every mutation throws. A permanent
“Browser preview” badge is shown.

**Consequences:** + design QA is possible without a Tauri build; + nobody can mistake it for a working backend; −
fixtures must be kept honest (they are clearly marked and live only in `lib/preview.ts`).

**Status:** accepted.

---

## ADR-014 — Apache-2.0 for code, MIT design foundation

**Decision:** Application code is Apache-2.0. Tokens and component patterns are adapted from Freebuff Pro UI (MIT),
with attribution and the original workspace left untouched.

**Consequences:** + permissive licence compatible with the ecosystem; the design source remains a separate,
read-only workspace rather than a fork.

**Status:** accepted.

---

## ADR-015 — Keychain secret via stdin, not argv

**Context:** v0.1 spawned `/usr/bin/security add-generic-password ... -w <secret>`, exposing the credential in the
process list for the duration of the call.

**Decision:** pipe the secret to the tool's stdin (it prompts for the value and a confirmation). Keep the Keychain
and the CLI's stable access policy; do not introduce a native Security.framework binding (its per-binary ACL made
dev rebuilds unreliable and slowed tests by seconds).

**Consequences:** + no argv exposure; + still OS-managed storage; − the secret exists in the parent pipe buffer
during the call; − Linux keeps the 0600 file fallback.

**Status:** accepted, tested (opt-in keychain roundtrip).

---

## ADR-016 — Approvals are persisted and one-shot

**Context:** v0.1 approvals lived in memory, never expired, could not be resolved by another process, and the
broker added the approved scope as a *root*, letting an approval widen the folder boundary.

**Decision:** migration **v2** adds `approvals`; approvals expire in 10 minutes, are bound to the exact path, and
create a one-shot grant that a successful read consumes. Roots come only from approved folders; outside-root
requests are hard-denied. Approvals are deleted-and-returned in one transaction.

**Consequences:** + approvals survive restarts and work from the CLI; + reuse and boundary-widening are
impossible; − the first agent read of any file now requires a decision; − downgrade loses pending approvals only.

**Status:** accepted, migration + lifecycle tests.

---

## ADR-017 — Verify the opened descriptor; revalidate proposals

**Context:** canonicalising a path and then opening it leaves a swap window; applying a reviewed proposal could
overwrite a file that changed since review or be redirected by a symlink at the temporary path.

**Decision:** reads use `open` (non-blocking, regular-file only) and then verify the descriptor's real path via
`F_GETPATH`/`/proc/self/fd` against the roots. Proposal apply requires unchanged content, refuses a symlink
target, writes to a `create_new` temp file, fsyncs, and renames atomically.

**Consequences:** + the actual object, not a stale string, is authorized; + review content is enforced; − a
same-user directory-write race remains between the last resolve and rename; no `openat` capability chain yet.

**Status:** accepted; residual documented.

---

## ADR-018 — Cancellation-aware streams; explicit retention

**Context:** agent runs could not be stopped; chat cancel flags leaked; indexing reported nothing until the end;
the retention setting implied automatic deletion that did not exist.

**Decision:** provider sinks return `bool` (false = stop reading); runtime uses RAII guards to remove cancellation
entries; `cancel_run` persists `cancelled` and invalidates pending approvals. Indexing emits throttled progress.
Retention becomes preview + explicit destructive delete (conversations/messages only), with no scheduler.

**Consequences:** + runs stop at the next chunk; + state stays bounded; + progress is truthful; + no silent
deletion; − a blocked socket read cannot be interrupted mid-read; − cleanup is manual.

**Status:** accepted, tested.

---

## ADR-019 — One platform-restricted npm package, not optional-dependency fan-out

**Context:** npm binaries can be shipped as per-platform packages pulled in with `optionalDependencies`, or as one
package restricted to a platform. Only `darwin-arm64` has a compiled, tested binary.

**Decision:** until more platforms are verified, ship one package with `os: ["darwin"]`, `cpu: ["arm64"]` and the
binary at `vendor/darwin-arm64/argus`. npm rejects other platforms with `EBADPLATFORM`; the launcher also fails
clearly if forced. Adding a platform means adding a binary, updating the supported map and tests, and only then
advertising it.

**Consequences:** + no fake platform coverage and no installer complexity; + a future optional-package layout can
reuse the launcher; − Linux/Windows users cannot install from npm yet; − scope ownership still needs owner
confirmation before publishing.

**Status:** accepted.

---

## ADR-020 — Distroless non-root runtime; desktop excluded from the image

**Context:** a container could try to host the Tauri GUI (X11/Wayland/VNC) or ship a full Debian userland. Both
add attack surface and confuse the product boundary.

**Decision:** build only `argus-cli` in a pinned Rust builder and run it on a pinned distroless non-root runtime
(Debian 12 initially; updated to `gcr.io/distroless/cc-debian13:nonroot` in v0.8 after image scanning found
fixed HIGH base-image CVEs) at UID/GID 65532, with a direct entrypoint, `/data` as `ARGUS_HOME`, and no shell,
package manager, Node, Rust or GUI stack. Host folders are explicit read-only mounts; the network is disabled in
documented commands. Compose is provided only as a one-shot helper, not a service.

**Consequences:** + small, low-surface runtime; + native CLI behaviour is preserved; + no root runtime; − Docker
shares the host kernel and is not an egress firewall; − image runtime evidence comes from GitHub-hosted CI because
Docker is unavailable locally; − distroless has no shell for debugging.

**Status:** accepted; verification blocked by absent Docker.

---

## ADR-021 — Local artifacts are never described as published

**Context:** a local `npm pack` tarball and `docker build` tag are easy to mistake for registry releases.

**Decision:** documentation and reports distinguish built, tested, packaged and published states. Registry commands
use the requested `@hamzakhan2006/argusos` identity and a `<DOCKERHUB_NAMESPACE>` placeholder, and are documented
as future owner-operated steps. No login, publish, push, tag or repository creation occurs in the milestone.

**Consequences:** + no false availability claims; + publication remains an explicit owner decision; − users must
build/install the tarball locally for now.

**Status:** accepted.
