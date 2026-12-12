# S2-INT-25 — STATUS

Lane: S2-INT-25 (PC integration lane, OpenFallout3 STEP 2)
Started: 2026-12-05 19:38 JST
Scratch: ~/workspace/openfallout3/step2-scratch-int25/
Machine: PC (A:\Project\openfo3-int6) via ssh-pc.sh, windowless. Local commits only — NO pushes, no GitHub writes.

## Scope
Merge three caps into integration tree int6:
- Integration tree: A:\Project\openfo3-int6, branch port/int-20261205, HEAD before = 2a273f9ae072ba94471b7d3d4e79415b330a966d (INT-24). Contained verified-PASS before = 5,078.
- Merge order: cap 2 -> cap 3 -> cap 1.
- Cap 2 (RHB3-XD): worktree A:\Project\openfo3-s2-w48, branch port/s2-w48, commit 6a99620b76a7382865284fc3c4afda640bb576e9 (base = current HEAD 2a273f9; ONLY extra_data.rs +92/-0; merged extra_data.rs blob must equal f22c1d9ecc9502aaf8d6de92c715e4be4dfa0ecf). 3 new tests.
- Cap 3 (RHB3-FP): worktree A:\Project\openfo3-s2-w49, branch port/s2-w49, commit d7317c5f300bd54b7c0dfc743b925858635c5408 (base = current HEAD 2a273f9; ONLY flag_predicates.rs +690/-0; merged flag_predicates.rs blob must equal 85ac1d484dd61dc10c57e8806da26db14f3da650). 16 new tests.
- Cap 1 (MGEF): worktree A:\Project\openfo3-s2-w45, branch port/s2-w45, commit 5d566089f8aa947ce02fd4c407c15c6ed5436088 (base = int6 @ b88070e, merge-base expected b88070e NOT current HEAD; touches ONLY fo3_esm files: crates/fo3_esm/src/effects.rs, records/effect_list.rs, records/mgef.rs, records/mod.rs). Blobs per S2-CK-GEN-S001-MGEF-STATUS.md:
  - effects.rs 1c8449a3301be73477725ed91f4f991c267d5895
  - effect_list.rs 0dab677960a98b5dd657d843c02d330a8e1e08b0
  - mgef.rs b42b657268cc74a34d66cad05cd013dbfb16ff98
  - records/mod.rs 7ff7ed3368b299773b214e32c0b05b8a6838c538
  9 new tests: layer_ignores_hostile_and_detrimental_bits, load_time_actor_value_override_applies, hostile_condition_count_counts_conditions_of_hostile_items, reports_failed_efit_and_orphan_condition, archetype_override_table_matches_measured_bits, counter_effect_count_follows_subrecord_order, from_record_rejects_non_mgef_header, load_clears_the_load_cleared_flag_bit, short_data_keeps_load_preset.
- Three caps touch DISJOINT file sets — expect three clean merges.

## Expected results
- Smoke after all merges: workspace cargo check exit 0; fo3_gamebryo_core exactly 278/0 (259 baseline + 3 XD + 16 FP) by NAME-LIST; fo3_esm exactly 374/0 (365 baseline + 9 MGEF) by name-list.
- Contained verified-PASS after INT-25: 5,078 -> 5,104 (+4 MGEF flips newly contained + 22 RHB3 re-points newly contained).
- NO ledger edits. NO exe build (EXE-20 separate lane).

