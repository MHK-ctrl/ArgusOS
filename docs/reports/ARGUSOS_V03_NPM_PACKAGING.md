# ArgusOS v0.3 — npm packaging

Date: 2026-12-13. Scope: package the existing native CLI for npm installation on **macOS Apple Silicon
(`darwin-arm64`)**. No registry publication was performed.

## Identity and availability

| Item | Value |
|---|---|
| Requested package | `@hamzakhan2006/argusos` |
| Package version | `0.2.0` (application version; no new application release) |
| License | Apache-2.0 |
| Registry document | `404 Not Found` from unauthenticated `GET https://registry.npmjs.org/@hamzakhan2006%2Fargusos` |
| Scope ownership | **Unverified.** A 404 only means no public document exists; it does not prove the `@hamzakhan2006` scope is owned by this project or that the current npm account may publish to it. |
| Publication status | **Not published** |

Other names checked read-only:

| Name | HTTP |
|---|---|
| `@hamzakhan2006/argusos-cli` | 404 |
| `argusos` | 404 |
| `argusos-cli` | 404 |

Prepared fallback if the scope cannot be used: unscoped `argusos-cli` (also 404). The identity was **not** changed
silently; any fallback requires an owner decision and a new availability check immediately before publishing.

No npm login, token read, `npm publish`, or registry write occurred. The package uses
`publishConfig.access = "public"` because a scoped package needs explicit public access if published later.

## Package layout

```text
packages/npm/argusos/
├── package.json
├── README.md                    # package user documentation
├── LICENSE                      # generated copy of repository LICENSE (Apache-2.0)
├── bin/
│   └── argus.js                 # #!/usr/bin/env node entry point
├── lib/
│   └── launcher.js              # platform map, binary resolution, spawn, signals
├── vendor/
│   └── darwin-arm64/
│       └── argus                # real Rust release binary, mode 0755
└── test/
    ├── launcher.test.js         # platform resolution
    └── launcher.integration.test.js  # argv/stdin/exit code/signal behaviours
```

`vendor/` and the generated `LICENSE` are ignored by Git; `scripts/build-npm-package.sh` recreates them. The tarball
does **not** include `test/`, the Rust workspace, `target/`, frontend assets, databases, reports or `node_modules`.

## Native binary provenance

- Target: `argus-cli` package, binary `argus` (`crates/argus-cli/src/main.rs`).
- Build: `CARGO_BUILD_JOBS=2 cargo build --release -p argus-cli --locked`.
- Result: `Mach-O 64-bit executable arm64`, **3,846,080 bytes (3.7 MiB)**.
- Staged as `vendor/darwin-arm64/argus`, mode **0755**, verified by `file` and by the tarball mode check.
- The binary is the real CLI; the launcher contains no command parser and performs no command translation.
- Version output: `argus 0.2.0` for both `argus version` and `argus --version`. `version` is a small native
  subcommand handled before the data directory/database is opened.

## Platform declaration

`package.json` declares:

```json
"os": ["darwin"],
"cpu": ["arm64"],
"engines": { "node": ">=18" }
```

Npm's own `checkPlatform` rejects `linux-x64`, `linux-arm64` and `darwin-x64` for this manifest with
`EBADPLATFORM`. That check was executed against npm's installed `npm-install-checks` module; an actual install on a
Linux host was not possible here. The launcher independently rejects any `platform-arch` key without a verified
binary, even if installation is forced.

Only `darwin-arm64` is claimed. Linux and Windows npm packages remain **planned** and have no binaries.

## Launcher behaviour

`bin/argus.js` requires `lib/launcher.js`, which:

1. resolves the package root from the real path of `lib/` (so the `node_modules/.bin/argus` symlink and the current
   working directory do not matter);
2. checks that the vendored binary exists, is a regular file and is executable;
3. spawns it directly with `shell: false`, `stdio: "inherit"` and the caller's environment;
4. forwards `SIGINT`, `SIGTERM` and `SIGHUP` to the child;
5. propagates the child's exit code (or `128 + signal` when the child is terminated by a signal);
6. prints a clear error and exits 1 if the binary is missing or the platform is unsupported.

No shell string is constructed, so spaces, quotes, `$`, semicolons and Unicode remain one argument. There is no
second CLI parser in JavaScript.

## Build and package evidence

`./scripts/build-npm-package.sh` performs the release build, platform/Mach-O check, binary staging, license staging,
launcher tests, a text credential-pattern scan, `npm pack --dry-run`, tarball creation and tarball inspection.
It refuses to pack `target`, `node_modules`, `.git` or `.env` paths.

Final tarball:

```text
dist/npm/hamzakhan2006-argusos-0.2.0.tgz
1,993,751 bytes (1.9 MiB compressed)
npm-reported package size: 2.0 MB
npm-reported unpacked size: 3.9 MB
files: 6
sha256: 0008059301337d4f5979d287fb34bdf9c83a50aa76b2e4de349fbfe40ef55597
sha512: 42e76a648cc150b14ac16657077200b653eaf40b7ace6557994967e5efddfe8e3c0d1b1352e8160254629cd30f5ccda646041f546984b9ccf222e55bcd841501
```

Contents and modes:

```text
-rwxr-xr-x  package/vendor/darwin-arm64/argus   3,846,080 bytes
-rw-r--r--  package/LICENSE                         11,358 bytes
-rw-r--r--  package/bin/argus.js                        91 bytes
-rw-r--r--  package/lib/launcher.js                  3,029 bytes
-rw-r--r--  package/package.json                       716 bytes
-rw-r--r--  package/README.md                        6,330 bytes
```

Warm packaging took **2 seconds** because the release binary was already built; the incremental release rebuild
after adding `argus version` took **16.08 s** with two jobs. A clean-from-scratch release build was not timed.

## Installation test

`./scripts/test-npm-package.sh` installs the tarball into a fresh `mktemp` prefix outside the repository, then runs
from a directory outside the repository:

```text
npm install --global --offline --no-audit --no-fund --ignore-scripts \
  --prefix <temp> <tarball>
```

Final result: **11/11 checks, exit 0, 2 seconds**.

| Check | Result |
|---|---|
| npm created an executable `<prefix>/bin/argus` | pass |
| Installed `argus` is discoverable on PATH | pass |
| `argus --help` | pass |
| `argus version` → `argus 0.2.0` | pass |
| `argus --version` → `argus 0.2.0` | pass |
| `argus status` with isolated `ARGUS_HOME` → 0.2.0, schema v2, correct path | pass |
| `argus doctor` → no `FAIL` | pass |
| Folder path with spaces → `folders add`, `index`, query with spaces → `search` finds `launch.md` | pass |
| SQLite persists one document across separate CLI processes | pass |
| Invalid command propagates native exit code `2` | pass |
| `npm ls -g` reports `@hamzakhan2006/argusos` | pass |

The isolated prefix test prepends its temporary `bin` to `PATH`; a normal global install does not need that because
npm's default global prefix is `/opt/homebrew` and `/opt/homebrew/bin` is already on the machine's `PATH`. No global
install was performed, to avoid modifying the user's npm prefix.

Data directory after `status`: **188 KiB** (`argus.sqlite3` + `config.json`, with `config.json` mode 0600). The
temporary prefix and data are removed by the test trap. Installed package size is **3.7 MiB / 6 files**.

## Tests

| Suite | Count | Result |
|---|---:|---|
| Launcher unit (resolution, unsupported platforms, package root) | 4 | pass |
| Launcher integration (argv, stdin, exit code, missing binary, SIGTERM) | 5 | pass |
| **Total npm launcher tests** | **9** | **pass** |
| Installation smoke checks | 11 | pass |

## Security properties

- Tarball contains no `.env`, token, key, database or build cache; the text scan rejects common credential patterns.
- No install scripts and no runtime dependencies. `--ignore-scripts` was used in the test.
- The launcher never prints the environment or credentials; it inherits environment variables only to pass them to
  the native process.
- The binary is unsigned and not notarised. Gatekeeper may block it on a fresh machine. No system Gatekeeper
  setting was changed. Signing is a future release-engineering task.
- The npm package does not change ArgusOS path policy, approvals, routing or secret storage.
- The launcher uses Node only to start the binary. If Node is removed later, the vendored binary can still be run
  directly, but npm's shim needs Node.

## Update and removal

```bash
# Local tarball update
npm install -g ./hamzakhan2006-argusos-0.2.0.tgz

# Removal
npm uninstall -g @hamzakhan2006/argusos
```

Removing the package does not remove `ARGUS_HOME` / `~/Library/Application Support/ArgusOS`. There is no
auto-update channel.

## Limitations

1. macOS Apple Silicon only; no Linux or Windows binary.
2. Package is not published; the future registry command is documentation only.
3. Scope ownership/publish rights are unconfirmed.
4. Unsigned binary; no notarisation.
5. Node.js ≥18 is required for the npm-installed launcher.
6. BLAS/GPU/model work is not included; the CLI still needs a separately configured provider for real answers.
7. No postinstall download: the package never fetches a binary at install time, so a missing platform binary is a
   clear failure rather than a surprise download.

## Summary

The npm artifact is a genuine, locally built and locally tested native CLI distribution. It is **ready for an
owner-approved npm publish attempt**, subject to confirming scope ownership and adding signing for a production
release. It is **not publicly installable today**.
