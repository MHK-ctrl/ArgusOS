# Linux packaging — planned, not yet built

**Status: planned.** No `.deb`, `.rpm`, AppImage or ISO has been produced or tested. This document describes the
intended path so the work is reviewable before it starts. Do not treat any of it as shipped.

## Base distribution decision (ADR not yet written)

Candidates:

| Base | Pros | Cons |
|---|---|---|
| Debian stable | predictable, long support, easy minimal install | older WebKitGTK; backports may be needed |
| Ubuntu LTS | best hardware support, HWE kernels, large ecosystem | larger default install |
| Fedora | current WebKitGTK, good Wayland | shorter support window |

Intended choice for the first prototype: **Ubuntu LTS minimal + KDE Plasma** — integrate with the existing desktop
rather than replacing it, and keep the base small. This must be recorded as an ADR before implementation.

## Runtime dependencies

- `webkit2gtk-4.1`, `gtk3`, `libsoup3` (Tauri)
- SQLite is statically bundled — no system package
- Optional: `bubblewrap` for the agent sandbox adapter

## Packages

1. `.deb` for the engine + desktop binary, with a desktop entry and icon.
2. AppImage as a portable fallback.
3. Systemd **user** unit only if a background service is ever introduced (none in the current build).

## Sandbox plan

`argus-security` already models capabilities and canonical paths. The Linux adapter will:

1. Launch tool processes through `bwrap` with a read-only `/usr`, private `/tmp`, the approved root bind-mounted
   read-write only when a write proposal is approved.
2. Drop all capabilities; no network namespace unless `network.access` was granted for that run.
3. Keep the broker as the decision point — bubblewrap is enforcement, not policy.
4. Document residual gaps (kernel attack surface, X11 keylogging of the host session, etc.).

`process.execute` remains denied until this exists.

## ISO

Only after packages and the sandbox exist: build a minimal ISO in CI (e.g. live-build or mkosi), boot it in a VM on a
Linux runner, and attach the artefact to a release with test evidence. **No ISO claim before that.**

## Cross-platform notes

- Config and data live under `$XDG_DATA_HOME/argusos` (or `~/.local/share/argusos`).
- Secrets fall back to a 0600 file because no cross-distro secret service is assumed; `argus doctor` reports which
  backend is in use.
- The UI must be re-verified on WebKitGTK; CSS uses standard properties but `color-mix()` and `backdrop-filter`
  behaviour should be checked against the distro's WebKit version.
