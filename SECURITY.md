# Security

ArgusOS is built on the assumption that **the model can be wrong, can be manipulated, and can be talked into
asking for the wrong thing.** Security decisions therefore live outside the model.

## What is enforced in this build

| Control | Implementation | Tested |
|---|---|---|
| Capability model (`filesystem.*`, `network.access`, `process.execute`, `clipboard.*`, `application.launch`) | `argus-core::permissions` | unit |
| Hard denial of `process.execute`, `application.launch`, `clipboard.*` | `argus-security::broker` | unit |
| Canonical-path scope check (resolve symlinks, reject `..`, component-wise prefixes) | `argus-security::paths` | unit (traversal, symlink escape, prefix collision) |
| Credential filenames and key material denied everywhere, even inside an approved folder | deny-list in `paths.rs`, also applied by the indexer | unit + indexer |
| Write proposals: nothing is written until the user approves; approval re-checks scope | `ArgusService::propose_write` / `apply_proposal` | integration |
| Network routing: local-only by default; cloud refused unless the policy is changed *and* the provider is selected; no silent cross-provider fallback | `argus-providers::registry` | unit + integration |
| Credential storage: macOS Keychain; 0600 file fallback on Linux; never in SQLite, config, activity or logs | `argus-security::secrets` | unit (mode 0600, round-trip) |
| Activity redaction: key-based and value-based redaction before insert | `argus-security::redact` | unit |
| Indexing scope: only user-approved folders, symlinks off, build dirs skipped | `argus-indexer` | unit |

## What is **not** enforced

- **No kernel sandbox on macOS.** Path checks are application-level. A bug in ArgusOS, or code execution inside the
  Tauri webview, would bypass them. This is stated in Settings and in the status snapshot.
- **No bubblewrap adapter wired on Linux yet.** It is scaffolded in the roadmap; until then the same
  application-level checks apply.
- **No network egress firewall.** If a provider is selected under `cloud-allowed`, the request goes to that provider.
  There is no OS-level egress control.
- **No protection against a malicious local user** with access to your account: the database and config are readable
  by your user account by design (mode 0600, not encryption-at-rest).
- **No encrypted database.** FileVault / LUKS is the recommended layer.
- **MCP integrations are not shipped.** When they land, they must go through the same broker; a server cannot be
  granted a capability the user did not approve.

A passing test suite is not a security certification.

## Threat model summary

Full detail and the adversarial tests are in [`docs/security/THREAT_MODEL.md`](docs/security/THREAT_MODEL.md).

| Threat | Primary mitigation |
|---|---|
| Prompt injection inside an indexed document | retrieved text fenced as data; broker enforces scope regardless of model output |
| Malicious tool arguments (path traversal, absolute escape) | schema validation + canonical path resolution + component-wise scope |
| Credential exfiltration | deny-listed filenames/extensions, redaction, no plaintext secret storage |
| Silent cloud upload | local-only policy, explicit selection, no fallback, request log |
| Destructive bulk edits | proposals with explicit approval; directories are never deleted by agents |
| Runaway processes | no `process.execute` capability at all |

## Reporting a vulnerability

Do not open a public issue for a vulnerability. Email `security@argusos.dev` (placeholder until the repository is
published) with steps to reproduce and the affected version. We aim to acknowledge within 72 hours.

## Operational guidance

1. Approve the narrowest folders that make sense. Do not approve `$HOME`.
2. Keep the routing policy at *local-only* unless you intend to send context to a vendor.
3. Review the Activity log after delegating work to an agent.
4. Keep the OS and the Tauri/WebKit runtime updated.
5. Treat every model's output as a draft, not a fact.
