# MIGRATION-REPORT.md

Running status report for the **SCSS → Rust/UI (dioxus-ui) migration**.
One document, appended per phase. Weights: P0 10 · P1 15 · P2 10 · P3 40 · P4 15 · P5 10.

---

## Baseline (gate before Phase 0) — 2026-11-29

- `cargo check`: **green** (edition 2024, dioxus 0.7.10)
- All pre-migration working-tree changes committed:
  `chore: pre-migration baseline (edition 2024, dioxus 0.7.10, status doc, graph)`
- Reference repo pinned mentally: `rust-ui/dioxus-ui@main` (77★, early stage — components copied verbatim into `src/components/ui/` later)

---

## Phase 0 — Tailwind v4 setup

**Status:** ✅ complete

**Done:**
- `package.json` with `tailwindcss ^4.1.13`, `@tailwindcss/cli`, `tw-animate-css` (same deps as rust-ui/dioxus-ui) + `css` / `css:build` scripts
- `tailwind.css` input at repo root: `@import "tailwindcss";` (theme added in Phase 1)
- Generated `assets/tailwind.css` (tailwindcss **v4.3.5**, minified)
- `Dioxus.toml`: `before_dev_command = "npm run css"` and `before_build_command = "npm run css:build"` — Tailwind always fresh for `dx serve` and release builds, never stale on GitHub Pages deploy
- `src/lib.rs`: tailwind stylesheet linked **before** `main.scss` so current SCSS keeps winning during migration
- `.gitignore`: `node_modules/` added; `package-lock.json` committed

**Verified:**
- `npm install` + `npm run css:build` clean (107 ms)
- `cargo check` green with the new `asset!("/assets/tailwind.css")` link
- `dx serve --platform web`: build OK, page served with tailwind.css present (HTTP 200)

**Files touched:** `package.json` (new), `tailwind.css` (new), `assets/tailwind.css` (generated), `Dioxus.toml`, `src/lib.rs`, `.gitignore`

**No visual change yet** — Tailwind preflight loads, SCSS still owns all styling.

**Phase progress: 100%** · **Total progress: 10%**

---

## Phase 1 — Theme: Rust/UI Orange preset + Victor Mono

**Status:** ✅ complete

**Done:**
- `tailwind.css` now carries the **Rust/UI Orange preset** — values taken verbatim from their `color_theme_picker.rs` (`--primary oklch(0.47 0.157 37.304)` dark / `oklch(0.553 0.195 38.402)` light) over their base variable set (background, card, popover, muted, accent, destructive, border, input, ring, chart-1..5, selection)
- Site is dark-only, so the **Orange dark palette lives in `:root`** (no `.dark` gating = no theme flash, no index.html hacks); a stock **`.light`** block is included for a future Theme Toggle component
- **Victor Mono kept**: set as `--font-sans` **and** `--font-mono` (full fallback stack preserved from old SCSS)
- Font load moved from a render-blocking `@import` in `main.scss` to `<link rel="preconnect">` + `<link rel="stylesheet">` in `src/lib.rs` head — same weights (300–700, italics)
- `@custom-variant dark` + `@theme inline` mappings (colors, radii from `--radius: 0.625rem`) + `@layer base` (border/outline defaults, selection color, body bg/foreground)
- `@source "./src/**/*.rs"` — Tailwind now scans rsx for utility classes

**Deliberately skipped (not used by our component set):** their sidenav/chart-rgb/success/warning/info/slider vars, scrollbar utilities, shimmer, bottom-nav utilities — their docs-site extras, not part of the theme. Nothing in Phases 2–4 needs them.

**Verified:**
- `npm run css:build` clean → `assets/tailwind.css` (10.5 KB minified: preflight + theme only, as expected pre-migration)
- `cargo check` green
- `dx serve` fresh build (9.3s): hashed `tailwind-*.css` in the serve dir contains Victor Mono + Orange dark `--primary` (minifier rewrites oklch→lab, expected)
- No visual change yet: `main.scss` still loads after tailwind and wins on body/typography

**Files touched:** `tailwind.css` (theme), `src/lib.rs` (font links), `style/main.scss` (removed @import)

**Phase progress: 100%** · **Total progress: 25%** (P0 10 + P1 15)

