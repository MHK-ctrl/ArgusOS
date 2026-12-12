# Third-party notices

ArgusOS application code is licensed under Apache-2.0 (see `LICENSE`). This file records the attribution required by
the design foundation and summarises the runtime dependencies.

## Design foundation — Freebuff Pro UI (MIT)

The design token structure, scale values and several component anatomies in `apps/desktop` are adapted from
**Freebuff Pro UI**, which is licensed under the MIT License:

```
MIT License

Copyright (c) 2026 Hamza

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Source: `/Users/rubinakhan/Hamza/FREEBUFF/freebuff-pro-ui` (read-only). See `UI_ASSET_MAP.md` for the exact list of
what was reused and adapted. No model weights, fonts, images or 3D assets were copied.

## Runtime dependencies (selected)

| Dependency | License | Used for |
|---|---|---|
| Tauri 2 | MIT OR Apache-2.0 | desktop shell |
| `reqwest` + `rustls` | MIT OR Apache-2.0 | OpenAI-compatible streaming |
| `rusqlite` / bundled SQLite | MIT (SQLite: public domain) | storage + FTS5 |
| `serde`, `serde_json` | MIT OR Apache-2.0 | IPC / persistence |
| `uuid` | Apache-2.0 OR MIT | identifiers |
| `walkdir` | MIT OR Unlicense | directory traversal |
| `thiserror` | MIT OR Apache-2.0 | error taxonomy |
| `clap` | MIT OR Apache-2.0 | CLI |
| React, React DOM | MIT | UI runtime |
| Vite | MIT | bundler |
| Vitest | MIT | frontend tests |
| `lucide-react` | ISC | icons |
| `@tauri-apps/api`, `plugin-dialog` | MIT OR Apache-2.0 | IPC + folder picker |
| TypeScript | Apache-2.0 | tooling |

This is a summary, not a complete transitive tree. Generate the authoritative list with:

```bash
cargo metadata --format-version 1 | jq -r '.packages[] | "\(.name) \(.version) \(.license // "UNKNOWN")"' | sort -u
cd apps/desktop && npx license-checker --summary   # optional; not installed by default
```

## Models

ArgusOS does not bundle, download or redistribute model weights. Any model you connect through a local or remote
provider is governed by **that model's** licence and terms, which are your responsibility to review.
