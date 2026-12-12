# S2-NEXTWAVE-B004-FIX — STATUS (FINAL)

Lane: fix the 6 RA-adjudicated FAIL items + 1 test-literal correction in clone
step2-scratch-nextwave-b004/work, branch nextwave-b004-draft (base 3154ea6).
Authorization: owner 2026-12-06 11:48 JST (git commits in VM draft trees + flock-scoped cargo check/test pre-approved). VM only, no PC work.
Method: every row's ledger trace re-read directly from audit/chunks/ledger-*.tsv field 5 before editing; the trace was the spec.

## Result: all 6 items fixed, 7 commits, scoped suites fully green.

Commits (on top of 3154ea6):
- 5a81ce9 item1 code · 9718ada item1 tests · 008842e item4 · 3d5bd4d item2 · 16fafce item3 · 8b2dd2d item5 · e1d2cb6 item6

## Per-item before/after

1. **G067:4 + G067:9 — format_g (common.rs)**. Before: fixed branch used `{:.5}` (5 decimal
   places) — 12.345678 → "12.34568", 1234.5678 → "1234.5678". After: true C `%g` — the value
   (f32 promoted to f64, as in C varargs) is rounded to 6 significant digits via `{:.5e}`;
   the rounded decimal exponent X selects fixed notation (X in [-4, 6), decimals = 5-X) or
   exponent notation (X < -4 or X >= 6, `e±XX` ≥2 digits); trailing zeros/dot stripped in both.
   12.345678 → "12.3457", 1234.5678 → "1234.57". Both call sites verified: Bound::debug_string
   (ledger-G067:4, "%s = (%g, %g, %g) , %g", alloc +0x41) and Frustum::debug_string
   (ledger-G067:9, N/F/L/R/T/B %g + O=%u, alloc +0x50) — format strings/alloc sizes were
   already exact and are unchanged; only the %g conversion itself changed.
   Tests strengthened: 2 new tests (20 assertions) with independent literals where the
   significant-digit and decimal-place readings diverge (12.345678, 1234.5678, 123456.7,
   0.12345678) and at the exponent switch (0.0001 fixed vs 0.00001 → "1e-05"; 999999 fixed
   vs 1000000 → "1e+06"; 999999.9 → "1e+06" via rounding bump). Both new tests pass.
2. **G067:94 — dither-clone (clone_rows.rs clone_culling_property)**. Before: field-18 store
   guarded by `if let Some`; `process_clone_called_with_null: false` hardcoded. After: the
   store is unconditional in the model — performed on the success path, and on the null path
   recorded as the new outcome field `field_18_store_fault_on_null: true` (the canon fault
   marker, per RA fix direction); `process_clone_called_with_null` now captures
   `copy.is_none()` at the actual call.
3. **G068:318 — SCM extra-data ctor (byte_model.rs construct_scm_extra_data)**. Before:
   `let _arr_b` computed and discarded; m_arrA written to the +0x10 name slot; name recorded
   only as a seam push. After: every trace field has its own slot and both array stores are
   real, in exact trace store order: name handle stored at +0x10 (AssignFixedString target;
   seam push retained), m_countA +0x14, m_zero18=0 +0x18, m_arrA +0x1c, m_countB +0x24,
   m_zero20=0 +0x20, m_arrB +0x28; allocs remain count*8 iff count != 0 else 0. Object size
   0x28 → 0x2c to hold the distinct fields. (Only +0x18/+0x20 are trace-named offsets; the
   remaining slots are the model's distinct field slots, as in the draft — no other offsets
   are recorded in the trace.)
4. **G071:34 — Transform::compose (common.rs)**. Before: `rotation * (other.translation *
   scale)` (scale first). After: `translation + (rotation * other.translation) * scale` —
   rotation applied first, then ComputePositionAtTime applies scale, matching the trace's
   operator* expansion element-for-element. compose's only caller is the UpdateWorldLoc
   model (world_rows.rs); the PASS row G067:5 bound update does not use compose (verified).
5. **G111:69 — traverse mark (mapper_rows.rs mark_traversed_node)**. Before: both if/else
   arms wrote 0x19 at the member slot base; the fetched field offset was ignored. After:
   the seam trait returns the whole member byte buffer (`member_bytes(index)`), and the
   write lands at `member_bytes(2)[definition_field_offset]`; the member fetch and the
   definition fetch are each performed twice, matching the trace's doubled calls (flags
   lookup and name/compare doubling were already exact). No in-tree implementors of the
   old trait existed outside this module (grep-verified), so the trait change is contained.
6. **Test-literal correction (nextwave_b004_tests.rs segment_closest_points_parallel_offset)**.
   Expected code 10 → **5**; comment replaced with the RA's reasoning ("s=1, t=1 via the
   denom=0 pre-test (code=1 -> overwritten 4 -> |=1 -> 5); squared_distance 9.0"). Only that
   expectation + comment touched in that test.

## Tests (flock, CARGO_BUILD_JOBS=2)
- Before (RA/FIN baseline): gamebryo lib 1013/0, physics lib 57 passed / 1 failed,
  integration 1+2, doc 0 → totals 1073 passed / 1 failed.
- After: gamebryo lib **1013/0**, physics lib **60/0**, integration **1 + 2 passed**, doc 0
  → totals **1076 passed / 0 failed**. Delta is exactly the adjudicated segment test
  (fail → pass) plus the 2 new format_g tests; no other count changed.
- cargo check -p fo3_gamebryo_core -p fo3_physics --all-targets: PASS.
- Warnings on touched files: **0** (all warnings in the logs are pre-existing in untouched
  files: stdcall_noops, mopp, geometry, fo3_esm, …). Full test log:
  step2-scratch-nextwave-b004/fix-cargo-test.log.
- Target-dir note (deviation, flagged): the first test run in the lane-private target dir
  (step2-scratch-nextwave-b004-fix/target) died on "Disk quota exceeded" while archiving
  parry3d/rapier3d rlibs — the account quota was exhausted VM-wide (even a touch in $HOME
  failed). The private target dir was deleted to restore quota headroom, and the final test
  run used the RA lane's warm target dir for THIS SAME clone
  (step2-scratch-nextwave-b004/ra-target), so no cross-worktree binary could be picked up;
  only the two touched crates rebuilt. cargo check had already passed in the private dir
  before the quota failure.

## Not touched (per brief)
G068:315 (held, PC constant extraction), G098:9 (faithful, attribution disputed), all 56
PASS rows, all 16 holds. Working tree clean on all touched paths after the last commit.
