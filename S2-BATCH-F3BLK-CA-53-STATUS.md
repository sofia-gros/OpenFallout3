# S2-BATCH-F3BLK-CA-53 status — PC batch verify + ledger flip for CA-53

- Lane: S2-BATCH-F3BLK-CA-53, PC batch lane (snapshot build + flip). Start 2026-12-05 14:11 JST.
- Scope: verify commit 1fa95135fe3e877c58d22fb0b0d47e92208b86ba (25 Setting-initializer rows, ledger-S026 lines 1303-1327) via snapshot build in A:\tmp\s2snap-w05 / target A:\tmp\s2t-snap-w05, then flip ONLY field 5 of those 25 ledger rows to 合格 on exact tripwire PASS.
- Count sequence (Improvement #18): CA-51 -> 1,275 -> BATCH-CA-52-R flips CA-52 (+25 -> 1,300) -> THIS lane flips CA-53 (+25 -> 1,325). Expected PRE-EDIT count exactly 1,300.
- Pre-edit count observed at start: 1300 (proceed case; CA-52 flip has landed).
- Gate: PASS - grep of RA record for all listed unproven markers: ZERO hits. RA verdict PASS 25/25, no code defects. ("Skeleton seams (RA-settled, spot re-verified only)" carries settled values with reasons; frontier spot-check concerns line 1328 / CA-54, out of scope - neither is a listed marker nor a blocking seam.)
- Telemetry (PC, before build): RAM used 49.6%, GPU temp 44 C, A: free 108 GB, C: free 31.1 GB (both >=30 GB OK).
- Lock scan: no s2snap-w05.*.lock present (CA-52-R lock already removed); writing A:\tmp\s2snap-w05.batch-ca53.lock.
- Snapshot build: script A:\Project\openfo3-re\staging\batch-ca53.ps1 (PC SHA-256 == VM decc42be94276843c033ae4b5c29124b0742063db7f3236a34b403f416d12d89), detached WMI PID 19728, archive of commit 1fa9513 extracted to A:\tmp\s2snap-w05, all extracted mtimes reset to now, target A:\tmp\s2t-snap-w05, CARGO_BUILD_JOBS=3.
- Check: cargo check -p fo3_ui exit 0 (A:\tmp\batch-ca53-check.log, CHECK_EXIT=0).
- Test tripwire: PASS EXACT - cargo test -p fo3_ui TEST_EXIT=0, total 147 passed / 0 failed (144 unit + 1 golden_formulas + 2 golden_real_data + 0 doc). Both new tests present by name: fifty_third_block_settings_carry_measured_names_and_value_bits, register_inserts_each_fifty_third_block_setting_once_and_lookup_finds_it. Not the 145 stale-binary signature.
- FLIP DONE: ledger-S026 lines 1303-1327 field5 -> 合格 only. Independent verification: awk field-5 recount = 1,325; whole file 0 lines with !=8 fields; flipped range all 合格 with 8 fields; neighbours untouched (1302 already 合格 from CA-52, 1328 still 関数がない未実装).
- Flip list (25): fZKeyMaxForceScaleHigh, fZKeyMaxForceScaleLow, fZKeyMaxForceWeightHigh, fZKeyMaxForceWeightLow, fZKeyMaxContactMassRatio, fZKeyMaxContactDistance, fZKeyComplexHelperMinDistance, fZKeyComplexHelperScale, fZKeyComplexHelperWeightMax, fZKeyComplexHelperWeightMin, fCommentOnPlayerActionsTimer, fSayOncePerDayInfoTimer, fCommentOnPlayerKnockingThings, sRagdollDataDefault, fCameraShakeTime, fCameraShakeFadeTime, fCameraShakeMultMin, fCameraShakeDistMin, fCameraShakeDistFadeStart, fCameraShakeDistFadeDelta, fCameraShakeExplosionDistMult, fLockSkillBase, fVATSSmartCameraCheckStepDistance, fVATSSmartCameraCheckStepCount, fVATSSmartCameraCheckHeight.
- Pre count: 1,300. Post count: 1,325 (+25). (This lane's flip only; no cumulative totals recorded.)
- Lock: A:\tmp\s2snap-w05.batch-ca53.lock REMOVED at end, confirmed absent (LOCK_EXISTS=False).
- Stage: COMPLETE.
