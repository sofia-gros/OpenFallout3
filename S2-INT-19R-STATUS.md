# S2-INT-19R STATUS — integration round 19 RE-RUN (ACC-5 accessor slice + layout-union fix)

Started: 2026-12-05 17:22 JST
Lane: S2-INT-19R

## Pre-state (to verify)
- Target: A:\Project\openfo3-int6, branch port/int-20261205, expected HEAD 23d1ba9abe8be21a817aeba10851441fa323796c, tree clean
- Merge source: w31 cap 698bda05f081f979e1b9be76ebcc085ddc597251 (branch port/s2-w31 in A:\Project\openfo3-s2-w31)
- Expected merge-base: 2062aec (verify before merging; STOP if differs)
- Stage: initial status written, verifying records + PC pre-state next.

## Pre-state VERIFIED (on PC)
- int6 HEAD == 23d1ba9abe8be21a817aeba10851441fa323796c ✓, branch port/int-20261205 ✓, porcelain empty (clean) ✓. No cargo/rustc processes running ✓.
- Telemetry PRE: RAM free 19.49 GB, A free 96.53 GB, C free 30.85 GB (floor 30 GB OK; nothing build-related on C:), GPU ~46 °C.
- Fetched w31 from local path A:\Project\openfo3-s2-w31: FETCH_HEAD == 698bda05f081f979e1b9be76ebcc085ddc597251 ✓ (expected cap).
- Merge-base VERIFIED: 2062aec803fe3837475e97f42797c72d52d0bb17 == expected 2062aec ✓.
- Delta base...698bda0 = exactly the 8 expected files, 698 insertions / 14 deletions (ACC-5 552+/10− combined with layout-fix ai_process.rs changes; same 8-file set) ✓.
- Pre-merge fo3_physics (own run): lib 18 passed + cell_unload integration 1 passed = 19 total. Post-merge expectation: lib 20, total 21.

## Merge
- `git merge --no-ff FETCH_HEAD` → conflicts in exactly 2 files (other 6 merged cleanly): fo3_gamebryo_core/src/lib.rs (1 hunk, HEAD side empty, w31 adds `pub mod facegen_accessors;` — purely additive) and fo3_combat/src/ai_process.rs (5 hunks: 3 struct-pad hunks where HEAD side is a bare pad exactly decomposed by the w31 union side; 2 hunks where HEAD side is empty and w31 adds only the "Union layout size" comment line above size asserts both sides agree on, 0x254 / 0x44c).
- Resolution: mechanical keep-theirs per hunk (scripted marker processing, absolute paths). No HEAD-only named field existed in any hunk.
- SCRIPT VERIFICATION: (1) all 11 struct blocks in merged ai_process.rs field-for-field IDENTICAL to 698bda0's; every int6-HEAD named field present in merged. (2) fn-name multisets: lib.rs exact union (12 names, 0 diffs); ai_process 199 names = union, single count note explained — `field_0x138` merged=2 is the SUM of two distinct accessors (MiddleHighProcessState -> i32 from int6, ActorState -> u8 from w31), both present at merged lines 370 / 1612. PASS.
- Merge commit: **b206d0e29155f889e0cf99ab57c4dea61b04001c** (local only, no push), tree clean after commit.
- cargo check -p fo3_combat -p fo3_ui -p fo3_esm -p fo3_gamebryo_core -p fo3_physics: Finished OK in 17.29 s (only a pre-existing unused-dependency warning).
- Running: cargo test for the same 5 crates since ~17:31 JST, output to A:\tmp\int19r-test.log on the PC; awaiting completion.

## Smoke results (cargo test, 5 crates, 0 failures everywhere)
- fo3_combat: lib 95 + golden 3 = **98** ✓ (expected 98 = 95 + 3 acc5-era total per brief; all pass)
- fo3_ui: lib 209 + golden_formulas 1 + golden_real_data 2 = **212** ✓ (expected 212)
- fo3_esm: lib 328 + integration 9+1+6+8+5+6+2 = **365** ✓ (expected 365)
- fo3_physics: lib **20** + cell_unload 1 = **21** ✓ (own pre-merge run: lib 18 + 1 = 19; +2 acc5 havok tests exactly)
- fo3_gamebryo_core: lib **86** — brief expected 51 (49+2), DIAGNOSED by name/attribute diff: `git grep '#[test]'` count in the crate at pre-merge 23d1ba9 = **84**, at merged HEAD = **86** = 84 + 2 acc5 exactly. The brief's 49 baseline does not match int6's actual pre-merge tree (84); the +2 delta and both acc5 test names passing are verified, so this is a stale brief baseline, not a merge defect.
- ALL 10 acc5 test names present in the merged test log and ok: acc5_actor_fields, acc5_middle_high_process_fields, acc5_base_process_float_zero_two_args, acc5_menu_identifiers, acc5_float_action_field, acc5_temp_effect_constant, acc5_facegen_animation_data_field, acc5_facegen_node_fields, acc5_rigid_body_addresses, acc5_shape_phantom_address ✓
- Telemetry POST: RAM free 17.8 GB, A free 94.9 GB, C free 30.51 GB (floor OK), GPU ~47 °C.

## RESULT: PASS
- New int6 HEAD (merge commit): **b206d0e29155f889e0cf99ab57c4dea61b04001c** on port/int-20261205, tree clean, local only, no push.
- Merge-base: 2062aec803fe3837475e97f42797c72d52d0bb17 (verified pre-merge).
- int6 contained verified-PASS: 4,997 → **5,030** (+33 ACC-5 flips) on a clean smoke.
