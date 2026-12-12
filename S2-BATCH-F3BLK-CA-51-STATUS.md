# S2-BATCH-F3BLK-CA-51 status — PC batch flip lane

- Lane: S2-BATCH-F3BLK-CA-51, PC batch (snapshot build + ledger flip). Start 2026-12-05 14:06 JST.
- Scope: ledger-S026 lines 1253-1277 (25 rows), commit 9b3c3e31ce92c201c4f18338661746d2a1b59046 on PC A:\Project\openfo3-s2-w05.
- Baseline: ledger-S026 pre-edit expected 1250 pass (coordinator-measured); verify before edit.
- Stage: starting - unproven-marker gate, telemetry, snapshot build.
- Evidence: Impl S2-F3BLK-CA-51 @9b3c3e3, RA PASS 25/25, CK PASS, PC test record fo3_ui 143/0.
- Tripwire: fo3_ui 143 passed / 0 failed exactly, with two new fifty-first-block tests by name.
- Gate: PASS - grep of RA record for unproven markers: NO hits.
- Pre-flip ledger count verified locally: 1,250 (matches coordinator baseline).
- Telemetry (PC, before build): RAM used 49%, GPU temp 43.94 C, A: free 108.2 GB, C: free 31.1 GB (both >=30 GB OK).
- Lock: no s2snap-w05*.lock from another lane existed; wrote A:\tmp\s2snap-w05.batch-ca51.lock.
- Snapshot build running since 2026-12-05 ~14:09 JST, detached WMI PID 30624, script A:\Project\openfo3-re\staging\batch-ca51.ps1, snapshot A:\tmp\s2snap-w05, target A:\tmp\s2t-snap-w05, mtimes reset to now after archive extract.
- Check: cargo check -p fo3_ui exit 0 (A:\tmp\batch-ca51-check.log, CHECK_EXIT=0).
- Test tripwire: PASS EXACT - cargo test -p fo3_ui exit 0, total 143 passed / 0 failed (140 unit + 1 golden_formulas + 2 golden_real_data + 0 doc). Both new tests present by name: fifty_first_block_settings_carry_measured_names_and_value_bits, register_inserts_each_fifty_first_block_setting_once_and_lookup_finds_it.
- FLIP DONE: ledger-S026 lines 1253-1277 field5 -> 合格 only; 8 fields preserved on all flipped lines (independent awk recount + python field-count check: 0 bad lines in whole file, range all pass).
- Flip list (25): iRemoveExcessDeadTotalActorCount, fRemoveExcessComplexDeadTime, iRemoveExcessDeadComplexCount, iRemoveExcessDeadComplexTotalActorCount, fActorAnimZAdjust, fDeathSoundMaxDistance, iMerchantRespawnDay1, iMerchantRespawnDay2, fExplosionForceKnockdownMinimum, fExplosionForceClutterUpBias, fExplosionForceMultLinear, fExplosionForceMultAngular, fExplosionLOSBuffer, fExplosionImageSpaceSwapPower, sExplosionSplashParticles, fExplosionSplashRadius, fExplosionMaxImpulse, fExplosionLOSBufferDistance, fExplosionWaterRadiusRatio, fExplosionSourceRefMult, iNumExplosionDecalCDPoint, fGameplayImpulseScale, fGameplayImpulseMultTrap, fGameplayImpulseMultBiped, fGameplayImpulseMultProp.
- Pre count: 1,250. Post count: 1,275 (+25). (This lane's flip only; no cumulative totals recorded.)
- Lock removed: A:\tmp\s2snap-w05.batch-ca51.lock deleted, confirmed absent (LOCK_EXISTS=False).
