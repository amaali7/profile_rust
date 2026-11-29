# Graph Report - profile-next  (2026-11-29)

## Corpus Check
- 27 files · ~15,887 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 8 file(s) not represented in the graph (top: .css 4, (none) 1, .toml 1)

## Summary
- 262 nodes · 425 edges · 20 communities (16 shown, 4 thin omitted)
- Extraction: 98% EXTRACTED · 2% INFERRED · 0% AMBIGUOUS · INFERRED: 10 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `2dd1883a`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- prelude
- lib.rs
- ButtonVariant
- sheet.rs
- navigation_menu.rs
- profile-dxh3452f8edfb0d2.js
- Project Status — `profile` (Abdallah Ali portfolio)
- BadgeVariant
- J
- package.json
- accordion.rs
- H
- MIGRATION-REPORT.md
- run
- profile
- createListener
- Y

## God Nodes (most connected - your core abstractions)
1. `J()` - 20 edges
2. `ButtonVariant` - 15 edges
3. `BadgeVariant` - 13 edges
4. `ButtonSize` - 11 edges
5. `run()` - 10 edges
6. `Button()` - 9 edges
7. `SheetDirection` - 8 edges
8. `f()` - 7 edges
9. `Card()` - 7 edges
10. `removeListener()` - 6 edges

## Surprising Connections (you probably didn't know these)
- `SheetClose()` --references--> `ButtonVariant`  [EXTRACTED]
  src/components/ui/sheet.rs → src/components/ui/button.rs
- `SheetClose()` --references--> `ButtonSize`  [EXTRACTED]
  src/components/ui/sheet.rs → src/components/ui/button.rs
- `NavigationMenu()` --calls--> `use_random_id_for()`  [INFERRED]
  src/components/ui/navigation_menu.rs → src/components/ui/hooks/use_random.rs
- `NavigationMenuItem()` --calls--> `use_random_id_for()`  [INFERRED]
  src/components/ui/navigation_menu.rs → src/components/ui/hooks/use_random.rs

## Import Cycles
- None detected.

## Communities (20 total, 4 thin omitted)

### Community 0 - "prelude"
Cohesion: 0.13
Nodes (20): Card(), CardAction(), CardContent(), CardDescription(), CardFooter(), CardHeader(), CardItem(), CardList() (+12 more)

### Community 1 - "lib.rs"
Cohesion: 0.12
Nodes (11): Info, App(), Route, SiteRoot, SiteRoot(), CodeField(), CodeValue(), Education() (+3 more)

### Community 2 - "ButtonVariant"
Cohesion: 0.07
Nodes (21): Button(), ButtonSize, Default, Icon, IconSm, IconXs, Lg, Sm (+13 more)

### Community 3 - "sheet.rs"
Cohesion: 0.12
Nodes (20): ITEMS, MobileNavLinks(), NavBar(), NavBarLogo(), Sheet(), SHEET_COUNTER, SheetBody(), SheetClose() (+12 more)

### Community 4 - "navigation_menu.rs"
Cohesion: 0.12
Nodes (14): COUNTER, generate_hash(), PREFIX, use_random_id(), use_random_id_for(), use_random_transition_name(), NavigationMenu(), NavigationMenuContent() (+6 more)

### Community 5 - "profile-dxh3452f8edfb0d2.js"
Cohesion: 0.12
Nodes (10): __destroy_into_raw(), free(), it(), removeBubblingListener(), removeIntersectionObserver(), removeListener(), removeNonBubblingListener(), removeResizeObserver() (+2 more)

### Community 6 - "Project Status — `profile` (Abdallah Ali portfolio)"
Cohesion: 0.29
Nodes (6): Build & deploy, Known quirks / notes, Project Status — `profile` (Abdallah Ali portfolio), Structure, Verification snapshot (post-migration), What this is

### Community 7 - "BadgeVariant"
Cohesion: 0.12
Nodes (14): Badge(), BadgeSize, Default, Lg, Sm, BadgeVariant, Accent, Default (+6 more)

### Community 8 - "J"
Cohesion: 0.18
Nodes (16): b(), bt(), d(), dt(), f(), ft(), G(), gt() (+8 more)

### Community 9 - "package.json"
Cohesion: 0.21
Nodes (11): dependencies, tailwindcss@^4.1.13, @tailwindcss/cli@^4.1.13, tw-animate-css@^1.4.0, scripts, css, css:build, type (+3 more)

### Community 10 - "accordion.rs"
Cohesion: 0.29
Nodes (9): Accordion(), ACCORDION_COUNTER, AccordionContent(), AccordionDescription(), AccordionHeader(), AccordionItem(), AccordionLink(), AccordionTitle() (+1 more)

### Community 11 - "H"
Cohesion: 0.25
Nodes (9): A(), C(), Et(), H(), l(), ot(), pt(), setAttributeInner() (+1 more)

### Community 12 - "MIGRATION-REPORT.md"
Cohesion: 0.25
Nodes (6): Baseline (gate before Phase 0) — 2026-11-29, Phase 0 — Tailwind v4 setup, Phase 1 — Theme: Rust/UI Orange preset + Victor Mono, Phase 2 — dioxus-ui components pasted in, Phase 3 — Page-by-page migration, Phase 4 — Layout standardization + responsive verification

### Community 13 - "run"
Cohesion: 0.29
Nodes (7): appendChildren(), loadChild(), pushRoot(), removeAllNonBubblingListeners(), run(), run_from_bytes(), update_memory()

### Community 16 - "createListener"
Cohesion: 0.29
Nodes (7): createIntersectionObserver(), createListener(), createResizeObserver(), handleIntersectionEvent(), handleResizeEvent(), hydrate(), hydrate_node()

### Community 17 - "Y"
Cohesion: 0.50
Nodes (5): at(), e(), S(), Y(), Z()

## Knowledge Gaps
- **35 isolated node(s):** `profile`, `Default`, `Secondary`, `Accent`, `Muted` (+30 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 94 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **4 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `ButtonVariant` connect `ButtonVariant` to `prelude`, `sheet.rs`?**
  _High betweenness centrality (0.050) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `J()` (e.g. with `bt()` and `dt()`) actually correct?**
  _`J()` has 5 INFERRED edges - model-reasoned connections that need verification._
- **What connects `profile`, `Default`, `Secondary` to the rest of the system?**
  _35 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `prelude` be split into smaller, more focused modules?**
  _Cohesion score 0.1310483870967742 - nodes in this community are weakly interconnected._
- **Why does `BadgeVariant` connect `BadgeVariant` to `prelude`, `lib.rs`?**
  _High betweenness centrality (0.043) - this node is a cross-community bridge._
- **Should `lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.11578947368421053 - nodes in this community are weakly interconnected._
- **Why does `ButtonSize` connect `ButtonVariant` to `sheet.rs`?**
  _High betweenness centrality (0.036) - this node is a cross-community bridge._