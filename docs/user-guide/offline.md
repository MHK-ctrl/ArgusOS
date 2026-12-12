# User guide — offline operation

ArgusOS is local-first: losing the network removes capabilities, it does not break the app.

## What still works with no connection

- Launching the app and navigating every screen.
- Neural Search over indexed folders (SQLite is local).
- Document preview, reveal, copy path.
- Memory: create, edit, search, export.
- Projects, conversations, activity log, settings, diagnostics.
- Chat **with a local provider** (e.g. llama.cpp on loopback) or the offline mock provider.
- The CLI: `status`, `doctor`, `folders`, `index`, `search`, `memory`, `activity`, `agents`.
- Writing proposals and applying them (all local).

## What needs the network

- A cloud provider (`openaicompatible`). It will fail with a provider error; nothing is retried elsewhere.
- Anything you configured that points at a remote URL.

## How offline is surfaced

- The top bar shows an “Offline — local features still work” badge when `navigator.onLine` is false.
- The provider test in Models reports the transport error verbatim.
- Chat records the failure on the message and in Activity; it never silently switches providers.
- There is no queue of requests to replay later.

## How this is tested

1. Disconnect the network (turn Wi-Fi off) or run with a firewall blocking outbound traffic.
2. Launch ArgusOS.
3. Search an indexed folder, open a document, record a memory, ask the mock provider a question.
4. Confirm no error dialogs, no spinners that never resolve, and no “sent to cloud” path in Activity.

The development environment used for v0.1 was online; the offline path is enforced by construction (no remote call in
the local flows) and by the routing policy, but a dedicated offline CI job is still on the roadmap.
