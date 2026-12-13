# UI design system

ArgusOS's interface is built on the **Freebuff Pro UI** design foundation (MIT), audited before any screen was
written. This document records what was taken, what was changed and how to use it.

## 1. Audit of the source

| Item | Finding |
|---|---|
| Workspace | `~/Hamza/FREEBUFF/freebuff-pro-ui` (read-only; 505 MB incl. `node_modules`) |
| Package | `freebuff-pro-ui@1.0.0`, MIT (LICENSE © 2026 Hamza), React 19, TypeScript, Vite |
| Source files | 316 under `src/` (149 components, 29 motion, 14 effects, 68 3D, 21 theme, 6 hooks) |
| Token engine | `src/themes/helpers.ts` → `toCssVars()` emits `--fb-*` variables; `src/themes/scales.ts` holds `DEFAULT_SPACE`, `DEFAULT_TYPOGRAPHY`, `DEFAULT_BREAKPOINTS` |
| Presets | 11: `darkLuxury`, `linear`, `notion`, `tesla`, `vercel`, `github`, `stripe`, `apple`, `discord`, `cyberpunk`, `glassmorphism` |
| Docs | `docs/COMPONENTS.md`, `docs/ARCHITECTURE.md`, `design-system/*/MASTER.md`, `prompts/freebuff-master-prompt.txt` |
| Catalog search | `~/.config/opencode/freebuff-integration/ui/search_ui.py` (“dashboard”, “chat”, “command palette”, “empty state”, “sidebar”, “skeleton”) |

Selection criteria: professional density for an operating-system surface, strong dark identity, a credible light
counterpart, token-only visual language (cheap to render), and components that survive without animation libraries.

## 2. Selected themes

| Role | Freebuff preset | Why |
|---|---|---|
| Dark (default identity) | `darkLuxury` | matte graphite surfaces, electric-blue accent — reads as an OS, not a SaaS landing page |
| Light | `notion` | warm paper, calm blue accent; comfortable for daylight use |
| Reference only | `linear`, `tesla` | used to sanity-check density and accent restraint; not shipped |

ArgusOS **does not** ship the neon secondary (`#ff2d95`) from `darkLuxury`; it would break the “quiet instrument”
feel. That is the only intentional colour deviation.

## 3. Tokens

Implemented in `apps/desktop/src/styles/tokens.css` with the same names as Freebuff (`--fb-*`).

| Group | Tokens |
|---|---|
| Colour | `--fb-color-{primary,primary-hover,primary-active,primary-subtle,secondary,accent,background,surface,surface-alt,text,muted,border,success,warning,danger,info,on-primary,focus-ring}` |
| Space | `--fb-space-{3xs,2xs,xs,sm,md,lg,xl,2xl,3xl,4xl}` = 2,4,8,12,16,24,32,48,64,96 px |
| Type | `--fb-text-{display,h1,h2,h3,h4,body,body-sm,caption,code}`, `--fb-leading-*`, `--fb-tracking-*`, `--fb-weight-*` |
| Fonts | `--fb-font-{heading,body,mono}` — system stacks, **no webfont request** |
| Radius | `--fb-radius-{sm,md,lg,xl,full}` = 6,10,16,24 px, pill |
| Shadow | `--fb-shadow-{sm,md,lg,xl,glow}` |
| Motion | `--fb-anim-{default,fast,slow}` |
| Glass | `--fb-glass-{blur,opacity,border}` (used only for the sidebar/topbar) |
| Layout | `--fb-sidebar-w` 236 px, `--fb-sidebar-rail` 64 px, `--fb-topbar-h` 52 px, `--fb-content-max` 1180 px |

Dark values come from `darkLuxury`; light values from `notion`. Derived roles (`primary-hover`, `focus-ring`,
`primary-subtle`) are expressed with `color-mix()` so one palette produces consistent states.

## 4. Typography

- Heading: `Inter, SF Pro Display, -apple-system, …`; body: `Inter, SF Pro Text, …`; mono: `JetBrains Mono, SF Mono,
  ui-monospace, …`. If Inter is not installed the OS face is used — nothing is downloaded, which keeps the app fully
  offline.
- Scale: display `clamp(2rem,4vw,2.9rem)`; h1 `clamp(1.7rem,2.6vw,2.1rem)`; body `0.95rem`; caption `0.78rem`.
- Letter-spacing is tightened on headings (`-0.02em`) and widened (`0.08em`) only for uppercase labels.
- Body line-height 1.5; long-form excerpts 1.7; UI labels 1.15.

## 5. Layout

```
┌───────────┬─────────────────────────────────────┐
│ sidebar   │ topbar (drag region, 52 px)         │
│ 236/64 px ├─────────────────────────────────────┤
│ nav       │ content (max 1180 px, 32 px gutters)│
│ status    │ page header → cards → lists         │
└───────────┴─────────────────────────────────────┘
```