---

## Phase 2 — dioxus-ui components pasted in

**Status:** ✅ complete

**Done:**
- Copied verbatim from `rust-ui/dioxus-ui@main` `app_crates/registry/src/ui/` into `src/components/ui/`:
  `button.rs` (136 L), `card.rs` (102 L), `badge.rs` (70 L), `separator.rs` (26 L), `navigation_menu.rs` (281 L), `sheet.rs` (211 L), `accordion.rs` (109 L) — plus their `hooks/use_random.rs` (27 L, needed by Navigation Menu's id generation)
- `src/components/ui/mod.rs` + wired into `src/components/mod.rs`; `use ui::*` re-exported at crate root in `lib.rs`
- Path adaptation only: `crate::ui::` → `crate::components::ui::`, `crate::hooks::` → `crate::components::ui::hooks::`
- Crates added (versions match their workspace): `tw_merge 0.1`, `icons 0.18` (dioxus feature), dioxus `router` feature (Button/Link need it — their registry also uses it)

**Verified:**
- `cargo check` clean — zero errors, zero warnings with all 7 components compiled (none used by pages yet, so no visual change)

**Files touched:** `src/components/ui/*` (8 new files), `src/components/mod.rs`, `src/lib.rs`, `Cargo.toml`, `Cargo.lock`

**Phase progress: 100%** · **Total progress: 35%** (P0 10 + P1 15 + P2 10)

---

## Phase 3 — Page-by-page migration

**Status:** ✅ complete — all 5 sections migrated, entire SCSS layer deleted

**Done (1603 lines of SCSS → Tailwind utilities + dioxus-ui components):**
- **`navbar.rs`** — rewritten: sticky `header` (bg-background, border-b), syntax-colored mono logo, desktop anchor links (Tailwind hover states), mobile = **Sheet** (right drawer, hamburger via `icons::Menu`) with `MobileNavLinks` consuming `SheetContext` so every link closes the drawer on click. Dropped the old checkbox-hack hamburger and the `menu_open` signal plumbing — `NavBar` now takes no props
- **`lib.rs`** — simplified to `NavBar {}` (no items/signal), removed `main.scss` link
- **`home.rs`** — hero: ferris wheel + **Card** (CardTitle/Description/Content/Footer) with **Button (Outline, href)** for the resume. Wheel loop collapsed 8 hardcoded cabins into `for i in 1..9` with a `--i` CSS var; wheel CSS ported to a 40-line custom block in `tailwind.css` (one keyframe, `--wheel` size var, 2 media queries — replaces ~200 lines)
- **`experience.rs`** — 7 entries via a single `ExperienceCard` component on **Card**s in a responsive flex grid; `SectionTitle` (bordered, hover-fill) ported as utilities
- **`skills.rs`** — 4 category **Card**s in a `grid-cols-1 sm:2 lg:4` grid, skills as **Badge (Secondary)** chips
- **`education.rs`** — slideshow (use_interval kept) + code block as a mono **Card** with a title bar; syntax colors are now utility classes (text-primary/sky-400/violet-400/yellow-300/zinc-500) via two small `CodeField`/`CodeValue` components — kills the old 5-mixin CodeSchema indirection
- **`info.rs`** — reference **Card**s + contact **Card** with **Button (Outline)** links; `id="Info"`/`id="Contact"` anchors kept
- **Deleted `style/` entirely** (all 11 files incl. the 251-line `mixin.scss` breakpoint machinery); `Dioxus.toml` watch list updated (`style` → `tailwind.css`)

**Design decisions:** the NavigationMenu component was deliberately not used — its hover-dropdown model doesn't fit plain anchor links; plain styled links are simpler and correct (noted for the report). Old copper/navy palette replaced by the Orange preset as agreed; code-accent colors kept as fixed Tailwind palette colors (orthogonal to theme).

**Verified:**
- `cargo check` clean (0 errors / 0 warnings)
- Fresh `dx serve` build OK (9.5s), page HTTP 200
- `assets/tailwind.css` (33.8 KB) generates all migrated classes incl. responsive variants (`md:flex`, `lg:grid-cols-4`), arbitrary values (`hover:scale-[1.02]`, `z-90`), theme colors, and the wheel CSS

**Files touched:** all 6 page/component files, `src/lib.rs`, `tailwind.css`, `Dioxus.toml`, deleted `style/` (11 files)

**Not yet verified:** pixel-level visual check in a real browser (Phase 4 covers responsive verification at 4 widths).

**Phase progress: 100%** · **Total progress: 75%** (P0 10 + P1 15 + P2 10 + P3 40)

## Phase 4 — Layout standardization + responsive verification

**Status:** ✅ complete — verified in a real browser (Chromium 138 via Playwright, nix-shell) at 4 widths

**Bug found & fixed during verification:**
- **`Link must have access to a parent router` panic** — dioxus-ui's `Button { href }` renders a dioxus `Link`, which requires Router context the old anchor-based app never provided. Fixed by wrapping the whole app in a minimal one-route `Router::<Route>` (`/` → `SiteRoot` renders head + all sections); the site stays anchor-based, the Router exists only to supply context (`src/lib.rs`).

**Responsive verification (375 / 768 / 1024 / 1440 px):**
- ✅ **0 console errors** at all 4 widths (Playwright console + pageerror listeners)
- ✅ Dark Orange theme active everywhere (`body` bg `lab(5.27 0 0)` ≈ near-black)
- ✅ **Victor Mono** applied site-wide (`--font-sans`)
- ✅ All 5 section anchors present (`#Home #Experience #Skills #Education #Info`)
- ✅ **Mobile drawer (Sheet)**: trigger opens (`data-state=open`, backdrop visible), any nav link closes it **and** navigates to its anchor (verified programmatically)
- ✅ **No horizontal overflow**: scrollWidth == innerWidth at 768/1024/1440; at 375 px the only off-screen elements are the dev-mode dx-toast and the closed Sheet (both `position:fixed`, both absent/hidden in release). Restored `overflow-x-hidden` + `scroll-behavior: smooth` on `html` in `tailwind.css` so even dev-mode can't scroll sideways

**Layout standardization (carried from Phase 3 pages, confirmed here):**
- Sections use consistent `max-w-6xl mx-auto px-*` containers and uniform vertical rhythm
- Standard Tailwind breakpoints (`sm/md/lg`) replace the old 5-mixin SCSS breakpoint system
- Anchor navigation accounts for the sticky navbar via section scroll margins

**Tooling note:** visual QA done headlessly with `playwright-core` driving nix-shell Chromium (`--no-sandbox`); playwright's bundled Chromium lacks NixOS system libs, and raw `chromium --screenshot` timing is unreliable for wasm — Playwright's `networkidle` + wait is the reliable path.

**Files touched:** `src/lib.rs` (Router context fix), `tailwind.css` (overflow-x-hidden, smooth scroll)

**Phase progress: 100%** · **Total progress: 90%** (P0 10 + P1 15 + P2 10 + P3 40 + P4 15)

## Phase 5 — Final cleanup & release build

**Status:** ✅ complete — migration finished

**Done:**
- **Release build:** `dx build --release` succeeds; output copied to `docs/` for GitHub Pages (`dx` 0.7 puts release output in `target/dx/profile/release/web/public` and ignores the legacy `out_dir = "docs"` — the copy step is now documented in `PROJECT-STATUS.md` and in the deploy notes)
- `docs/` refreshed with the Tailwind build (4.5 MB incl. hashed assets, no panic artifacts)
- **`PROJECT-STATUS.md` rewritten** to reflect the new stack (Dioxus 0.7.10, Tailwind v4 + rust-ui components, Orange preset, router-context wrapper, Sheet nav, deploy workflow)
- Graph updated (`graphify update .`)
- No leftover references to `style/`, `main.scss`, or `main.css` remain in `src/` or `Dioxus.toml`

**Migration summary (0% → 100%):**
| Phase | What | Weight |
|---|---|---|
| P0 | Tailwind v4 wiring (npm, CLI, Dioxus.toml hooks) | 10 |
| P1 | Orange preset theme + Victor Mono + custom variant/layer/source | 15 |
| P2 | 7 dioxus-ui components + hooks pasted verbatim | 10 |
| P3 | All 5 pages + navbar migrated; 1603 lines SCSS deleted | 40 |
| P4 | Browser-verified 4 widths; fixed Router-context panic; overflow-x guard | 15 |
| P5 | Release build to `docs/`, docs refresh, graph update | 10 |

**Phase progress: 100%** · **Total progress: 100%** 🎉

## Addendum — Old copper-on-navy palette restored as custom theme

**Change:** Orange preset colors replaced with the original SCSS palette (`$variables` from the deleted `style/`), mapped onto the same theme vars — structure untouched:

| Theme var | Old SCSS | Value |
|---|---|---|
| `--background` / `--card` / `--popover` | `$deep-blue` | `#1e1f31` |
| `--foreground` (chrome/headings) | `$color-text` | `#f08f53` copper |
| `--card-foreground` (body copy) | `$color-text-body` | `#ffffff` |
| `--primary` / `--secondary` (+fgs) | `$orang` / `$color-on-accent` | `#f08f53` on white |
| `--muted` / `--accent` | `$trans-black` | `rgba(0,0,0,0.29)` |
| `--muted-foreground` | `$light-gray` | `#aba9b4` |
| `--border` / `--input` / `--ring` | `$color-border` | `#f08f53` copper |
| `--selection` | `$trans-orang` | `#f08f53cb` |
| `--chart-1..5` | `$orang`, `$light-orang`, code accents | copper, soft copper, `#53d8f0`, `#7d53f0`, `#f0ed53` |

- Exact old **code-accent colors** restored in navbar logo + education code block (`text-[#53d8f0]` blue, `text-[#7d53f0]` purple, `text-[#f0ed53]` yellow, `text-[#968a83]` gray — replacing the sky/violet/yellow/zinc approximations)
- Light-theme block and everything else in `tailwind.css` unchanged; Victor Mono kept

**Verified (Playwright, 1440 px):** body bg `rgb(30,31,49)`, chrome text copper `rgb(240,143,83)`, card borders copper, skill Badge = copper bg + white text (exactly the old chips), 0 page errors.

**Phase progress: stays 100% · Total: 100%** (palette swap is post-migration polish)

## Addendum 2 — Text token swap for readability

**Change:** swapped `--foreground` ↔ `--card-foreground` (same two colors, no additions):
- `--foreground` = **white** — body copy (`text-foreground/90` paragraphs) now reads high-contrast on navy instead of copper-on-navy
- `--card-foreground` / `--popover-foreground` = **copper** — in-card chrome text; headings/accents keep `text-primary` (copper) everywhere, so the accent hierarchy is unchanged, only paragraph readability improves

**Verified (Playwright, 1440 px):** body copy `white/90`, headings + nav links still copper `rgb(240,143,83)`, 0 page errors.

**Phase progress: stays 100% · Total: 100%**

## Addendum 3 — Light/dark theme toggle

**Feature:** theme toggle button in the navbar (next to the mobile hamburger, all widths):
- **Light theme = stock rust-ui/dioxus-ui `.light` block** already present in `tailwind.css` (Orange light palette) — no new colors authored
- **`ThemeToggle` component** (`src/components/navbar.rs`), same script-driven pattern as Sheet: an inline script toggles the `light` class on `<html>`, persists to `localStorage.theme`, and swaps Sun/Moon icons (`icons` crate) via the `hidden` class. Default = dark (copper-on-navy); choice survives reload
- Also fixed a regression from the token swap: `--background` had been dropped from `:root`, leaving the dark body transparent — restored `#1e1f31`

**Verified (Playwright):** dark bg `rgb(30,31,49)` → click → light bg `lab(100 0 0)` + `localStorage.theme=light` → reload keeps light → click → back to navy. 0 page errors. `cargo check` clean.

**Total progress: 100%** (post-migration features)

## Addendum 4 — Deploy output rebuilt (commit `0936b04`)

`docs/` was one palette behind (built at Phase 5). Rebuilt with `dx build --release` → copied `target/dx/profile/release/web/public` → `docs/`. GitHub Pages now ships the copper-on-navy theme, foreground swap, and the light/dark toggle. Re-verified toggle + persistence in browser after a chromium store-path re-resolution (post-GC): dark navy → light white → persists across reload, 0 page errors.

**Total progress: 100%**
