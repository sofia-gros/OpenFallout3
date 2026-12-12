# S2-INT-2 Integration Status (round 2)
Started: 2026-12-05 08:22 JST (dispatch time)
Integration tree: A:\Project\openfo3-int6, branch port/int-20261205, expected HEAD 1721c3147812892ab2ecc41d78ab6e89045ba692
Caps: w01 269506f (NEXT16; exclude be6681f), w05 7959db2 (CA-10; exclude 5094afb), w27 0b40305 (RTTI), w02 a83ed73 (F004)
Status: RUNNING — merges in progress.

## Pre-merge verification (2026-12-05, PC read-only)
- int6: branch port/int-20261205, HEAD 1721c3147812892ab2ecc41d78ab6e89045ba692 (matches expected), `git status --porcelain` EMPTY (clean), NO MERGE_HEAD. PASS — no merge in progress.
- port/main = 2413b32ac513cdb9246e4c3a1eea08acc6cc9bcc (untouched baseline).
- Telemetry before: RAM 27.1% used, GPU 36.87 C / 0% util, A: free 112.43 GB, C: free 32.37 GB (both >=30 GB floor).
- Source worktrees all clean, on port/s2-wNN:
  - w01 tip be6681fb14b2dd6137c6ec65766812223b612fa1; cap 269506fed69ffda5a35becb29af75c5953ef3dd3 "S003 NEXT16" is ancestor of tip.
  - w05 tip 5094afb1c6c0c29f9934c82e29153ab326f57509; cap 7959db21f153b07481996deece8d01f2f1eb4dac "CA-10" is ancestor of tip.
  - w27 tip = cap 0b403055b45ca15bd34ff4e5ee115c0b4fc24f3c "NiRTTI registration table (429)".
  - w02 tip = cap a83ed738745ab41cf186efff9b8712ce86ee1d3b "F004 registered float settings (422)".
- Fetched all four branches from local worktree paths into refs/int2/wNN in int6 (no network).

## Merges landed
- w27 0b403055b45ca15bd34ff4e5ee115c0b4fc24f3c (RTTI) -> merge commit 4cd32914ba2a42be7a8589cc9ff8d9bc0761ad5e (CLEAN, no conflict; fo3_gamebryo_core lib.rs auto-merged, +rtti_objects.rs 1796 lines)
- w02 a83ed738745ab41cf186efff9b8712ce86ee1d3b (F004; branch history also carries its DOORS ancestors from 2413b32, as expected for a capped branch merge) -> merge commit 61001d21ac5e873a431d0f23d9cd7034db61a04a (CLEAN, no conflict; fo3_ui lib.rs + fo3_viewer door.rs auto-merged)
- w01 269506fed69ffda5a35becb29af75c5953ef3dd3 (NEXT16, CAPPED) -> merge commit e276c967aa36912d0998e51e49603e69f724a10d (CLEAN, no conflict; fo3_esm lib.rs auto-merged; NEXT8 duplication left as-is per brief — not touched)
- w05 7959db21f153b07481996deece8d01f2f1eb4dac (CA-10, CAPPED) -> merge commit 0c2567263174ed6f7d014386dee54bc942e10eea (CLEAN, no conflict; fo3_ui lib.rs auto-merged — verified both registered_float_settings (line 63) and setting_collection (line 67) registrations present after merge)

## Conflicts
- NONE. Zero conflicts in all 4 merges (all lib.rs overlaps auto-merged cleanly; union verified by grep after). No semantic conflicts; nothing stopped.

## Post-merge verification
- FINAL HEAD: 0c2567263174ed6f7d014386dee54bc942e10eea, branch port/int-20261205, tree CLEAN.
- port/main untouched: 2413b32ac513cdb9246e4c3a1eea08acc6cc9bcc.
- Ancestor checks (git merge-base --is-ancestor vs final HEAD): all 4 caps YES (269506f, 7959db2, 0b40305, a83ed73).
- Excluded tips: be6681f (w01 NEXT17) NOT ancestor — OK; 5094afb (w05 CA-11) NOT ancestor — OK.
- No conflict markers in crates/ (git grep '^<<<<<<<' = no matches).

## Smoke check
- Telemetry before smoke: RAM 27.1% used, GPU 37.40 C / 0% util, A: free 112.41 GB, C: free 32.37 GB.
- `cargo check -p fo3_esm -p fo3_ui -p fo3_gamebryo_core` (CARGO_TARGET_DIR=A:\tmp\s2t-int6, CARGO_BUILD_JOBS=3, windowless): **PASS, true exit code 0** (verified on an un-piped re-run; log A:\tmp\s2t-int6-check.log on PC). First run finished in 8.80s checking all three crates from the int6 paths. Warnings only, all pre-existing: fo3_esm unused import `Read` + unused_mut (2), fo3_gamebryo_core unused_assignments (1), manifest unused-dependency warnings (thiserror in fo3_esm, slotmap in fo3_gamebryo_core — the same pair already on record in STEP2-STATUS). NO integration-only compile errors.
- No tests run in this lane (compile smoke only, per brief); no ledger rows flipped.

## FINAL RESULT (S2-INT-2, 2026-12-05)
- Integration branch port/int-20261205 in A:\Project\openfo3-int6: **FINAL HEAD 0c2567263174ed6f7d014386dee54bc942e10eea**, tree CLEAN (re-verified after removing the temporary refs/int2/* fetch refs; HEAD unchanged).
- 4/4 capped stacks merged, 4 merge commits, **0 conflicts** (all lib.rs overlaps auto-merged; unions verified by grep).
- Caps respected: all 4 caps are ancestors of HEAD; excluded tips be6681f (NEXT17) and 5094afb (CA-11) are NOT ancestors.
- port/main untouched (2413b32ac513cdb9246e4c3a1eea08acc6cc9bcc).
- Telemetry after: A: free 112.31 GB, C: free 32.37 GB — both above the 30 GB floor.
- No pushes, no GitHub writes. EXE-2 release build is a separate lane (not run here).
Status: COMPLETE.

