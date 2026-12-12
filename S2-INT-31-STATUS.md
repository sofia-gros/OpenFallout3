# S2-INT-31 — PC integration lane (int6)

Started: 2026-12-05 23:59 JST (lane start)
Tree: A:\Project\openfo3-int6, branch port/int-20261205
Required base: ef78ff4d69ce22d07aa782f6fdbbe59c89181615 (clean tree)
Merges (local only, NO PUSH):
1. deec2ff97a511f581bda70cf1228586e920ebec4 (port/s2-w67, BESPOKE-8A)
2. 658edd3a0ac90f194a997601bcf7e8f43088b2b0 (port/s2-w69, F4-1B)
Expected contained verified-PASS after both: 5,436 + 1 + 4 = 5,441

## Stage log
- [x] Pre-state: int6 HEAD == ef78ff4d69ce22d07aa782f6fdbbe59c89181615 OK, branch port/int-20261205 OK, tree clean OK. Source commits not initially in int6 object store; fetched LOCALLY from A:\Project\openfo3-s2-w67 (HEAD deec2ff9, branch port/s2-w67 OK) and A:\Project\openfo3-s2-w69 (HEAD 658edd3a, branch port/s2-w69 OK) into refs/int31/w67 + refs/int31/w69. Both objects now present; int6 HEAD/clean unchanged.
- [x] Baselines reproduced EXACTLY: fo3_gamebryo_core 384 passed / 0 failed; fo3_combat 106 passed / 0 failed (103+3). Name lists saved on PC: int31-base-core-names.txt (384 names), int31-base-combat-names.txt (106 names). Private target dir: A:\Project\openfo3-int6\target-int31.
- [x] Merge 1 CLEAN, no conflict: merge commit 1153fe824ca1eaefdebb8d92f6b210674f8941e3 (parents ef78ff4 + deec2ff9); diff extra_data.rs +162/-0 exactly as expected. Smoke: fo3_gamebryo_core 392 passed / 0 failed EXACT. Name list 384 -> 392, lost 0 (findstr set-difference empty), added 8 = all bespoke8a_get_or_create_tests names present.
- [x] Merge 2 CLEAN, no conflict: merge commit 31ec5b8188b5dd20ceebcb710fdfdaef8437d621 (parents 1153fe8 + 658edd3a); diff +579/-0 across ai_process.rs (+107), bs_simple_array_dtors.rs (+225), mobile_object.rs (+247) exactly as expected. Smokes: fo3_gamebryo_core 400 passed / 0 failed EXACT; fo3_combat 108 passed / 0 failed (105+3) EXACT. Name lists: core 400 (lost 0 vs baseline; added exactly the 8 fam4_1b tests: 4 bs_simple_array_dtors + 4 mobile_object), combat 108 (lost 0; added exactly the 2 ai_process fam4_1b tests).
- [x] Conflict-exception usage: NOT NEEDED — both merges completed cleanly with zero conflicts. No coordinator round-trip required.
- [x] Final full all-crate smoke at HEAD 31ec5b8 (whole-workspace cargo test, private target dir) — ALL GREEN, 0 failed everywhere:
  bsa 5/0; combat 108/0 (105+3); esm 385/0 (348+9+1+6+8+5+6+2+0); gamebryo_core 400/0; navigation 3/0; nif 118/0; physics 24/0 (21+1+2); render 73/0 (lib 72 + integration 1); save 17/0 (12+5); script 42/0; testbed 0/0; ui 220/0 (217+1+2); vfs 8/0 (1+7); viewer 54 passed / 0 failed (53 + 1 ignored, +1 integration); doc-tests all 0/0.
  Every INT-30-recorded baseline matched exactly, plus the expected deltas (core +16 total across both merges, combat +2).
- [x] Final state: int6 HEAD 31ec5b8188b5dd20ceebcb710fdfdaef8437d621, branch port/int-20261205, tracked tree clean (only lane scratch untracked: int31-*.log / int31-*-names.txt / target-int31/). NO PUSH performed. Telemetry final: C: 32.5 GB free, A: 109.3 GB free (both above 30 GB floors).

## Conflict-exception usage
- NOT NEEDED. Both merges completed cleanly; zero conflicts occurred. The pre-authorized EOF append-vs-append exception was never invoked, and no coordinator round-trip was required.

## Result: COMPLETE
- Merge 1: 1153fe824ca1eaefdebb8d92f6b210674f8941e3 (ef78ff4 + deec2ff9, BESPOKE-8A, extra_data.rs +162/-0). Smoke core 392/0, names +8/-0.
- Merge 2: 31ec5b8188b5dd20ceebcb710fdfdaef8437d621 (1153fe8 + 658edd3a, F4-1B, +579/-0). Smokes core 400/0, combat 108/0, names core +8 fam4_1b / combat +2 fam4_1b, lost 0 in both.
- Contained verified-PASS: 5,436 + 1 (BESPOKE-8A) + 4 (F4-1B) = 5,441 CONFIRMED.
- Ready for EXE-26 dispatch from int6 HEAD 31ec5b8188b5dd20ceebcb710fdfdaef8437d621 (coordinator builds the exe; this lane did not).
