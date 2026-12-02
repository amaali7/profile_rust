# Task 01 — Reduced-motion accessibility

- **Status**: implemented, pending final review
- **Category**: visual-ui + code-only
- **Files changed**:
  - `Cargo.toml` / `Cargo.lock` — added `web-sys = { version = "0.3", features = ["MediaQueryList"] }` (feature-unified with dioxus-web's `web-sys 0.3.x`; no new crate).
  - `src/pages/education.rs` — slideshow `use_interval` now advances only when `prefers-reduced-motion: no-preference` is true; falls back to the first slide otherwise, and reacts live to OS changes.
  - `tailwind.css` (source) — ferris-wheel rotation (`.wheel`, `.cabin img`) moved inside `@media (prefers-reduced-motion: no-preference)`; static wheel + upright cabins when reduced motion is set.
  - `assets/tailwind.css` (committed build) — same reduced-motion wrappers applied by hand to the committed v4.1.5 output to keep the diff minimal (local Tailwind is v4.3.5 and would rewrite the whole file).
- **Verification**:
  - `cargo check` — clean.
  - Reduced-motion block present in both `tailwind.css` and `assets/tailwind.css`; `.wheel` static fallback confirmed in built CSS.
- **Notes**: interval task still ticks (cheap); only the slide-advance is skipped under reduced motion, so a mid-session OS toggle resumes/pauses the slideshow live.
