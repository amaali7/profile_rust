# T5 — Layout and interaction polish

**Category:** visual-ui
**Status:** Done
**Task:** min-h-screen → h-dvh; trim hover:scale effects to a deliberate set; audit select-none on Button.

## 1. `min-h-screen` → `h-dvh` for full-height sections

`min-h-screen` uses the **100vh** unit, which on mobile browsers equals the *larger* layout viewport; when the URL bar / browser chrome appears or collapses, the section height jumps and the content "jumps" under the fold. Switching to **`min-h-dvh`** (dynamic viewport height) makes the section track the *visible* viewport, so content stays centered without a jump.

**Changed:**
- `src/pages/home.rs` — `#Home` section: `flex min-h-screen` → `flex min-h-dvh`
- `src/pages/education.rs` — `#Education` section: same change

Verified live: `#Home` and `#Education` compute `min-height: 624px` (`100dvh` on the test viewport). Other sections (`Experience`, `Skills`, `Info`) were unaffected — they use natural height with `py-20` padding, no change needed.

## 2. Trim `hover:scale` effects to a deliberate set

**Before:** `hover:scale`/`active:scale` transforms on ~8 elements, most of which are **not interactive**:

| Element | Clickable? | Action |
|---|---|---|
| Button `active:scale-[0.98]` | Yes — press feedback | **Kept** (intentional tap feedback) |
| Navbar logo `hover:scale-105` | Yes — links to www.amaali7.tech | **Kept** (deliberate link affordance) |
| Skill card `hover:scale-[1.02]` (skills.rs) | No | **Removed** |
| Experience card `hover:scale-[1.02]` (experience.rs) | No | **Removed** |
| Reference card `hover:scale-[1.02]` (info.rs) | No | **Removed** |
| Education code block `hover:scale-[1.02]` | No | **Removed** |
| SectionTitle `hover:scale-110` (experience.rs + info.rs) | No (an `<h1>`) | **Removed** (kept the color/theme hover) |

**Why:** `scale` is a **strong interactive affordance** — it signals "this thing does something if you click". Applying it to passive content (cards that don't link, a decorative code block, section headings) misleads users into expecting interaction, and the transform on hover causes the layout to shift/jitter as each card grows. The remaining set (button press feedback + the logo link) is the exact set of genuinely-interactive elements.

**Also:** `transition-all` on SectionTitles trimmed to `transition-colors` (only the color changes now, not `transform`).

## 3. Audit `select-none` on Button

`select-none` on the Button + `[-webkit-touch-callout:none]`:
- Prevents accidental selection of the label text while mouse-down is held (common for buttons).
- Suppresses the iOS long-hold "call out" context menu (Copy / Share) on a tap target.
- Matches the shadcn/ui / Radix convention this UI kit mirrors (also present on `navigation_menu.rs`).

**Conclusion:** **keep** — this is the correct, deliberate behavior for a genuine button control. No change required.

## Files changed

- `src/pages/home.rs` — `min-h-screen` → `min-h-dvh`
- `src/pages/education.rs` — `min-h-screen` → `min-h-dvh`; removed code-block `hover:scale-[1.02]` + `transition-transform`
- `src/pages/skills.rs` — removed `hover:scale-[1.02]` on skill card
- `src/pages/experience.rs` — removed card + SectionTitle `hover:scale`; `transition-all` → `transition-colors`
- `src/pages/info.rs` — removed card + SectionTitle `hover:scale`; `transition-all` → `transition-colors`
- `assets/tailwind.css` — auto-regenerated (added `min-h-dvh` utilities; `hover:scale-[1.02]` utilities no longer emitted)

## Verification

- `cargo check` and `cargo clippy`: clean.
- Live (dev server, computed styles):
  - `#Home`, `#Education`: `min-height = 100dvh`.
  - Remaining `scale` classes: navbar logo + 4× Button press feedback only.
  - Code block, skill/experience/reference cards: no transform on hover.
