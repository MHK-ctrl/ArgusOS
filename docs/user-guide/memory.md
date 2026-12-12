# User guide — Memory & projects

Memory exists so you do not have to re-explain your project every session. It is deliberately conservative.

## What memory is

A record with:

- **Kind** — preference, project, decision, architecture, file, task, note, research.
- **Title and body** — one fact per record works best.
- **Provenance** — `user` (you typed it) or `agent:<id>`, plus an optional source reference.
- **Confidence** — `confirmed` or `inferred`.

Only **confirmed** memories are injected into model context, and each one is cited in the answer. Inferred entries are
visible but never presented as fact.

## Recording a decision

1. Open **Memory**.
2. **Record memory** → e.g. title “Storage engine”, body “SQLite + FTS5 for v0.1; revisit embeddings after measuring
   recall”, kind `decision`, confidence `confirmed`.
3. Attach it to a project if you have one.

Ask a question in Command Center; the message will list the memory it used under the answer.

## Projects

A project is a saved scope:

- folders linked to it (the only ones its context may read),
- memories attached to it,
- conversations associated with it.

Create one in **Projects**, link a folder, and the project page shows memory count and recent threads. Deleting a
project removes the project row; its memories stay but lose the link (they are not silently deleted).

## Editing and exporting

- Edit title/body/confidence at any time; the update timestamp changes.
- **Export JSON** writes `argus-memory-YYYY-MM-DD.json` with every memory and its provenance. This is your data; there
  is no lock-in.
- Delete removes the record permanently. Exports you already made are unaffected.

## What memory is not

- It is not a transcript: conversations are stored separately and are not auto-promoted into memory.
- It is not a knowledge graph or a vector store; search over memory is lexical.
- It is not synced. The database is a local file.
