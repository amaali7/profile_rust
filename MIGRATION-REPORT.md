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
