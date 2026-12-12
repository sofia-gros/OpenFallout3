# S2-VV-41 — fix row 00ac5c50 (GetViewerStrings) in bsstrippsysdata.cpp (ledger G072)

Lane: VV-41 (fix lane, step 2 / 手順⑦の②). Date: 2026-12-07 (JST).
Scope: EXACTLY ONE row — 00ac5c50. Other rows of the file are already flipped; not touched.
Owner pre-authorization for git/build/test on project worktrees noted (2026-12-07 14:57).

## Spec (reconciled: canon body + ledger G072 row 229 + INV-06 binary evidence)

Canon body (f3_decomp bsstrippsysdata.cpp, @f3 0x00ac5c50, size 338):
1. Call base GetViewerStrings (FUN_00c255b0) on the array first.
2. Add header element from RTTI-name helper with the class RTTI object → `--- BSStripPSysData ---` (template `"--- %s ---"`, name string byte-verified by INV-06 via the static initializer argument).
3. Add u16-helper("usMaxPointCount", m80 u16 @+0x80) → `usMaxPointCount = <u16>` (template `"%s = %hu"`).
4. Add float-helper("fStartCapSize", m84 f32 @+0x84) → `fStartCapSize = <float>` (template `"%s = %g"`).
5. Add float-helper("fEndCapSize", m88 f32 @+0x88) → `fEndCapSize = <float>`.
6. Add bool-helper("bDoZPrePass", m8c u8 @+0x8c) → `bDoZPrePass = true` / `= false` (templates `"%s = true"` / `"%s = false"`).

Correction vs ledger trace / RA-19: the m8c helper (canon FUN_00a7d370) is a BOOL helper
(cmp byte,0 → true/false), NOT an unsigned-int helper. Canon + INV-06 machine-code evidence win.
The port draft's invented `"m80 = {}"`-style labels do not exist in the original.

## Progress
- [x] Read INV-06 full record; read ledger row; read canon body + units.json unit (address 0x00ac5c50, size 338, symbol map consistent with INV-06 push immediates).
- [x] Clone (local, from vv-20 lineage) + inspect current port implementation in b057_strip_data.rs.
  Clone: ~/workspace/openfallout3/vv-41/repo (local clone of vm-drafts/vv-20, branch
  nextwave-b057-draft, base e21edfe; origin re-pointed at GitHub; git identity set).
- [x] Rewrite implementation; add/fix pinning tests.
- [x] Run scoped tests: `cargo test -p fo3_gamebryo_core --lib b057` (flock-wrapped,
  CARGO_BUILD_JOBS=2, private target under vv-41/, deleted after the run) —
  **30 passed, 0 failed** (1013 filtered out), including both viewer-string tests.
- [x] Commit locally (no push): **afc7fdb** on branch nextwave-b057-draft in
  ~/workspace/openfallout3/vv-41/repo. No ledger flip (re-audit lane judges later).

## Remaining unproven elements

None for this row. Every element is proven: labels and templates byte-verified by
INV-06 from the original binary; header name proven via the RTTI static-initializer
argument; call order and field offsets from the canon body + machine code.
The %g model (6 significant digits, trailing-zero trim, 3-digit-minimum signed
exponent) follows the same helper model already used by the tree's verified
viewer-string code in geometry.rs.

## Before vs canon (port draft at base e21edfe, fn append_strip_strings)

| Element | Port before | Canon (proven) |
|---|---|---|
| Header | raw name `BSStripPSysData` | `--- BSStripPSysData ---` |
| m80 line | `m80 = {u16}` (invented label) | `usMaxPointCount = <u16>` |
| m84 line | `m84 = {f32 Display}` (invented label, Rust float formatting) | `fStartCapSize = <%g>` |
| m88 line | `m88 = {f32 Display}` | `fEndCapSize = <%g>` |
| m8c line | `m8c = {u8 as integer}` | `bDoZPrePass = true/false` (bool helper) |

Order and base-first seam were already correct; fields read (f80 u16, f84/f88 as
f32 bit patterns, f8c u8) already matched canon offsets.

## Changes

- `crates/fo3_gamebryo_core/src/b057_strip_data.rs`: `append_strip_strings` now emits
  `--- {name} ---`, `usMaxPointCount = …`, `fStartCapSize = …` / `fEndCapSize = …`
  via a new private `format_viewer_float_g` modelling C `%g` (6 significant digits,
  trailing-zero trim, exponent sign + min 3 digits — same model as the tree's existing
  verified viewer-string helper in geometry.rs), and `bDoZPrePass = true/false`
  from `f8c != 0`. Doc comment rewritten to state the helper-owned formats.
- `crates/fo3_gamebryo_core/src/b057_tests.rs`: fixed the existing viewer-string test
  (it pinned the invented labels) to assert all five exact lines; added a second test
  pinning u16 max, 0.25, the %g scientific form `1e+020`, and the false branch.
