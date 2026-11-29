# Project Status — `profile` (Abdallah Ali portfolio)

Updated: 2026-11-29 · Post rust-ui/dioxus-ui migration (see `MIGRATION-REPORT.md`)

## What this is

Single-page portfolio / resume site for Abdallah Ali (Geospatial Software Engineer), built with **Dioxus 0.7.10** (web + router features), styled with **Tailwind CSS v4 + rust-ui/dioxus-ui components (Orange preset)**, deployed to `docs/` (GitHub Pages).

## Structure

| Path | Role |
|---|---|
| `src/lib.rs` | One-route `Router` (supplies context for dioxus-ui `Link`s) → `SiteRoot`: head metadata, navbar, all 5 sections Home → Experience → Skills → Education → Info |
| `src/main.rs` | `dioxus::launch(App)` |
| `src/components/navbar.rs` | `NavBar`: sticky header, desktop anchor links, mobile Sheet drawer (`MobileNavLinks` close the drawer via `data-sheet-close`) |
| `src/components/ui/` | rust-ui/dioxus-ui components (button, card, badge, separator, sheet, accordion, navigation_menu) + `hooks/use_random` |
| `src/pages/*.rs` | `Home`, `Experience`, `Skills`, `Education`, `Info` sections on Card/Button/Badge |
| `tailwind.css` | Tailwind v4 input: Orange preset theme (dark-only site), Victor Mono as `--font-sans`/`--font-mono`, ferris-wheel custom CSS |
| `images/` | Logos & project images (rust, nix, dioxus, geosyntra, uofk, …) |
| `docs/` | Build output copied from `target/dx/profile/release/web/public` and committed for GitHub Pages |

## Build & deploy

- Dev: `dx serve` (runs `npm run css` first via `before_dev_command`)
- Release: `dx build --release`, then `cp -r target/dx/profile/release/web/public docs` (dx 0.7 ignores `out_dir = "docs"`, so copy manually)
- Deploy: push; GitHub Pages serves `docs/`

## Verification snapshot (post-migration)

- Playwright (nix-shell Chromium) at 375/768/1024/1440 px: 0 console errors, dark Orange theme, Victor Mono, all sections, mobile Sheet open/close + navigate verified, no horizontal scroll
- `cargo check` clean

## Known quirks / notes

- Two identical resume PDFs at root: `GIS Resume 2026.pdf` and `GIS_Resume_2026.pdf` (duplicate) — one should be removed
- README is still the default Dioxus scaffold text, not project-specific
- `base_path` in `Dioxus.toml` is commented out: the site must deploy at a domain root (`username.github.io/`), not a subpath, or asset paths break
