# S2-BATCH-F3BLK-CA-54 status — PC batch verification, ledger-S026 lines 1328–1352

- Lane: S2-BATCH-F3BLK-CA-54. Start 2026-12-05 14:14 JST. Running: gate + baseline count first, then telemetry, snapshot lock, snapshot build/test, tripwire, flip.
- Implementation: 6c9f9c570abc5acc474dab557e5f30393abb51af (PC A:\Project\openfo3-s2-w05, branch port/s2-w05). RA-CA-54 PASS 25/25, CK-CA-54 PASS.
- Scope: ONLY field 5 of ledger-S026.tsv lines 1328–1352 → 合格, if gate + telemetry + tripwire (149/0 + both slice-54 tests) + baseline 1325 all pass. Post-flip target 1350.
- Gate: PASS — grep of RA record for all listed unproven markers: ZERO hits (grep exit 1).
- Baseline: PASS — pre-edit field-5 合格 count exactly 1,325; whole file 0 lines with !=8 fields.
- Telemetry (PC, before build): RAM used 48.8%, GPU temp 44 C (nvidia-smi), A: free 108 GB, C: free 31.1 GB (both >=30 GB OK).
- Lock scan: no s2snap-w05.*.lock present; wrote own A:\tmp\s2snap-w05.batch-ca54.lock.
- Snapshot build: script A:\Project\openfo3-re\staging\batch-ca54.ps1 SHA-256 323325b6201b87fb7aa0133d7cb2b3693a1ad1cb179c7dfd256ace3b869ade22 (PC hash == VM hash), detached WMI PID 24472, archive of 6c9f9c57 extracted to A:\tmp\s2snap-w05, all extracted mtimes reset to now, target A:\tmp\s2t-snap-w05, CARGO_BUILD_JOBS=3. Live worktree not touched for build (only git archive source).
- Check: cargo check -p fo3_ui exit 0 (A:\tmp\batch-ca54-check.log, CHECK_EXIT=0).
- Test tripwire: PASS EXACT — cargo test -p fo3_ui TEST_EXIT=0, total 149 passed / 0 failed (146 unit + 1 golden_formulas + 2 golden_real_data + 0 doc). Both new tests present by name: fifty_fourth_block_settings_carry_measured_names_and_value_bits, register_inserts_each_fifty_fourth_block_setting_once_and_lookup_finds_it. Not the 147 stale-binary signature.
- FLIP DONE: ledger-S026 lines 1328–1352 field 5 → 合格 only. Independent verification: awk field-5 recount = 1,350; whole file 0 lines with !=8 fields; byte-diff vs pre-flip copy = exactly lines 1328–1352 changed and only field 5 differs in each; neighbours untouched (1327 already 合格 from CA-53, 1353 still 関数がない未実装).
- Flip list (25 rows: line — name — object VA):
  1328 fPlayerDetectActorValue 0x00f62288 · 1329 fMoveOneCrippledLegSpeedMult 0x00f62294 · 1330 fMoveTwoCrippledLegsSpeedMult 0x00f622a0 · 1331 fSkillUseExp 0x00f622ac · 1332 fSkillUseFactor 0x00f622b8 · 1333 fImpactShaderMaxDistance 0x00f622c4 · 1334 fImpactShaderMinMagnitude 0x00f622d0 · 1335 fImpactShaderMaxMagnitude 0x00f622dc · 1336 fHealingRateSleepingBase 0x00f622e8 · 1337 fHealingRateSleepingMult 0x00f622f4 · 1338 iMaxCharacterLevel 0x00f62300 · 1339 iXPBase 0x00f6230c · 1340 iXPBumpBase 0x00f62318 · 1341 iLevelUpSkillPointsBase 0x00f62324 · 1342 iLevelUpSkillPointsInterval 0x00f62330 · 1343 fDiffMultHPToPCVE 0x00f6233c · 1344 fDiffMultHPToPCE 0x00f62348 · 1345 fDiffMultHPToPCN 0x00f62354 · 1346 fDiffMultHPToPCH 0x00f62360 · 1347 fDiffMultHPToPCVH 0x00f6236c · 1348 fDiffMultHPByPCVE 0x00f62378 · 1349 fDiffMultHPByPCE 0x00f62384 · 1350 fDiffMultHPByPCN 0x00f62390 · 1351 fDiffMultHPByPCH 0x00f6239c · 1352 fDiffMultHPByPCVH 0x00f623a8
- Pre count: 1,325. Post count: 1,350 (+25). (This lane's flip only; no cumulative totals recorded.)
- Lock: A:\tmp\s2snap-w05.batch-ca54.lock REMOVED at end, confirmed absent (LOCK_EXISTS=False).
- Stage: COMPLETE.
