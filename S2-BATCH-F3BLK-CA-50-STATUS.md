# S2-BATCH-F3BLK-CA-50 status — PC batch lane (snapshot build + ledger flip)

- Lane: S2-BATCH-F3BLK-CA-50, PC batch. Start 2026-12-05 14:03 JST.
- Scope: verify commit 9a40e5c32628a50cd5568d2bbcd38e4796b081f0 (25 Setting-initializer rows, ledger-S026 lines 1228-1252) via snapshot build on PC, then flip exactly those 25 rows to field5=合格 if tripwire passes.
- Baseline: coordinator-measured ledger-S026 pre-flip count = 1,225 合格 (must verify before edit).
- Evidence chain (on record, not re-run): implementation S2-F3BLK-CA-50 @9a40e5c, RA PASS 25/25, CK PASS.
- Stage: status written; unproven-marker gate next.
- Gate: PASS - grep of RA record for unproven markers: NO hits.
- Pre-flip ledger count verified locally: 1,225 (matches coordinator baseline).
- Telemetry (PC, before build): RAM used 49.8%, GPU temp 43.8 C, A: free 108.3 GB, C: free 31.1 GB (both >=30 GB OK).
- Lock: no s2snap-w05.*.lock existed; wrote A:\tmp\s2snap-w05.batch-ca50.lock.
- Stage: snapshot build running from 14:0x JST.
snapshot build running since 14:04 JST, check/test in progress
- Snapshot: git archive of 9a40e5c32628a50cd5568d2bbcd38e4796b081f0 extracted to A:\tmp\s2snap-w05, all mtimes reset to now; target A:\tmp\s2t-snap-w05, CARGO_BUILD_JOBS=3, detached WMI launch PID 2056.
- Check: cargo check -p fo3_ui exit 0 (A:\tmp\batch-ca50-check.log).
- Test tripwire: PASS EXACT - cargo test -p fo3_ui exit 0, total 141 passed / 0 failed (138 unit + 1 golden_formulas + 2 golden_real_data + 0 doc). Both new tests present by name: fiftieth_block_settings_carry_measured_names_and_value_bits, register_inserts_each_fiftieth_block_setting_once_and_lookup_finds_it.
- FLIP DONE: ledger-S026 lines 1228-1252 field5 -> 合格 only; 8 fields preserved on all flipped lines (independent awk recount + spot-check).
- Flip list (25): iClassCrusader, iClassScout, iClassArcher, iClassRogue, iClassThief, iClassMonk, iClassSorcerer, iClassBattlemage, iClassWitchhunter, iClassSpellsword, iClassNightblade, iClassCharactergenClass, fEssentialDeathTime, fEssentialHealthPercentReGain, iNumberActorsGoThroughLoadDoorInCombat, fMaxArmorRating, fPlayerMaxResistance, fPlayerDropDistance, iActivatePickLength, fObjectHitWeaponReach, fObjectHitH2HReach, fObjectHitOneHandReach, fObjectHitTwoHandReach, fRemoveExcessDeadTime, iRemoveExcessDeadCount.
- Pre count: 1,225. Post count: 1,250 (+25). (This lane's flip only; no cumulative totals recorded.)
- Lock removed: A:\tmp\s2snap-w05.batch-ca50.lock deleted, confirmed absent.
- Note: live worktree HEAD at snapshot time read 9b3c3e31 (moved past 9a40e5c by other work); snapshot was built strictly from the archived 9a40e5c commit, so unaffected.
