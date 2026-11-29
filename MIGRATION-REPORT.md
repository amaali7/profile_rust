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
