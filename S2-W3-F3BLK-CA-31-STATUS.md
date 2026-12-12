# S2-W3-F3BLK-CA-31 status — f3blk_00ca0000 frontier, thirty-first slice (ledger-S026)

- Lane start: 2026-12-05 11:19 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-30 commit 9c68a297ae41a0b4f6e190f8e7d78a2d21be9cfc (verified: PC HEAD == 9c68a29, branch port/s2-w05, tree clean — git status --porcelain empty).
- Scope: next 25 initializer rows in VA order starting at exe frontier 0x00cb1b20 (to verify), target crates/fo3_ui/src/setting_collection.rs (new block THIRTY_FIRST_BLOCK_SETTINGS), header counts 750→775, blocks 30→31, +2 tests. Expected ledger-S026 lines 753–777.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 to re-verify). Scripts/output: step2-scratch-ca31/.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 103 passed / 0 failed (CA-30 baseline 101/0 + 2 new tests). A count of 101 = stale-binary signature, never accept.
- FRONTIER VERIFIED in exe: 0x00cb1b20 fMineExteriorRadiusMult, object 0x00f6074c, bits 0x3f800000 (f32 1.0), thunk 0x00d8da40 — matches brief exactly. Exe MD5 cca1519163124089e768cfe336c416a5 re-verified this lane.
- Base tree: CA-30 tree_new copied to step2-scratch-ca31/tree_new + tree_base; setting_collection.rs SHA-256 e45e848c… / lib.rs acf1ec21… = CA-30 recorded post-commit hashes (= HEAD 9c68a29 content).

## Pre-code candidate table (ledger-S026 lines 753–777, all verdicts read this lane) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True)

| # | VA | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|
| 1 | 0x00cb1b20 | 0x00f6074c | fMineExteriorRadiusMult | 0x3f800000 (f32 1.0) | 0x00d8da40 | 関数がない未実装 | absent |
| 2 | 0x00cb1b80 | 0x00f60758 | iMineDisarmExperience | 0x00000000 (i32 0) | 0x00d8da50 | 関数がない未実装 | absent |
| 3 | 0x00cb1be0 | 0x00f60764 | fArrowOptimalDistance | 0x447a0000 (f32 1000) | 0x00d8da60 | 関数がない未実装 | absent |
| 4 | 0x00cb1c40 | 0x00f60770 | fArrowMaxDistance | 0x44fa0000 (f32 2000) | 0x00d8da70 | 関数がない未実装 | absent |
| 5 | 0x00cb1ca0 | 0x00f6077c | fGrenadeRestitution | 0x00000000 (f32 0) | 0x00d8da80 | 関数がない未実装 | absent |
| 6 | 0x00cb1d00 | 0x00f60788 | fGrenadeFriction | 0x00000000 (f32 0) | 0x00d8da90 | 関数がない未実装 | absent |
| 7 | 0x00cb1d60 | 0x00f60794 | fProjectileInventoryGrenadeTimer | 0x40000000 (f32 2) | 0x00d8daa0 | 関数がない未実装 | absent |
| 8 | 0x00cb1dc0 | 0x00f607a0 | fProjectileInventoryGrenadeFreakoutTime | 0x3f000000 (f32 0.5) | 0x00d8dab0 | 関数がない未実装 | absent |
| 9 | 0x00cb1e20 | 0x00f607ac | iProjectileMineShooterCanTrigger | 0x00000000 (i32 0) | 0x00d8dac0 | 関数がない未実装 | absent |
| 10 | 0x00cb1e80 | 0x00f607b8 | fRockitDamageBonusWeightMult | 0x00000000 (f32 0) | 0x00d8dad0 | 関数がない未実装 | absent |
| 11 | 0x00cb1ee0 | 0x00f607c4 | fRockitDamageBonusWeightMin | 0x00000000 (f32 0) | 0x00d8dae0 | 関数がない未実装 | absent |
| 12 | 0x00cb1f40 | 0x00f607d0 | fMinesDelayMin | 0x3dcccccd (f32 0.1) | 0x00d8daf0 | 関数がない未実装 | absent |
| 13 | 0x00cb1fa0 | 0x00f607dc | fMinesBlinkMax | 0x40000000 (f32 2) | 0x00d8db00 | 関数がない未実装 | absent |
| 14 | 0x00cb2000 | 0x00f607e8 | fMinesBlinkSlow | 0x3e800000 (f32 0.25) | 0x00d8db10 | 関数がない未実装 | absent |
| 15 | 0x00cb2060 | 0x00f607f4 | fMinesBlinkFast | 0x3dcccccd (f32 0.1) | 0x00d8db20 | 関数がない未実装 | absent |
| 16 | 0x00cb20c0 | 0x00f60800 | fEnemyHealthBarTimer | 0x40b00000 (f32 5.5) | 0x00d8db30 | 関数がない未実装 | absent |
| 17 | 0x00cb2120 | 0x00f6080c | fCombatMaxHoldScore | 0x41f00000 (f32 30) | 0x00d8db40 | 関数がない未実装 | absent |
| 18 | 0x00cb2180 | 0x00f60818 | fWeaponClutterKnockMult | 0x443b8000 (f32 750) | 0x00d8db50 | 関数がない未実装 | absent |
| 19 | 0x00cb21e0 | 0x00f60824 | fWeaponClutterKnockMaxWeaponMass | 0x40a00000 (f32 5) | 0x00d8db60 | 関数がない未実装 | absent |
| 20 | 0x00cb2240 | 0x00f60830 | fWeaponClutterKnockMinClutterMass | 0x41700000 (f32 15) | 0x00d8db70 | 関数がない未実装 | absent |
| 21 | 0x00cb22a0 | 0x00f6083c | fWeaponClutterKnockBipedScale | 0x40a00000 (f32 5) | 0x00d8db80 | 関数がない未実装 | absent |
| 22 | 0x00cb2300 | 0x00f60848 | sBloodParticleDefault | 0x00ded580 (string ptr → "Effects\\BloodSpray.nif") | 0x00d8db90 | 関数がない未実装 | absent |
| 23 | 0x00cb2360 | 0x00f60854 | sDismemberParticleDefault | 0x00ded5b0 (string ptr → "Gore\\BloodSprayLimb01.nif") | 0x00d8dba0 | 関数がない未実装 | absent |
| 24 | 0x00cb23c0 | 0x00f60860 | sDismemberRobotParticleDefault | 0x00ded5e8 (string ptr → "Gore\\RobotLimbSpray01.nif") | 0x00d8dbb0 | 関数がない未実装 | absent |
| 25 | 0x00cb2420 | 0x00f6086c | sBloodTextureDefault | 0x00ded624 (string ptr → "Effects\\blooddecal.dds") | 0x00d8dbc0 | 関数がない未実装 | absent |

