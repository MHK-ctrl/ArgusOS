# UI asset map

Where every visual decision came from, and what was deliberately left behind.

**Source workspace:** `/Users/rubinakhan/Hamza/FREEBUFF/freebuff-pro-ui`
**Status of the source:** read-only, **unmodified**. No files were added, edited, renamed or deleted there. Nothing
was installed into it. Its `node_modules`, `dist`, `.git` and caches were not copied into ArgusOS.

## 1. Files inspected

| Path (in the Freebuff workspace) | What it provided |
|---|---|
| `package.json`, `README.md` | version, MIT licence, peer dependencies, script expectations |
| `LICENSE` | MIT, © 2026 Hamza |
| `docs/COMPONENTS.md`, `docs/ARCHITECTURE.md`, `docs/component-manifest.json` | component inventory, canonical vs legacy status, known overlay gaps |
| `src/themes/types.ts` | `ThemeColors`, `ThemeSpace`, `ThemeTypography`, `ThemeRadii`, `ThemeShadows`, `ThemeAnimations` |
| `src/themes/helpers.ts` | `CSS_PREFIX = '--fb'`, `DEFAULT_FONTS`, `DEFAULT_RADII`, `DEFAULT_ANIMATIONS`, `toCssVars()`, `applyTheme()` |
| `src/themes/scales.ts` | `DEFAULT_SPACE`, `DEFAULT_TYPOGRAPHY`, `DEFAULT_BREAKPOINTS`, colour maths |
| `src/themes/presets/darkLuxury.ts` | dark palette values (shipped) |
| `src/themes/presets/notion.ts` | light palette values (shipped) |
| `src/themes/presets/linear.ts`, `tesla.ts` | density/restraint reference only |
| `src/components/ui/Button.tsx` | variant/size model, magnetic/tilt options (not adopted) |
| `src/components/cards/GlassCard.tsx` | card structure and sheen idea (glass not adopted) |
| `src/components/badge/Badge.tsx` | tone/variant model |
| `src/components/kbd/Kbd.tsx` | keycap sizing |
| `src/components/empty-state/EmptyState.tsx`, `ErrorState.tsx` | empty/error anatomy, `role="status"` |
| `src/components/ui/Skeleton.tsx` | shimmer + reduced-motion behaviour |
| `src/components/ai/ChatUI.tsx`, `MessageBubble.tsx`, `AISearchBar.tsx` | chat/bubble conventions (rewritten, see below) |
| `src/components/command-palette/CommandPalette.tsx` | grouped, keyboard-driven command surface |
| `src/components/layout/DashboardLayout.tsx`, `AnimatedSidebar.tsx` | sidebar/header/content shell |
| `src/components/toast/index.ts` | toast queue concept (replaced with inline notices) |
| `design-system/aura-ai/MASTER.md`, `design-system/testapp/MASTER.md` | spacing/shadow/component conventions |
| `prompts/freebuff-master-prompt.txt` | house design prompt, for tone and rules |
| `scripts/check-contrast.mjs`, `check-overlay.mjs` | how the library validates contrast and overlays (read, not run against ArgusOS) |

Catalog searches run (`~/.config/opencode/freebuff-integration/ui/search_ui.py`): `dashboard`, `chat`,
`command palette`, `empty state`, `sidebar`, `skeleton`, and a broad query that returned no results.

## 2. Reused as-is (values and structure)

| Asset | Where it landed |
|---|---|
| Spacing scale (`DEFAULT_SPACE`) | `apps/desktop/src/styles/tokens.css` |
| Typography scale, leading, tracking, weights | same |
| Breakpoints (640/768/1024/1280/1536) | same, plus app-specific media queries |
| Radius scale, shadow scale, motion timings | same |
| `--fb-*` variable naming | same, extended with `--fb-layout` metrics |
| `darkLuxury` colour values | dark theme block |
| `notion` colour values | light theme block |
| System font stacks | `--fb-font-*` (no webfont download) |

