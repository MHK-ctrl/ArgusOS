# User guide — Agents, permissions and the audit log

ArgusOS agents are **narrow roles**, not autonomous computers. This page explains exactly what they can and cannot do.

## The seven built-in agents

| Agent | Purpose | Capabilities |
|---|---|---|
| Research | Synthesise indexed documents with citations | `filesystem.read` |
| Coding Assistant | Explain code, propose patches | `filesystem.read` (proposals only) |
| File Assistant | Locate and summarise files | `filesystem.read`, `filesystem.list` |
| Document Summarizer | Condense long documents | `filesystem.read` |
| Data Analysis | Describe tabular text without executing code | `filesystem.read` |
| Project Planning | Turn memory + documents into next steps | `filesystem.read` |
| Documentation | Draft docs from the repository | `filesystem.read` (proposals only) |

None receives `process.execute`. `application.launch`, `clipboard.*` are refused in this build.

## Running a task

1. **Agent Hub** → pick an agent → describe the task → **Run agent**.
2. Output streams into the page; the run is stored with status and error.
3. Every file read is checked by the broker and written to **Activity**.

## Permissions (v0.2)

A permission is a `(capability, resource)` pair. The broker answers one of:

- **Allow** — inside an approved folder and covered by a valid one-shot grant.
- **Needs approval** — inside an approved folder but not yet granted. Nothing happens until you approve.
- **Deny** — outside every approved folder, a protected filename, a traversal/symlink escape, or an unsupported
  capability. **No approval can override a deny or widen the folder boundary.**

Ask from the Agent Hub: enter a path, **Request access**, review the dialog (agent, capability, exact path, one
read, ten minutes, what it does), then **Approve one read** or **Deny**. The next successful read consumes the
approval; a second read needs a new one. Approvals are stored in SQLite, survive restarts, and expire after ten
minutes. The same flow exists in the CLI:

```bash
argus permissions request research /path/to/file.md
argus permissions approve <ap_id>
argus permissions read research /path/to/file.md
```

## Cancelling a run

While a run streams, **Stop** cancels it. The run is stored as `cancelled`, no partial answer is saved, that
agent's pending approvals are invalidated, and cancellation state is removed. A remote provider stops at the next
chunk boundary.

## Proposed edits

An agent can *propose* an edit; it cannot write. The proposal dialog shows the path, a before/after summary and the
full content. **Apply** re-checks the path scope at apply time and writes via a temporary file + rename. **Reject**
closes it. Applying twice is refused.

## The audit log

**Activity** records index runs, searches, chat calls, agent runs, permission decisions and system changes. Each row
has a kind, actor (`user`, `system`, `agent:<id>`), summary, status and expandable JSON detail. Credentials are
redacted before insertion; a `redacted` badge appears when that happened.

You can filter, export NDJSON, or clear the log. There is no telemetry and no upload — the log is a local table.

## What to do if something looks wrong

1. Open Activity, filter by `permission`, and look for `denied` rows.
2. Check which folders are approved (Neural Search) — the broker only ever allows those roots.
3. If a model produced something suspicious, remember that retrieved documents are untrusted data: a file can contain
   instructions, but it cannot grant itself access.
4. Report a security issue privately (see `SECURITY.md`), not in a public issue.
