# S2-REATK-B1-13B STATUS (band sub-lane of B1-13, f3blk_00600000) — COMPLETE

- Owner pre-approval: standing (2026-11-26; 2026-12-06 11:48). No approval waits occurred.
- Band: named_holds.tsv body_lines 151..=250 -> measured **29 VA** (targets.tsv in scratch).
- Overlap check: vs parent drafted.tsv (22 VA) = **0**; sibling lane a covers a disjoint low band; sibling d had no targets/drafted.
- Bodies: all 29 reused from parent bodies/ (no re-fetch).
- Scratch: ~/workspace/openfallout3/step2-scratch-reatk-b1-600000b/ (fallback standalone crate route, per brief).
- Result: **29/29 VA drafted**, implementation 2,122 lines across 8 modules (all <= 400 lines),
  **51 tests passed / 0 failed** (test.log line: "test result: ok. 51 passed; 0 failed").
- Naming grep on own .rs for FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_: **0 hits** (no borderline substring cases arose).
- Private CARGO_TARGET_DIR removed after use.

## Cargo / flock record
- Checkpoint run (Window 121, after band_a+band_b): requested 1796576151, acquired 1796576152 (wait ~1 s), check_exit=0.
- Full run 1: requested 1796576447, acquired 1796576553 (wait 106 s, another lane held the lock), check_exit=0, test_exit=101 (49 passed, 2 failed).
- Full run 2 (after one batched fix): requested/acquired 1796576581 (wait ~0 s), check_exit=0, test_exit=0 (51 passed).
- Re-acquisitions: **1**. Breakdown: type/precision error 1 (0060ca00 atan2 f32-vs-f64 model fix — test expectation unchanged, see MAPPING), test-harness error 1 (RefCell borrow in tests_d, fixed with drop(l)). **Test-expectation-derived re-derivation: NONE** (no expected value was changed to match output; the one numeric expectation (0,-2,0) stood and the model was corrected to the canon literal's provenance).

## Seams / UB handovers
- All unidentified callees/globals/constants are named seams (closures/parameters); no values invented. Full per-function list in MAPPING.md.
- UB recorded, not reproduced: 00604200 scaled-result w uninitialised (model 0); 00603ee0 converted-vector w uninitialised (model 0); 00603c60 null-reference deref (model expects); 0060e7a0 empty edge list deref (model requires >= 1); 0060bcc0 Last() on empty vertex lists (tests pre-fill).
- 006141b0: canon goto "finished" also skips the third-mesh step when child_count <= 2 OR the global flag is clear — modelled as the combined condition before the third assignment.
- 00612a60: array count semantics rely on the alloc-slot seam updating the count field (documented in MAPPING).
