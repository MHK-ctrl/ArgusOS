# ArgusOS v0.2 — Known limitations and residual risk

This list is deliberately blunt. If a property is not enforced and tested, it is not claimed.

## Security

1. **No kernel sandbox on macOS.** Path checks are userspace. A bug in ArgusOS or code execution in the WebView
   bypasses them. This is not OS-level isolation.
2. **TOCTOU is narrowed, not eliminated.** Reads verify the *opened* descriptor's real path (`F_GETPATH` /
   `/proc/self/fd`) and scope; proposal writes verify unchanged content, use `create_new`, and rename atomically.
   A same-user attacker with write access to the directory can still race between the final `resolve` and the
   `open`/`rename`. No `openat`-chain capability model is implemented.
3. **No egress firewall.** A provider selected under a cloud-permitting policy sends data to that provider. The
   router refuses silent fallback, but there is no packet-level control.
4. **Keychain protection is as strong as the OS item ACL and the `security` tool.** The secret now travels via
   stdin and is absent from argv, but it exists in the parent's pipe buffer during the call. An earlier
   development credential item may remain in the login keychain; it was not deleted without confirmation. New
   credentials overwrite it. Remove it manually in Keychain Access if you did not create it.
5. **Linux credential store is weaker.** v0.2 still uses a 0600 file under the Argus home (no Secret Service
   integration); `doctor` reports this. No bubblewrap integration exists.
6. **Network-capability approvals are modelled but unused.** `network.access` can be approved, but no consumer
   enforces or uses it; cloud access is governed by the routing policy instead.
7. **Prompt injection is contained, not eliminated.** Retrieved text is fenced and the broker is authoritative,
   but a model can still repeat a secret that was legitimately present in an approved document (no secret
   scanning of content).
8. **Pending approvals are not globally announced.** They persist (v2) and appear in the Agent Hub/CLI and expire
   after 10 minutes, but there is no global toast when the user is on another screen.
9. **Audit log is not tamper-evident.** It is append-only through the service API and UI-clearable; there is no
   hash chain or remote attestation.
10. **Database is not encrypted at rest.** FileVault/LUKS is expected to provide that layer.

## Functional

- An agent file read now requires an approval request from the UI/CLI; agents themselves do not yet generate
  prompts during a run. There is no “allow for this run” concept — by design in v0.2.
- A remote provider stops streaming at the next chunk boundary on cancellation; a blocked socket read cannot be
  interrupted mid-read.
- Index progress is counts only; there is no percentage because the total eligible-file count is unknown until
  the walk ends.
- PDF/Office content is still not extracted (metadata only, labelled).
- Retention deletes conversations+messages only, manually; there is no scheduler, and the destructive action is
  irreversible (preview + confirm are the guard).
- No semantic/vector search.
- A cancelled run keeps its partial output only in memory for the live view; it is not saved as an answer.

## Platform / packaging

- Linux packaging, AppImage, ISO, bubblewrap, seccomp/AppArmor remain unimplemented; Linux was not runtime-tested.
- No signed/notarised builds; Gatekeeper will warn on a downloaded bundle.
- No auto-update, notifications, global shortcut or launch-at-login.

## Testing gaps

- No automated UI/e2e test harness for the Tauri WebView; screen QA is manual (real window + browser preview).
- No offline-enforcement CI job.
- No fuzzing of the SQLite/FTS layer, provider parser, or path resolver.
- Timing numbers are single-machine medians, not statistical comparisons.
