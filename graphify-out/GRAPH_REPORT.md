# Graph Report - profile-next  (2026-11-29)

## Corpus Check
- 15 files · ~11,426 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 17 file(s) not represented in the graph (top: .scss 10, .css 2, (none) 1)

## Summary
- 159 nodes · 250 edges · 17 communities (10 shown, 7 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 9 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `0ef417f0`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- BaseInterpreter
- lib.rs
- WebDioxusChannel
- AGENTS.md
- __wbg_get_imports
- profile-dxh93721de9ad2d297f.js
- Project Status — `profile` (Abdallah Ali portfolio)
- addToExternrefTable0
- getUint8ArrayMemory0
- JSOwner
- __wbg_init
- setAttributeDefault1
- Development
- profile

## God Nodes (most connected - your core abstractions)
1. `__wbg_get_imports()` - 29 edges
2. `BaseInterpreter` - 23 edges
3. `RawInterpreter` - 12 edges
4. `WebDioxusChannel` - 10 edges
5. `_assertNum()` - 7 edges
6. `WeakDioxusChannel` - 6 edges
7. `Channel` - 5 edges
8. `JSOwner` - 5 edges
9. `Project Status — `profile` (Abdallah Ali portfolio)` - 5 edges
10. `setAttributeDefault()` - 4 edges

## Surprising Connections (you probably didn't know these)
- `__wbg_get_imports()` --calls--> `RawInterpreter`  [EXTRACTED]
  docs/assets/profile-dxh93721de9ad2d297f.js → docs/assets/profile-dxh93721de9ad2d297f.js  _Bridges community 0 → community 4_
- `__wbg_get_imports()` --calls--> `setAttributeInner1()`  [EXTRACTED]
  docs/assets/profile-dxh93721de9ad2d297f.js → docs/assets/profile-dxh93721de9ad2d297f.js  _Bridges community 11 → community 4_
- `__wbg_get_imports()` --calls--> `WebDioxusChannel`  [EXTRACTED]
  docs/assets/profile-dxh93721de9ad2d297f.js → docs/assets/profile-dxh93721de9ad2d297f.js  _Bridges community 2 → community 4_
- `__wbg_get_imports()` --calls--> `getStringFromWasm0()`  [EXTRACTED]
  docs/assets/profile-dxh93721de9ad2d297f.js → docs/assets/profile-dxh93721de9ad2d297f.js  _Bridges community 8 → community 4_
- `__wbg_get_imports()` --calls--> `getDataViewMemory0()`  [EXTRACTED]
  docs/assets/profile-dxh93721de9ad2d297f.js → docs/assets/profile-dxh93721de9ad2d297f.js  _Bridges community 7 → community 4_

## Import Cycles
- None detected.

## Communities (17 total, 7 thin omitted)

### Community 1 - "lib.rs"
Cohesion: 0.10
Nodes (10): NavBar(), NavBarButton(), NavBarItem(), NavBarLogo(), App(), Education(), Experience(), Home() (+2 more)

### Community 2 - "WebDioxusChannel"
Cohesion: 0.14
Nodes (4): Channel, DioxusChannel, WeakDioxusChannel, WebDioxusChannel

### Community 3 - "AGENTS.md"
Cohesion: 0.12
Nodes (15): Assets, Async, Components, Context API, Dioxus Dependency, Errors, Fullstack, Hydration (+7 more)

### Community 4 - "__wbg_get_imports"
Cohesion: 0.18
Nodes (15): _assertBigInt(), _assertBoolean(), _assertNum(), debugString(), get_select_data(), isLikeNone(), logError(), makeClosure() (+7 more)

### Community 5 - "profile-dxh93721de9ad2d297f.js"
Cohesion: 0.23
Nodes (11): cachedTextDecoder, cachedTextEncoder, EXPECTED_RESPONSE_TYPES, importMeta, isBoolAttr(), setAttributeDefault(), setAttributeInner(), truthy() (+3 more)

### Community 6 - "Project Status — `profile` (Abdallah Ali portfolio)"
Cohesion: 0.33
Nodes (5): Current state, Known quirks / notes, Project Status — `profile` (Abdallah Ali portfolio), Structure, What this is

### Community 7 - "addToExternrefTable0"
Cohesion: 0.40
Nodes (5): addToExternrefTable0(), getArrayJsValueFromWasm0(), getDataViewMemory0(), handleError(), passArrayJsValueToWasm0()

### Community 8 - "getUint8ArrayMemory0"
Cohesion: 0.40
Nodes (5): decodeText(), getArrayU8FromWasm0(), getStringFromWasm0(), getUint8ArrayMemory0(), passStringToWasm0()

### Community 10 - "__wbg_init"
Cohesion: 0.50
Nodes (4): initSync(), __wbg_finalize_init(), __wbg_init(), __wbg_load()

### Community 11 - "setAttributeDefault1"
Cohesion: 0.67
Nodes (4): isBoolAttr1(), setAttributeDefault1(), setAttributeInner1(), truthy1()

## Knowledge Gaps
- **1 isolated node(s):** `profile`
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 49 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `BaseInterpreter` connect `BaseInterpreter` to `profile-dxh93721de9ad2d297f.js`?**
  _High betweenness centrality (0.139) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `__wbg_get_imports()` (e.g. with `_ZN12wasm_bindgen7convert8closures1_1_6invoke17he45b9b4dbdcd1438E()` and `_ZN12wasm_bindgen7convert8closures1_6invoke17h098a824e8526bef5E()`) actually correct?**
  _`__wbg_get_imports()` has 5 INFERRED edges - model-reasoned connections that need verification._
- **What connects `profile` to the rest of the system?**
  _1 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `BaseInterpreter` be split into smaller, more focused modules?**
  _Cohesion score 0.11088709677419355 - nodes in this community are weakly interconnected._
- **Why does `RawInterpreter` connect `BaseInterpreter` to `__wbg_get_imports`, `profile-dxh93721de9ad2d297f.js`?**
  _High betweenness centrality (0.062) - this node is a cross-community bridge._
- **Should `lib.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.10317460317460317 - nodes in this community are weakly interconnected._
- **Why does `WebDioxusChannel` connect `WebDioxusChannel` to `__wbg_get_imports`, `profile-dxh93721de9ad2d297f.js`?**
  _High betweenness centrality (0.047) - this node is a cross-community bridge._