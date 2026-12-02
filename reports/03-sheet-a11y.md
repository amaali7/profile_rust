# Task 03 — Sheet dialog accessibility

- **Status**: implemented, pending final review
- **Category**: code-only
- **Files changed**:
  - `src/components/ui/sheet.rs` — the mobile navigation Sheet is now a proper modal dialog:
    - `SheetContent` emits `role="dialog"`, `aria-modal="true"`, `tabindex="-1"`, and an `aria-hidden="true"` that toggles to `false` on open (so the closed, off-screen drawer is never announced/focusable by AT).
    - `aria-labelledby` targets a stable, per-sheet id (`{sheet_id}_title`) that `SheetTitle` now emits, so assistive tech gets a dialog name from the visible "Profile" heading.
    - The backdrop is `aria-hidden="true"`.
    - The close (`X`) button got `tabindex="-1"` — it is deliberately excluded from tab order (the sheet already has close affordances for mouse: the `X` and a visible close affordance on every SheetClose); keyboard users close via `Escape`.
    - The sheet's inline `setup` script now, on open, moves focus into the panel (first focusable: link, button, etc., or the panel itself), restores focus to the trigger on close, traps Tab/Shift+Tab inside the sheet (wrapping between first and last focusable), and keeps the existing `Escape`-to-close behavior.
- **Verification**:
  - `cargo check` — clean. `cargo clippy` — clean.
  - Live check via `dx serve` (Playwright, 390×844 mobile viewport): `role=dialog`, `aria-modal="true"`, `aria-labelledby=sheet_0_title` (matches on-screen `h2` "Profile"), `aria-hidden` flips `true→false` on open and back on close, `data-state` tracks open/closed, backdrop `aria-hidden=true`; focus enters the panel on open, Shift+Tab wraps first→last (`#Info`), `Escape` closes and restores focus to the "Open navigation menu" trigger.
- **Notes**: The sheet remains incremental/progressive: it is script-driven (same pattern as the theme toggle, no Rust signal state), so no component re-render is triggered on open/close. The focus trap intentionally only operates while `data-state="open"` so it never interferes with page focus once the drawer is closed.