Grids: `grid-2/3/4` collapse at 1080/900/720 px. The chat layout is a 280 px list + fluid thread, collapsing to one
column below 900 px. Cards use 16 px radius, 1 px border, `shadow-sm`, and a border-only hover (no lift) to keep
re-renders cheap.

## 6. Components

| Component | Origin | Change |
|---|---|---|
| `Button` | Freebuff `components/ui/Button.tsx` | variant/size/`loading`; CSS transitions instead of framer-motion |
| `IconButton` | Freebuff icon-button pattern | 30 px target, required `label` |
| `Card`, `CardHead`, `Stat` | Freebuff `GlassCard` / dashboard cards | glass replaced by token surfaces; no pointer-tracking spotlight |
| `Badge` | `components/badge/Badge.tsx` | tones neutral/brand/success/warning/danger/info, optional dot |
| `Kbd` | `components/kbd/Kbd.tsx` | one flat keycap; `Shortcut` renders ⌘ vs Ctrl |
| `Input`, `Textarea`, `Select`, `Field` | Freebuff form patterns | ids via `useId`, `aria-invalid`, error/hint slot |
| `EmptyState` | `components/empty-state/EmptyState.tsx` | icon well + copy + action; `role="status"` |
| `Skeleton` | `components/ui/Skeleton.tsx` | shimmer that stops under `prefers-reduced-motion` |
| `Modal`, `ConfirmDialog` | Freebuff overlay foundation | Esc/backdrop close, focus moved into the panel |
| `CommandPalette` | `components/command-palette/CommandPalette.tsx` | screen jump + live FTS results + keyboard selection |
| `Notice` | Freebuff toast content | **inline, persistent** instead of a disappearing toast |
| `Sidebar`, `TopBar` | Freebuff `DashboardLayout` / `AnimatedSidebar` | static rail (no flyout animation), drag region |

New screens (Command Center, Neural Search, Projects, Agent Hub, Memory, Models, Activity, Settings) are composed
only from the components above plus layout primitives.

## 7. States

Every list has four states: **loading** (skeleton rows), **empty** (icon + explanation + next action), **error**
(inline `Notice` with the real message and a dismiss), **populated**. Row hover is a background change; selection is
`primary-subtle` plus a 2 px left indicator. Disabled controls use 50% opacity and `cursor: not-allowed`. Inline
success appears after saves (Settings) instead of a toast.

## 8. Accessibility

- Visible `:focus-visible` ring (2 px, `--fb-color-focus-ring`, 2 px offset) on every interactive element.
- Skip link to `#main`; single `<h1>` per screen; `aria-current="page"` on navigation.
- Palette: `role="dialog"`, arrow-key selection, Enter to run, Esc to close, focus restored on close.
- Chat transcript is `aria-live="polite"`; streaming is announced as text arrives (not via a separate status).
- Icons are `aria-hidden`; icon-only buttons carry `aria-label`.
- Contrast: text `#f2f4f8` on `#0b0b0d` ≈ 17:1; muted `#9aa3b2` on surface ≈ 6.9:1; light theme text `#37352f` on
  `#ffffff` ≈ 13:1. Status colours are not used as the only signal — badges carry text.
- All animation is disabled under `prefers-reduced-motion`.

## 9. Motion

Only three durations: 150 ms (hover/focus), 300 ms (theme-driven transitions), and the skeleton shimmer (1.6 s,
infinite, reduced-motion aware). No parallax, no spring physics, no particle fields. This is deliberate: the
interface should feel instant on a laptop that is also running a model.

## 10. Responsive behaviour

| Width | Behaviour |
|---|---|
| ≥ 1080 px | full sidebar, 4-up stats, two-column detail panels |
| 900–1080 px | 2-up stats, narrower chat list |
| ≤ 900 px | sidebar collapses to a 64 px rail (labels hidden), chat becomes one column |
| ≤ 720 px | all grids single column, page header stacks |

The rail is also user-collapsible on wide screens (persisted only for the session).

## 11. Verification performed

- `npm run typecheck` → 0 errors; `npm test` → 7/7; `npm run build` → 348 KB dist (97.3 KB JS gzip).
- Rendered and screenshotted every screen in **Brave** via the `surf-brave` MCP at 1496×809, dark theme (the same
  build that ships), plus the real Tauri window at 1280×840 (Retina capture) showing Settings.
- Checked: palette layout, empty/loading/error states, `⌘K` palette, search highlights, badge tones, focus rings,
  sidebar active state, badge/status redundancy in Activity.
- v0.2 additions verified: approval dialog (light + real dark window), Agent Hub broker panel, Settings retention
  preview + destructive confirm, Neural Search progress markup, and all eight screens in the real Tauri window via
  ⌘1–8 plus ⌘K palette.
- Known gap: no automated visual-regression suite (no DOM test runner wired); screenshots are manual evidence, not
  CI gates. Mobile-width QA was CSS-reviewed but not screenshot-verified at every breakpoint.
