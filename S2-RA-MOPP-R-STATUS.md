# S2-RA-MOPP-R status — scoped re-audit of MOPP-FIX2 (commit 4970aad)

Lane: S2-RA-MOPP-R (VM re-audit, NEW PROTOCOL 2026-12-05 00:39 JST).
Worktree A:\Project\openfo3-s2-w26, fix commit 4970aad (MOPP-FIX2,
stacked on 0b97247). Read-only PC access via ssh-pc.sh; NO builds/tests
run in this lane. Scope ONLY the elements changed by 4970aad
(2 files, 10 insertions / 10 deletions, verified from `git show`).
The rest of the S2-V-MOPP re-audit stands unchanged.

State: **DONE 2026-12-05 — verdict: PASS (scoped re-audit).**

## 1. distance_score width (canon body 00a89cb0, search-context form) — PASS, element-exact

Canon (f3_decomp hkpmoppdefaultsplitter.cpp, ScorerObj::FUN_00e0a6c0
search form, lines 1719–1737): `float d` adjusted as `d = d - 0.75;`
then `d = d * 6.0;` — the double literals promote each step to f64 and
the assignment back to `float d` stores f32 after each step; then
`if (d < 0.0f) d = 0.0f;` clamp, else-branch squares, then fourth
power × f10. The standalone parameters form (same file, lines
1144–1166) spells the same steps with explicit
`static_cast<float>(static_cast<double>(value) - …)` /
`* …` casts.

Port after fix (splitter.rs 1527–1546, read from the worktree):
- `d = ((d as f64) - SCORE_DIFFERENCE_OFFSET) as f32;`
- `d = ((d as f64) * SCORE_DIFFERENCE_SCALE) as f32;`
with `SCORE_DIFFERENCE_OFFSET: f64 = 0.75` and
`SCORE_DIFFERENCE_SCALE: f64 = 6.0` (splitter.rs 45–46) — character-
identical in form to the port's standalone DifferenceScorer::score
(splitter.rs 625–626), which S2-V-MOPP already found element-exact.
- Negative clamp preserved exactly: `if d < 0.0 { d = 0.0 }` inside the
  `ctx.tag < ctx.copied38` branch, after the multiply, before the
  fourth power; else-branch `d = d * d` untouched; surrounding
  elements (abs, × count_fraction, fourth power, × self.f10) untouched
  by the diff.
Verdict: element-exact vs canon. The one divergence named by
S2-V-MOPP is resolved.

## 2. The 9 compile fixes — PASS, element selection and values identical

Diff inspected line by line (`git show 4970aad`); types confirmed in
the worktree sources:

- assembler.rs:1821 E0425 — `pre_calc_scale_recurse` signature names
  the parameter `_assembler: &mut DefaultAssembler` (line 1763); the
  recursive call now forwards that same parameter `_assembler`.
  Same reference, no value change.
- assembler.rs:1177 E0308 — dropped `as i32` on
  `current_info.terminal_offset`: `AssemblerNodeInfo::terminal_offset`
  is u32 (assembler.rs:40) and `PropertyBase::field34` is u32
  (assembler.rs:1628), so the field now receives the u32 value
  directly — identical value, and identical to the pre-existing
  correct site at assembler.rs:2109 (`field34: info.terminal_offset`).
- assembler.rs:1445 E0308 — same: dropped `as i32` on
  `region.terminal_offset` (u32 → u32 field). Identical value.
- splitter.rs 6× E0277 in `order_axes_by_extent` — canon
  FUN_00e09970 holds `index`/`j`/`k` as `int` with
  `j = (index+1)%3`, `k = (index+2)%3`, index ∈ {0,1,2}, indexing
  `float length[3]`. Port keeps j/k as i32 and now casts only at the
  index sites: 453 (`length[j as usize] < length[k as usize]`, the 2
  occurrences at that line), 455 (`length[k as usize]`), 460
  (`length[j as usize]`), 466 (`length[j as usize]`), 471
  (`length[k as usize]`) — 6 casts for the 6 errors. j,k ∈ {0,1,2}
  (non-negative), so the usize conversions are exact; the same array
  elements are selected, and all axes[]/weights[] assignments and
  arithmetic are untouched by the diff.

## Naming check

`grep -E 'FUN_|DAT_|Cls_|unk[0-9]'` over the full 4970aad diff:
zero matches. Clean.

## Verdict

**PASS** — scoped re-audit of the FIX2-changed elements only:
distance_score is now element-exact vs canon 00a89cb0 (f64 steps,
f32 stores, clamp preserved), and all 9 compile fixes are type-level
only with element selection and values identical to before. No
mismatching element found. Per the new protocol this lane ran no
builds/tests, so compile success itself is not evidenced here; the
row flip rests on this element PASS plus the coordinator's batch
build for the crate.
