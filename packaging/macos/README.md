# macOS packaging

## Build

```bash
cd apps/desktop
npm install
npm run tauri build
```

Outputs (paths relative to `target/release/bundle/`):

- `macos/ArgusOS.app` — application bundle
- `dmg/ArgusOS_0.2.0_aarch64.dmg` — disk image

For a quick unsigned binary used in benchmarks:

```bash
npx tauri build --no-bundle     # target/release/argus-desktop
```

## Current state

- The app builds and runs locally (v0.2 verified: cold start to window 664–672 ms; idle RSS ~102.6 MB; 0.0% CPU).
- The bundle is **unsigned and not notarised**. Gatekeeper will warn on first launch from a downloaded copy:
  right-click → Open, or `xattr -d com.apple.quarantine /Applications/ArgusOS.app`.
- No auto-update feed is configured.

## Signing (when a Developer ID is available)

1. `codesign --deep --force --options runtime --sign "Developer ID Application: …" ArgusOS.app`
2. `xcrun notarytool submit ArgusOS.dmg --keychain-profile <profile> --wait`
3. `xcrun stapler staple ArgusOS.app`

Tauri can do this automatically via `bundle.macOS.signingIdentity` and `APPLE_*` environment variables. This is not
enabled in the repository because no certificate is available.

## Data location

`~/Library/Application Support/ArgusOS/` (`config.json`, `argus.sqlite3`, `secrets/` is not used on macOS — Keychain
is). Removing the app does not remove this directory; delete it explicitly to erase user data.

## CLI distributions

The desktop app is not included in the npm package or the Docker image. For the headless CLI, see
`packages/npm/argusos/README.md` (local `darwin-arm64` tarball, not published) and `packaging/docker/README.md`
(headless container, not built in this environment).

## Requirements

- macOS 10.15+ (Tauri v2 minimum), tested on macOS 27.2.1 arm64.
- Intel is buildable from source but has not been tested here.
