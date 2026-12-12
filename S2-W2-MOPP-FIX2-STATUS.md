# S2-W2-MOPP-FIX2 status

Lane: S2-W2-MOPP-FIX2 (fix). Worktree A:\Project\openfo3-s2-w26,
branch port/s2-w26, stacked on 0b97247. Scope: MOPP builder only —
hkpmoppdefaultassembler.cpp (ledger G308) + hkpmoppdefaultsplitter.cpp
(ledger G312), files crates/fo3_physics/src/mopp/{assembler,splitter}.rs.
PC copies SHA-256 verified identical to the verifier-audited files
before editing (assembler e542d633…, splitter 44c51412…).

State: **DONE 2026-12-05 — commit 4970aad (local only, no push).**
2 files changed, 10 insertions / 10 deletions; nothing else touched.

## Per-item disposition

1. **distance_score width (canon body 00a89cb0, search-context form)
   — FIXED.** Canon verified first in f3_decomp
   hkpmoppdefaultsplitter.cpp: the standalone parameters form computes
   the adjustment as `value = (float)((double)value - 0.75)` then
   `value = (float)((double)value * 6.0)` (f64 step, f32 store after
   each step), and the port's standalone DifferenceScorer::score
   already mirrors that. SearchScorer::distance_score (splitter.rs
   1532–1533) did it in pure f32 (`d -= OFFSET as f32; d *= SCALE as
   f32`). Changed to mirror the standalone form exactly:
   `d = ((d as f64) - SCORE_DIFFERENCE_OFFSET) as f32;`
   `d = ((d as f64) * SCORE_DIFFERENCE_SCALE) as f32;`
   The search form's negative clamp (`if d < 0.0 { d = 0.0 }`) is kept
   as-is (canon search form clamps; the standalone form returns 0 —
   both preserved per form). Constants unchanged (0.75 / 6.0, f64).

2. **9 compile errors — ALL FIXED, no behaviour change:**
   - assembler.rs:1821 E0425 — recursive call in
     pre_calc_scale_recurse passed `assembler`, but the parameter is
     named `_assembler`; call now passes `_assembler` (same reference
     forwarded unchanged).
   - assembler.rs:1177 E0308 — `field34: current_info.terminal_offset
     as i32` → dropped the cast. PropertyBase::field34 is u32 and
     AssemblerNodeInfo::terminal_offset is u32; matches the existing
     correct site at assembler.rs:2109 (`field34: info.terminal_offset`).
   - assembler.rs:1445 E0308 — same fix for `region.terminal_offset`.
   - splitter.rs:453 (×2), 455, 460, 466, 471 E0277 (6×) — in
     order_axes_by_extent, canon (decomp FUN_00e09970 body) holds
     index/j/k as `int` with values in 0..=2 (j = (index+1)%3,
     k = (index+2)%3); the Rust port keeps them i32 (axes array is
     [i32; 3]) and now indexes the [f32; 3] length array with
     `j as usize` / `k as usize` at all 6 sites. Element selection
     identical; axes/weights values unchanged.

## Compile-risk note

No builds/tests run in this lane (per brief; the S2-V-MOPP re-run
verifies). The fixes are type-level only: the u32 field now receives
the u32 value directly, the scope fix forwards the existing
parameter, and the usize casts apply to values provably in 0..=2.
Residual compile-risk is assessed as minimal, but the re-run's
`cargo check -p fo3_physics` is the deciding evidence.

Naming: added lines contain no decompiler identifiers
(grep of the diff for FUN_/DAT_/Cls_/unk patterns = none).
No execution-risk flag interrupted this lane.
