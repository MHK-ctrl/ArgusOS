# User guide — Models

ArgusOS ships **no model**. It ships an abstraction and one adapter you can point at a server you control.

## The three kinds of provider

| Kind | Meaning | Example |
|---|---|---|
| `mock` | Deterministic, offline, not an LLM. Always available; used to test the pipeline. | built in |
| `local` | An OpenAI-compatible server on loopback. | llama.cpp `server` on `http://127.0.0.1:8080/v1` |
| `openaicompatible` | Any remote endpoint speaking `/chat/completions`. | your gateway or vendor |

A provider marked `local` **must** use a loopback URL; the UI refuses to mislabel a cloud endpoint as local.

## Add a local model

1. Start your server yourself (ArgusOS will not download weights). For example, with a small quantised GGUF:
   `llama-server -m model-q4_k_m.gguf --port 8080 -c 4096`
2. **Models → Add provider** → type *Local (loopback)*, base URL `http://127.0.0.1:8080/v1`, model id as reported by
   the server (e.g. `qwen2.5-3b-instruct-q4`).
3. **Test** → expect a reachable message with latency.
4. In Command Center, select the provider and model, then ask.

Memory: a 3B Q4 model needs roughly 2.5–3.5 GB of RAM while loaded. Nothing is loaded until you send a request to a
server you started; ArgusOS itself never spawns a model process.

## Add a cloud provider

1. **Add provider** → *OpenAI-compatible*, base URL, model id, API key.
2. The key is stored in the **macOS Keychain** (Linux: a 0600 file, reported in `doctor`). The value is written
   to the OS tool's **stdin**, never to process arguments; it is never written to config, SQLite, activity or
   logs. If the Keychain refuses access (for example after an unsigned rebuild), the provider is treated as
   having no credential and requests fail visibly — re-enter the key to overwrite it.
3. Cloud is **blocked** while the routing policy is *Local only*. Change the policy in Models **only if** you intend
   context to leave the machine, then select the provider explicitly.

## Routing policies

- **Local only** (default) — non-loopback providers are refused, even if selected.
- **Explicit selection** — you must choose a provider for every request; no implicit default.
- **Cloud allowed** — a cloud provider may answer when you select it.

There is no automatic fallback: if the selected provider fails, you get the error. Sending the same prompt to a
different vendor behind your back would be a privacy bug, not a feature.

## Streaming, cancellation, resources

Responses stream token-by-token (`chatDelta` events) and the **Stop** button cancels the turn. A cancelled or failed
turn is still recorded, with the error attached to the message. Idle-shutdown seconds are persisted in Settings but no
model runtime is managed by ArgusOS in this build — your server decides its own residency.

## Honest limitations

- The adapter was not exercised against live tokens in the development environment (no model was downloaded). It is
  unit-tested for configuration, loopback rules, error mapping and unreachable endpoints; streaming is implemented
  against the OpenAI SSE format.
- No tool-calling function schema negotiation; tools are executed by the runtime, not by the model.
- No GPU acceleration is claimed or detected.
