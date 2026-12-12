# S2-W3-F3BLK-CA-32 status — f3blk_00ca0000 frontier, thirty-second slice (ledger-S026)

- Lane start: 2026-12-05 11:24 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-31 commit 1a4d51c2decd9508074b68bdf7390e84d8107b60 (to verify: PC HEAD == 1a4d51c, branch port/s2-w05, tree clean).
- Scope: next 25 initializer rows in VA order starting at exe frontier 0x00cb2480 (to verify), target crates/fo3_ui/src/setting_collection.rs (new block THIRTY_SECOND_BLOCK_SETTINGS), header counts 775→800, blocks 31→32, +2 tests. Expected ledger-S026 lines 778–802.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 to re-verify). Scripts/output: step2-scratch-ca32/.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 105 passed / 0 failed (CA-31 baseline 103/0 + 2 new tests). A count of 103 = stale-binary signature, never accept.
- Base VERIFIED: PC HEAD == 1a4d51c2decd9508074b68bdf7390e84d8107b60, branch port/s2-w05, tree clean (git status --porcelain empty). Exe MD5 cca1519163124089e768cfe336c416a5 re-verified this lane. Base tree hashes: setting_collection.rs 92eb9a09… / lib.rs a141556f… = CA-31 recorded post-commit hashes.
- FRONTIER VERIFIED in exe: 0x00cb2480 sBloodParticleMeleeDefault, object 0x00f60878, bits 0x00ded654 (string ptr → "Effects\\ImpactMeleeBloodSpray01.nif"), thunk 0x00d8dbd0 — matches brief exactly.

## Pre-code candidate table (ledger-S026 lines 778–802, all verdicts read this lane from the canonical ledger) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True)

| # | VA | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|
| 1 | 0x00cb2480 | 0x00f60878 | sBloodParticleMeleeDefault | 0x00ded654 (string ptr → "Effects\\ImpactMeleeBloodSpray01.nif") | 0x00d8dbd0 | 関数がない未実装 | absent |
| 2 | 0x00cb24e0 | 0x00f60884 | sImpactParticleMetalDefault | 0x00ded694 (string ptr → "Effects\\ImpactBallisticMetal01.nif") | 0x00d8dbe0 | 関数がない未実装 | absent |
| 3 | 0x00cb2540 | 0x00f60890 | sImpactParticleConcreteDefault | 0x00ded6d4 (string ptr → "Effects\\ImpactBallisticConcrete01.nif") | 0x00d8dbf0 | 関数がない未実装 | absent |
| 4 | 0x00cb25a0 | 0x00f6089c | sImpactParticleWoodDefault | 0x00ded71c (string ptr → "Effects\\ImpactBallisticWood01.nif") | 0x00d8dc00 | 関数がない未実装 | absent |
| 5 | 0x00cb2600 | 0x00f608a8 | fDeathForceForceMin | 0x420c0000 (f32 35) | 0x00d8dc10 | 関数がない未実装 | absent |
| 6 | 0x00cb2660 | 0x00f608b4 | fDeathForceForceMax | 0x42aa0000 (f32 85) | 0x00d8dc20 | 関数がない未実装 | absent |
| 7 | 0x00cb26c0 | 0x00f608c0 | fDeathForceDamageMin | 0x00000000 (f32 0) | 0x00d8dc30 | 関数がない未実装 | absent |
| 8 | 0x00cb2720 | 0x00f608cc | fDeathForceDamageMax | 0x42480000 (f32 50) | 0x00d8dc40 | 関数がない未実装 | absent |
| 9 | 0x00cb2780 | 0x00f608d8 | fDeathForceRangedForceMin | 0x41a00000 (f32 20) | 0x00d8dc50 | 関数がない未実装 | absent |
| 10 | 0x00cb27e0 | 0x00f608e4 | fDeathForceRangedForceMax | 0x42200000 (f32 40) | 0x00d8dc60 | 関数がない未実装 | absent |
| 11 | 0x00cb2840 | 0x00f608f0 | fDeathForceRangedDamageMin | 0x3dcccccd (f32 0.1) | 0x00d8dc70 | 関数がない未実装 | absent |
| 12 | 0x00cb28a0 | 0x00f608fc | fDeathForceRangedDamageMax | 0x41200000 (f32 10) | 0x00d8dc80 | 関数がない未実装 | absent |
| 13 | 0x00cb2900 | 0x00f60908 | iAINPCRacePowerChance | 0x00000005 (i32 5) | 0x00d8dc90 | 関数がない未実装 | absent |
| 14 | 0x00cb2960 | 0x00f60914 | sNormalWeaponsResisted | 0x00ded83c (string ptr → "Your attack has no effect.") | 0x00d8dca0 | 関数がない未実装 | absent |
| 15 | 0x00cb29c0 | 0x00f60920 | iCombatHighPriorityModifier | 0x00000064 (i32 100) | 0x00d8dcb0 | 関数がない未実装 | absent |
| 16 | 0x00cb2a20 | 0x00f6092c | fAICombatUnreachableTargetPriorityMult | 0x3f666666 (f32 0.9) | 0x00d8dcc0 | 関数がない未実装 | absent |
| 17 | 0x00cb2a80 | 0x00f60938 | fAICombatNoTargetLOSPriorityMult | 0x3f800000 (f32 1.0) | 0x00d8dcd0 | 関数がない未実装 | absent |
| 18 | 0x00cb2ae0 | 0x00f60944 | iPerkAttackDisarmChance | 0x00000005 (i32 5) | 0x00d8dce0 | 関数がない未実装 | absent |
| 19 | 0x00cb2b40 | 0x00f60950 | iPerkBlockDisarmChance | 0x00000005 (i32 5) | 0x00d8dcf0 | 関数がない未実装 | absent |
| 20 | 0x00cb2ba0 | 0x00f6095c | iPerkBlockStaggerChance | 0x00000005 (i32 5) | 0x00d8dd00 | 関数がない未実装 | absent |
| 21 | 0x00cb2c00 | 0x00f60968 | iPerkMarksmanKnockdownChance | 0x00000005 (i32 5) | 0x00d8dd10 | 関数がない未実装 | absent |
| 22 | 0x00cb2c60 | 0x00f60974 | iPerkMarksmanParalyzeChance | 0x00000005 (i32 5) | 0x00d8dd20 | 関数がない未実装 | absent |
| 23 | 0x00cb2cc0 | 0x00f60980 | iPerkHandToHandBlockRecoilChance | 0x00000019 (i32 25) | 0x00d8dd30 | 関数がない未実装 | absent |
| 24 | 0x00cb2d20 | 0x00f6098c | fPerkLightArmorMasterRatingMult | 0x3fc00000 (f32 1.5) | 0x00d8dd40 | 関数がない未実装 | absent |
| 25 | 0x00cb2d80 | 0x00f60998 | iPerkLightArmorMasterMinSum | 0x00000005 (i32 5) | 0x00d8dd50 | 関数がない未実装 | absent |