## Stages
- [x] Stage 0: early status (this file)
- [x] Stage 1: int6 HEAD == 2a273f9ae072ba94471b7d3d4e79415b330a966d, branch port/int-20261205, porcelain empty. Caps fetched read-only from sibling paths; merge-bases: w48 == 2a273f9, w49 == 2a273f9, w45 == b88070eb91759a9927490ba3914f0c487952ea3a (as expected). Cap diffs/blobs all exact. Baseline --list captured: gamebryo 259, esm 365 (copies in scratch).
- [x] Stage 2: merge 1 (w48 XD) CLEAN recursive: merge commit 032c79b56858f424beabca2fd7eb41830758750f; extra_data.rs +92/-0; merged blob == f22c1d9ecc9502aaf8d6de92c715e4be4dfa0ecf EXACT; tree clean.
- [x] Stage 3: merge 2 (w49 FP) CLEAN recursive: merge commit ee39c26a39b3645c3335034d1b473ca6bcb0a76f; flag_predicates.rs +690/-0; merged blob == 85ac1d484dd61dc10c57e8806da26db14f3da650 EXACT; extra_data.rs blob unchanged; tree clean.
- [x] Stage 4: merge 3 (w45 MGEF) CLEAN recursive: merge commit 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 (= final int6 HEAD); 4 fo3_esm files 406+/61-; merged blobs EXACT: effects.rs 1c8449a3301be73477725ed91f4f991c267d5895, effect_list.rs 0dab677960a98b5dd657d843c02d330a8e1e08b0, mgef.rs b42b657268cc74a34d66cad05cd013dbfb16ff98, records/mod.rs 7ff7ed3368b299773b214e32c0b05b8a6838c538; gamebryo blobs unchanged; tree clean.
- [x] Stage 5: telemetry before smoke: RAM free 16,956 MB; A: free 81.86 GB; C: free 32.41 GB (both >= 30 GB floors); GPU temp 48.06 C. int6 HEAD re-verified == 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 immediately before launch. Smoke (CARGO_BUILD_JOBS=3, cargo C:\Users\metal\.cargo\bin\cargo.exe, target A:\tmp\s2t-int6; logs A:\tmp\int25-check.log / int25-test-gb.log / int25-test-esm.log on PC):
  - cargo check --workspace: exit 0.
  - cargo test -p fo3_gamebryo_core -- --list: exactly 278; run: 278 passed / 0 failed, exit 0.
  - cargo test -p fo3_esm -- --list: exactly 374; run: 374 passed / 0 failed (337+9+1+6+8+5+6+2+0), exit 0.
  - NAME-LIST VERIFIED (scratch step2-scratch-int25/): gamebryo baseline 259 all present (0 missing), delta = exactly 19 = 3 XD full names + 16 FP names (flag_predicates::tests::*), set-exact vs batch records; all 19 "... ok" in run log (278 ok lines total). esm baseline 365 all present (0 missing), delta = exactly the 9 MGEF names from S2-BATCH-GEN-S001-MGEF-STATUS.md, set-exact; all 9 "... ok" (374 ok lines total).
  - Post-smoke int6 HEAD == 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5, porcelain empty.
- [x] Stage 6: results recorded below.

## Results
- Merge 1 (RHB3-XD, w48 6a99620): 032c79b56858f424beabca2fd7eb41830758750f — clean, extra_data.rs blob f22c1d9ecc9502aaf8d6de92c715e4be4dfa0ecf EXACT.
- Merge 2 (RHB3-FP, w49 d7317c5): ee39c26a39b3645c3335034d1b473ca6bcb0a76f — clean, flag_predicates.rs blob 85ac1d484dd61dc10c57e8806da26db14f3da650 EXACT.
- Merge 3 (MGEF, w45 5d56608): 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 — clean, all 4 fo3_esm blobs EXACT (effects.rs 1c8449a3301be73477725ed91f4f991c267d5895, effect_list.rs 0dab677960a98b5dd657d843c02d330a8e1e08b0, mgef.rs b42b657268cc74a34d66cad05cd013dbfb16ff98, records/mod.rs 7ff7ed3368b299773b214e32c0b05b8a6838c538).
- Final int6 HEAD: 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5 (branch port/int-20261205), tree clean. Local commits only, NO pushes.
- Smoke: cargo check --workspace exit 0; fo3_gamebryo_core 278/0 and fo3_esm 374/0, both name-list verified.
- Contained verified-PASS after INT-25: 5,078 -> 5,104 (+4 MGEF flips newly contained + 22 RHB3 re-points newly contained). NO ledger edits by this lane. NO exe build (EXE-20 separate).

## VERDICT: PASS — all three caps merged clean, all blobs exact, smoke 278/0 + 374/0 name-list verified, contained 5,104.

## Log
- 19:38 JST: lane started; early status written. All blob/test-name expectations confirmed from CK/batch records.
- Stage 1 PASS: HEAD/clean verified, merge-bases as expected, baselines 259/365 captured.
- Merges 1-3 all CLEAN, all blobs EXACT. Final HEAD 2b5a302047c3d4e18ea3134ff995b2c5bfa7e4e5.
- Smoke launched (int25-smoke.ps1), running on PC.
- Smoke PASS: check exit 0, gamebryo 278/0, esm 374/0, name-lists set-exact vs baselines + batch records. DONE.