## 3. Adapted (re-implemented in ArgusOS style)

| Freebuff component | ArgusOS component | What changed |
|---|---|---|
| `ui/Button.tsx` | `components/Button.tsx` | removed framer-motion magnetic/tilt; added `loading` + spinner; CSS-only transitions |
| `cards/GlassCard.tsx` | `components/Card.tsx` | token surfaces instead of backdrop blur; no cursor spotlight |
| `badge/Badge.tsx` | `components/Badge.tsx` | kept tones; added dot + text (never colour-only) |
| `kbd/Kbd.tsx` | `components/Kbd.tsx` + `Shortcut` | platform-aware ⌘/Ctrl rendering |
| `empty-state/EmptyState.tsx` | `components/EmptyState.tsx` | icon well, compact mode, action slot |
| `ui/Skeleton.tsx` | `components/EmptyState.tsx` (`Skeleton`, `LoadingRows`) | shared shimmer keyframe, bounded row helper |
| `command-palette/CommandPalette.tsx` | `components/CommandPalette.tsx` | sections + live FTS results + file hits |
| `ai/ChatUI.tsx`, `MessageBubble.tsx` | `screens/CommandCenter.tsx` | one bubble component with role variants; citations as chips; no avatar imagery |
| `layout/DashboardLayout.tsx`, `AnimatedSidebar.tsx` | `components/Sidebar.tsx`, `TopBar.tsx` | static rail, no expand animation, drag region for the Tauri window |
| `toast/*` | `components/Notice.tsx` | persistent inline notices (a toast that vanishes is hostile for security messages) |
| overlay foundation | `components/Modal.tsx` | smaller scope: Esc/backdrop/focus-return, one dialog at a time |

## 4. Excluded — and why

| Excluded | Reason |
|---|---|
| `src/visual/3d/*` (68 files), `@react-three/*`, `three` | unnecessary GPU cost for an OS shell; adds ~600 KB+ runtime |
| `src/visual/effects/*` (aurora, particle, cursor spotlight) | continuous animation contradicts the idle-CPU budget |
| `src/visual/motion/*` (29 files) and `framer-motion` | three CSS durations cover every transition used; removes a large dependency |
| `src/components/charts/*` and `recharts` | no chart is required in v0.1; stats are text |
| `src/templates/*` (9 landing pages) | marketing pages, not application UI |
| `hero-ui-ux/` | nested design exploration, not part of the shipped library |
| `src/App.tsx` showcase (805 lines) | demo surface |
| `node_modules/`, `dist/`, `.git/`, caches | build artifacts; not copied (505 MB workspace) |
| `docs/overlay-*` | describes limitations of a subsystem ArgusOS does not use |
| `prompts/*` executed | prompt read for guidance only; nothing was executed |
| `scripts/*.mjs` run against ArgusOS | they validate the library's own overlay/contrast assumptions; ArgusOS ships its own token values |

## 5. New, ArgusOS-specific

- `lib/screens.ts` — navigation model (8 sections, keyboard order).
- `components/Field.tsx` — label/hint/error wiring with generated ids.
- `components/Notice.tsx` — inline status + `PageHeader`.
- `styles/app.css` — full layout system: shell, sidebar, topbar, cards, chat, search, palette, responsive rules.
- All eight screens, the runtime event bridge and the read-only browser preview.

## 6. Licence & attribution

Freebuff Pro UI is MIT © 2026 Hamza. The MIT notice is reproduced in
[`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) and applies to the adapted token values and component anatomy.
No ArgusOS source file claims to be the original; deviations are documented above. ArgusOS application code is
Apache-2.0.

## 7. Verification

Every path in this document was checked on disk before writing. The source workspace was confirmed unmodified by
running `git -C /Users/rubinakhan/Hamza/FREEBUFF/freebuff-pro-ui status --porcelain` **after** the ArgusOS
screenshots were taken (output recorded in the final engineering report).
