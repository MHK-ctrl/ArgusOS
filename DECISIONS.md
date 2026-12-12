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