- Exe audit summary: all 25 initializers + frontier share ONE identical 28-instruction normalized signature — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (slot +4 = Register). Object VAs read from each initializer's push AND its thunk, never stride-computed (deltas happened to be uniform 0xc here, but each was read individually). No modernization-layer forwarding thunk in this span. No row stopped.
- Type per row from exe: 11 f32 rows + NINE i32 rows (#13,15,18–23,25) + FIVE string-pointer rows (#1–4, #14, 's' prefix; value slot holds a pointer to the default string shown above — same handling as the established sFirstPersonSkeleton precedent: store the pointer bits, assert value_bits only).
- 0x53-gate: every name starts 'f' (0x66), 'i' (0x69) or 's' (0x73) — none equals 0x53, gate branch never taken for all 25 rows.
- Next frontier row (verified in exe, NOT implemented): 0x00cb2de0 fCombatGiantCreatureReachMult, object 0x00f609a4, bits 0x40000000 (f32 2.0), thunk 0x00d8dd60.
- AGGREGATE VERIFICATION (before testing): first 775 entries of the new 800-entry aggregate are an EXACT prefix of the CA-31 base array, 800 distinct entries, tail = the 25 new block-32 initializer fns in exe VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits (299 added lines in setting_collection.rs).
- VM VERIFICATION (before transfer): flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite PASS — **105 passed, 0 failed** (102 unit incl. 2 new thirty-second-block tests and 800-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-31 was 103/0, +2 as expected — expectation stated above BEFORE running).
- Stage: transfer to PC + commit done.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **2856bb1a436a33abb823d963950b5c5896a5e3c8** on port/s2-w05, stacked on 1a4d51c (CA-31). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 300 insertions, 5 deletions — identical shape to CA-31). Post-commit tree verified clean, HEAD = 2856bb1.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: THIRTY_SECOND_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 775→800 / 31→32 blocks; lib.rs exports THIRTY_SECOND_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (added-lines grep: ZERO hits; only hex literals are value-bit patterns). Unit tests in established style: thirty_second_block_settings_carry_measured_names_and_value_bits (11 f32 reads + 9 i32 reads: iAINPCRacePowerChance=5, iCombatHighPriorityModifier=100, iPerkAttackDisarmChance=5, iPerkBlockDisarmChance=5, iPerkBlockStaggerChance=5, iPerkMarksmanKnockdownChance=5, iPerkMarksmanParalyzeChance=5, iPerkHandToHandBlockRecoilChance=25, iPerkLightArmorMasterMinSum=5 + 5 string-pointer rows asserted by value_bits) and register_inserts_each_thirty_second_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 800 with thirty-second-block lookup.
- Implemented rows (25, VA order 0x00cb2480–0x00cb2d80): sBloodParticleMeleeDefault, sImpactParticleMetalDefault, sImpactParticleConcreteDefault, sImpactParticleWoodDefault, fDeathForceForceMin, fDeathForceForceMax, fDeathForceDamageMin, fDeathForceDamageMax, fDeathForceRangedForceMin, fDeathForceRangedForceMax, fDeathForceRangedDamageMin, fDeathForceRangedDamageMax, iAINPCRacePowerChance, sNormalWeaponsResisted, iCombatHighPriorityModifier, fAICombatUnreachableTargetPriorityMult, fAICombatNoTargetLOSPriorityMult, iPerkAttackDisarmChance, iPerkBlockDisarmChance, iPerkBlockStaggerChance, iPerkMarksmanKnockdownChance, iPerkMarksmanParalyzeChance, iPerkHandToHandBlockRecoilChance, fPerkLightArmorMasterRatingMult, iPerkLightArmorMasterMinSum.
- Transferred-file SHA-256 verified on PC before commit (raw CRLF bytes: setting_collection.rs da1e50e3…, lib.rs bf8bf2f1… — both matched VM-side hashes, re-verified in-place in the worktree after copy).
- Pre-commit PC process check: a cargo process WAS running (`cargo test -p fo3_esm`, PID 28324) but w05 has NO target directory at all (Test-Path False), so it cannot be building against w05 — no conflict, proceeded per brief (wait only required for a w05 build).
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE. All 25 candidate rows implemented.
- Next frontier row: 0x00cb2de0 (fCombatGiantCreatureReachMult, object 0x00f609a4, bits 0x40000000 f32 2.0, thunk 0x00d8dd60 — exe-verified this lane, NOT implemented).
- Lane DONE 2026-12-05 ~11:47 JST.