- Exe audit summary: all 25 initializers + frontier share ONE identical 28-instruction normalized signature — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (slot +4 = Register). Object VAs read from each initializer's push AND its thunk, never stride-computed (deltas happened to be uniform 0xc here, but each was read individually). No modernization-layer forwarding thunk in this span. No row stopped.
- Type per row from exe: 19 f32 rows + TWO i32 rows (#2 iMineDisarmExperience=0, #9 iProjectileMineShooterCanTrigger=0) + FOUR string-pointer rows (#22–25, 's' prefix; value slot holds a pointer to the default string shown above — same handling as the established sFirstPersonSkeleton precedent in block 7: store the pointer bits, assert value_bits only).
- 0x53-gate: every name starts 'f' (0x66), 'i' (0x69) or 's' (0x73) — none equals 0x53, gate branch never taken for all 25 rows.
- Next frontier row (verified in exe, NOT implemented): 0x00cb2480 sBloodParticleMeleeDefault, object 0x00f60878, bits 0x00ded654 (string ptr → "Effects\\ImpactMeleeBloodSpray01.nif"), thunk 0x00d8dbd0.
- AGGREGATE VERIFICATION (before testing): first 750 entries of the new 775-entry aggregate are an EXACT prefix of the CA-30 base array, 775 distinct entries, tail = the 25 new block-31 initializer fns in exe VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits (299 added lines in setting_collection.rs).
- VM VERIFICATION (before transfer): flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite PASS — **103 passed, 0 failed** (100 unit incl. 2 new thirty-first-block tests and 775-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-30 was 101/0, +2 as expected — expectation stated above BEFORE running).
- Stage: transfer to PC + commit done.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **1a4d51c2decd9508074b68bdf7390e84d8107b60** on port/s2-w05, stacked on 9c68a29 (CA-30). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 300 insertions, 5 deletions — identical shape to CA-30). Post-commit tree verified clean, HEAD = 1a4d51c.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: THIRTY_FIRST_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 750→775 / 30→31 blocks; lib.rs exports THIRTY_FIRST_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (added-lines grep: ZERO hits; only hex literals are value-bit patterns). Unit tests in established style: thirty_first_block_settings_carry_measured_names_and_value_bits (19 f32 reads + 2 i32 reads: iMineDisarmExperience=0, iProjectileMineShooterCanTrigger=0 + 4 string-pointer rows asserted by value_bits) and register_inserts_each_thirty_first_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 775 with thirty-first-block lookup.
- Implemented rows (25, VA order 0x00cb1b20–0x00cb2420): fMineExteriorRadiusMult, iMineDisarmExperience, fArrowOptimalDistance, fArrowMaxDistance, fGrenadeRestitution, fGrenadeFriction, fProjectileInventoryGrenadeTimer, fProjectileInventoryGrenadeFreakoutTime, iProjectileMineShooterCanTrigger, fRockitDamageBonusWeightMult, fRockitDamageBonusWeightMin, fMinesDelayMin, fMinesBlinkMax, fMinesBlinkSlow, fMinesBlinkFast, fEnemyHealthBarTimer, fCombatMaxHoldScore, fWeaponClutterKnockMult, fWeaponClutterKnockMaxWeaponMass, fWeaponClutterKnockMinClutterMass, fWeaponClutterKnockBipedScale, sBloodParticleDefault, sDismemberParticleDefault, sDismemberRobotParticleDefault, sBloodTextureDefault.
- Transferred-file SHA-256 verified on PC before commit (raw CRLF bytes: setting_collection.rs 92eb9a09…, lib.rs a141556f… — both matched VM-side hashes, re-verified in-place in the worktree after copy).
- Pre-commit PC process check: a cargo/rustc pair WAS running but against A:\Project\openfo3-int6 (fo3_viewer release build), NOT against w05 — no conflict, proceeded per brief (wait only required for a w05 build).
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE. All 25 candidate rows implemented.
- Next frontier row: 0x00cb2480 (sBloodParticleMeleeDefault, object 0x00f60878, bits 0x00ded654 string ptr → "Effects\ImpactMeleeBloodSpray01.nif", thunk 0x00d8dbd0 — exe-verified this lane, NOT implemented).
- Lane DONE 2026-12-05 ~11:24 JST.
