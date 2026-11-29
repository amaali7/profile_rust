# Project Status — `profile` (Abdallah Ali portfolio)

Updated: 2026-11-29 · Branch: current working tree (uncommitted changes present)

## What this is

Single-page portfolio / resume site for Abdallah Ali (Geospatial Software Engineer), built with **Dioxus 0.7.9** (web feature), styled with SCSS, deployed to `docs/` (GitHub Pages, `out_dir = "docs"` in `Dioxus.toml`).

## Structure

| Path | Role |
|---|---|
| `src/lib.rs` | `App` component: head metadata, navbar, all 5 page sections in order Home → Experience → Skills → Education → Info |
| `src/main.rs` | `dioxus::launch(App)` |
| `src/components/navbar.rs` | `NavBar` / `NavBarItem` (anchor links `#Home`, `#Experience`, …) |
| `src/pages/*.rs` | `Home`, `Experience`, `Skills`, `Education`, `Info` sections (~730 lines Rust total) |
| `style/*.scss` | Per-page + shared SCSS (`main.scss`, `mixin.scss`, `components/`) |
| `images/` | Logos & project images (rust, nix, dioxus, geosyntra, uofk, …) |
| `docs/` | Build output served by GitHub Pages |

## Current state

- **Last commit:** `0ef417f` — remove facebook and x links
- **Working tree:** 20 tracked files modified (+2008 / −1260), plus untracked: `GIS Resume 2026.pdf`, `GIS_Resume_2026.pdf`, `favicon.svg`, `images/geosyntra.svg`, `style/Skills.scss` (rename of deleted `style/Skilles.scss` — typo fix)
- **Recent work:** migrated from Leptos to Dioxus 0.7, TeX→Tokio image swap, English copy pass, ScaledHover effect, padding fixes, link cleanup, Skills.scss rename
- **Dependencies:** `dioxus 0.7.9`, `dioxus-sdk 0.7.0` (time), `tokio` — no router; all sections rendered on one page with anchor navigation

## Known quirks / notes

- Two identical resume PDFs at root: `GIS Resume 2026.pdf` and `GIS_Resume_2026.pdf` (duplicate, ~58 KB each) — likely one should be removed
- README is still the default Dioxus scaffold text, not project-specific
- `graphify-out/` did not exist before this update; graph built fresh
