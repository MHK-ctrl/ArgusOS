# ArgusOS CLI — npm package

This package installs the **native ArgusOS command-line application** for local-first document indexing, full-text
search, project memory and the built-in agent runtime. It is a distribution wrapper for the existing Rust CLI; the
CLI is not reimplemented in JavaScript.

## Status

**Published to the public npm registry** as
[`@hamzakhan2006/argusos@0.2.1`](https://www.npmjs.com/package/@hamzakhan2006/argusos).

The published package is a packaging-only `0.2.1` patch containing the verified native CLI, which reports
`argus 0.2.0`. The `0.2.0` npm tarball remains immutable on the registry. The `0.2.1` patch adds the repository
metadata required for trusted publishing and is published through GitHub Actions OIDC with provenance. Install it with:

```bash
npm install -g @hamzakhan2006/argusos
```

## What this package contains

- The native `argus` executable for **macOS Apple Silicon (`darwin-arm64`)**.
- A small Node.js launcher that resolves and directly spawns that executable.
- The Apache-2.0 license.

It does **not** contain the Tauri desktop application, a model, model weights, an embedding runtime, build tools,
Rust sources or the frontend.

## Supported platforms

| Platform | Status |
|---|---|
| macOS arm64 (`darwin-arm64`) | **Built and tested locally** |
| Linux npm package | Planned — not built or tested |
| Windows npm package | Planned — not built or tested |

The package declares `os: ["darwin"]` and `cpu: ["arm64"]`. npm should reject installation on other platforms with
`EBADPLATFORM`; the launcher also fails with a clear message if it is forced onto an unsupported platform.

Node.js **18 or newer** is required for the launcher. Node is not required by the native CLI itself after
installation, but npm uses it to install the launcher.

## Install from a local tarball

Build the tarball in the repository first:

```bash
./scripts/build-npm-package.sh
```

Then install the generated file. Run this from the directory containing the tarball, or use its absolute path:

```bash
npm install -g ./hamzakhan2006-argusos-0.2.1.tgz
argus version
```

The package has no runtime npm dependencies. A normal global install puts the `argus` executable on npm's global
bin path, so no manual `PATH` edit is required.

## CLI examples

```bash
argus --help
argus version
argus status
argus doctor

# Approve a folder, index it, then search it.
argus folders add ~/Documents/notes --label notes
argus index
argus search "sqlite fts5"

# Review pending permissions, proposals and agent runs.
argus permissions list
argus proposals list
argus agents list
```

`argus` is the only command installed by this package. The desktop GUI is not included.

## Data storage

By default ArgusOS stores its SQLite database, configuration, audit activity and (on platforms without a keychain)
its secret files under the platform application-data directory:

- macOS: `~/Library/Application Support/ArgusOS`
- Linux: `$XDG_DATA_HOME/argusos` or `~/.local/share/argusos`
- Override: set `ARGUS_HOME` to an absolute path.

Example:

```bash
export ARGUS_HOME="$HOME/.argus-test"
argus status
```

The npm package itself does not write user data into the global `node_modules` directory. Removing or updating the
package does not delete `ARGUS_HOME`; remove that directory manually only when you intend to erase the data.

## Updating

For a local tarball, install the newer tarball over the old one:

```bash
npm install -g ./hamzakhan2006-argusos-0.2.1.tgz
argus version
```

For the public registry release:

```bash
npm update -g @hamzakhan2006/argusos
```

No registry release or update channel is currently active.

## Uninstalling

```bash
npm uninstall -g @hamzakhan2006/argusos
```

This removes the launcher and packaged native binary. It does not remove `ARGUS_HOME` or the user's indexed data.

## Troubleshooting

### `EBADPLATFORM` during installation

The package is intentionally restricted to macOS arm64. On Linux or Windows, build from source or wait for a
verified platform package. Do not bypass npm's platform check.

### `packaged native binary is missing or not executable`

Reinstall the tarball. If you are developing the package, rebuild it with
`./scripts/build-npm-package.sh`; the build script stages the real release binary and verifies it is a Mach-O arm64
executable.

### `argus: command not found`

Check npm's global prefix and bin directory:

```bash
npm prefix -g
ls "$(npm prefix -g)/bin/argus"
```

The global bin directory must be on `PATH`. A local `npm install --prefix ...` does not modify your shell `PATH`;
use the installed path or `npm exec` for local-prefix tests.

### macOS warns about the binary

The binary is not code-signed or notarised in this milestone. Do not disable Gatekeeper globally. If macOS blocks
the binary, build and run from source in a development environment, or use an owner-approved signed release when
one exists.

### Database or permission errors

Run `argus doctor` and inspect `argus status`. The CLI reports its data directory. File access remains subject to
the approved-folder policy and one-shot approvals; the npm package does not bypass them.

## Security limitations

ArgusOS uses **application-level path enforcement**, not a kernel sandbox. A bug in the application or code
execution in its process can bypass path checks. The broker remains authoritative for agent file access: folders
are the hard boundary, approvals are one-shot and expiring, and outside-root requests are denied.

ArgusOS is local-first by default. Cloud providers are a deliberate routing decision, not a silent fallback. The
CLI never prints stored credentials. On macOS, credentials use the login Keychain through the `security` tool's
stdin; on Linux, the current fallback is a 0600 file and is weaker than an OS keychain. No model is downloaded or
started by this package.

See the repository's `SECURITY.md` and `docs/security/THREAT_MODEL.md` for the full model and residual risks.

## Desktop application

The native Tauri desktop application is distributed separately and is **not** part of this npm package. Build it
from the repository with the Tauri toolchain; see the root `README.md` and `packaging/macos/README.md`. Do not
expect `argus` from npm to launch the GUI.

## License

Apache-2.0. The full license text is included in this package as `LICENSE`.
