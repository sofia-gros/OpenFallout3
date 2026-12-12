# S2-W3-F3BLK-CA-36 status — f3blk frontier, thirty-sixth slice (ledger-S026)

- Lane start: 2026-12-05 11:49 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-35 commit 4cf346b1180f76325cfe716c87839822608888b7 (expected HEAD).
- Scope: next 25 initializer rows in VA order starting at exe frontier 0x00cb4a00 fCombatUnarmedCritDamageMult, target crates/fo3_ui/src/setting_collection.rs (new block THIRTY_SIXTH_BLOCK_SETTINGS), header counts 875→900, blocks 35→36, +2 tests. Expected ledger-S026 lines 878–902.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 — VERIFIED this lane). Scripts/output: step2-scratch-ca36/.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 113 passed / 0 failed (CA-35 baseline 111/0 + 2 new tests). A count of 111 = stale-binary signature, never accept.
- Base VERIFIED: PC HEAD == 4cf346b1180f76325cfe716c87839822608888b7, branch port/s2-w05, tree clean. Exe MD5 verified this lane.
- FRONTIER VERIFIED in exe: 0x00cb4a00 fCombatUnarmedCritDamageMult, object 0x00f60d28, bits 0x3f000000 (f32 0.5), thunk 0x00d8e210 — matches brief exactly.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] VM tests [x] PC transfer + commit — DONE.
- VM VERIFICATION: flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite PASS — **113 passed, 0 failed** (110 unit incl. 2 new thirty-sixth-block tests and 900-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-35 was 111/0, +2 as expected — expectation stated BEFORE running).

## Implementation

- COMMIT (recorded immediately per Improvement #19): **9aff7a586f300a624cc5a787f9a81fbc2ad2a6e8** on port/s2-w05, stacked on 4cf346b (CA-35). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 300 insertions, 5 deletions — identical shape to CA-35). Post-commit tree verified clean, HEAD = 9aff7a5.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: THIRTY_SIXTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 875→900 / 35→36 blocks; lib.rs exports THIRTY_SIXTH_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (added-lines grep: ZERO hits; only hex literals are value-bit patterns). Unit tests in established style: thirty_sixth_block_settings_carry_measured_names_and_value_bits (24 f32 reads + 1 i32 read: iMinClipSizeToAddReloadDelay=2) and register_inserts_each_thirty_sixth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 900 with thirty-sixth-block lookup.
- Implemented rows (25, VA order 0x00cb4a00–0x00cb5300): fCombatUnarmedCritDamageMult, fAIExplosiveWeaponDamageMult, fAIExplosiveWeaponRangeMult, fDamageArmConditionMult, fDamageArmConditionBase, iMinClipSizeToAddReloadDelay, fUnarmedNPCDPSMult, fUnarmedCreatureDPSMult, fUnarmedDamageMult, fVATSDamageToWeaponMult, fDamageToWeaponGunMult, fDamageToWeaponEnergyMult, fDamageToWeaponLauncherMult, fDamageToWeaponMeleeMult, fArmorRatingMax, fArmorRatingBase, fArmorRatingMult, fArmorRatingConditionBase, fArmorRatingConditionMult, fKnockdownBaseHealthThreshold, fKnockdownCurrentHealthThreshold, fPerkSneakAttackMeleeNoviceMult, fPerkSneakAttackMarksmanNoviceMult, fPerkSneakAttackMeleeApprenticeMult, fPerkSneakAttackMarksmanApprenticeMult.
- Transferred-file SHA-256 verified on PC before commit (raw CRLF bytes: setting_collection.rs b6909833…, lib.rs 0f7036ba… — both matched VM-side hashes, re-verified in-place in the worktree after copy).
- Pre-commit PC process check: NO cargo.exe / rustc.exe processes running on the PC at all — proceeded per brief.
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE. All 25 candidate rows implemented.
- Next frontier row: 0x00cb5380 (fPerkSneakAttackMeleeJourneymanMult, object 0x00f60e54, bits 0x40c00000 f32 6.0, thunk 0x00d8e3a0 — exe-verified this lane, NOT implemented).
- Lane DONE 2026-12-05 ~12:05 JST.
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE so far.
- AGGREGATE VERIFICATION (before testing): first 875 entries of the new 900-entry aggregate are an EXACT prefix of the CA-35 base array, 900 distinct entries, tail = the 25 new block-36 initializer fns in exe VA order; added-lines grep (300 lines across both files) for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits.

## Pre-code candidate table (ledger-S026 lines 878–902, all verdicts read this lane) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True)

| # | VA | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|
| 1 | 0x00cb4a00 | 0x00f60d28 | fCombatUnarmedCritDamageMult | 0x3f000000 (f32 0.5) | 0x00d8e210 | 関数がない未実装 | absent |
| 2 | 0x00cb4a60 | 0x00f60d34 | fAIExplosiveWeaponDamageMult | 0x3f800000 (f32 1.0) | 0x00d8e220 | 関数がない未実装 | absent |
| 3 | 0x00cb4ac0 | 0x00f60d40 | fAIExplosiveWeaponRangeMult | 0x3f800000 (f32 1.0) | 0x00d8e230 | 関数がない未実装 | absent |
| 4 | 0x00cb4b20 | 0x00f60d4c | fDamageArmConditionMult | 0x3f4ccccd (f32 0.8) | 0x00d8e240 | 関数がない未実装 | absent |
| 5 | 0x00cb4b80 | 0x00f60d58 | fDamageArmConditionBase | 0x3e4ccccd (f32 0.2) | 0x00d8e250 | 関数がない未実装 | absent |
| 6 | 0x00cb4be0 | 0x00f60d64 | iMinClipSizeToAddReloadDelay | 0x00000002 (i32 2) | 0x00d8e260 | 関数がない未実装 | absent |
| 7 | 0x00cb4c40 | 0x00f60d70 | fUnarmedNPCDPSMult | 0x3fc8f5c3 (f32 1.57) | 0x00d8e270 | 関数がない未実装 | absent |
| 8 | 0x00cb4ca0 | 0x00f60d7c | fUnarmedCreatureDPSMult | 0x3f800000 (f32 1.0) | 0x00d8e280 | 関数がない未実装 | absent |
| 9 | 0x00cb4d00 | 0x00f60d88 | fUnarmedDamageMult | 0x3f000000 (f32 0.5) | 0x00d8e290 | 関数がない未実装 | absent |
| 10 | 0x00cb4d60 | 0x00f60d94 | fVATSDamageToWeaponMult | 0x40000000 (f32 2.0) | 0x00d8e2a0 | 関数がない未実装 | absent |
| 11 | 0x00cb4dc0 | 0x00f60da0 | fDamageToWeaponGunMult | 0x3c23d70a (f32 0.01) | 0x00d8e2b0 | 関数がない未実装 | absent |
| 12 | 0x00cb4e20 | 0x00f60dac | fDamageToWeaponEnergyMult | 0x3c23d70a (f32 0.01) | 0x00d8e2c0 | 関数がない未実装 | absent |
| 13 | 0x00cb4e80 | 0x00f60db8 | fDamageToWeaponLauncherMult | 0x3c23d70a (f32 0.01) | 0x00d8e2d0 | 関数がない未実装 | absent |
| 14 | 0x00cb4ee0 | 0x00f60dc4 | fDamageToWeaponMeleeMult | 0x3c23d70a (f32 0.01) | 0x00d8e2e0 | 関数がない未実装 | absent |
| 15 | 0x00cb4f40 | 0x00f60dd0 | fArmorRatingMax | 0x3f800000 (f32 1.0) | 0x00d8e2f0 | 関数がない未実装 | absent |
| 16 | 0x00cb4fa0 | 0x00f60ddc | fArmorRatingBase | 0x3eb33333 (f32 0.35) | 0x00d8e300 | 関数がない未実装 | absent |
| 17 | 0x00cb5000 | 0x00f60de8 | fArmorRatingMult | 0x3f800000 (f32 1.0) | 0x00d8e310 | 関数がない未実装 | absent |
| 18 | 0x00cb5060 | 0x00f60df4 | fArmorRatingConditionBase | 0x00000000 (f32 0.0) | 0x00d8e320 | 関数がない未実装 | absent |
| 19 | 0x00cb50c0 | 0x00f60e00 | fArmorRatingConditionMult | 0x3f800000 (f32 1.0) | 0x00d8e330 | 関数がない未実装 | absent |
| 20 | 0x00cb5120 | 0x00f60e0c | fKnockdownBaseHealthThreshold | 0x42960000 (f32 75.0) | 0x00d8e340 | 関数がない未実装 | absent |
| 21 | 0x00cb5180 | 0x00f60e18 | fKnockdownCurrentHealthThreshold | 0x41c80000 (f32 25.0) | 0x00d8e350 | 関数がない未実装 | absent |
| 22 | 0x00cb51e0 | 0x00f60e24 | fPerkSneakAttackMeleeNoviceMult | 0x40800000 (f32 4.0) | 0x00d8e360 | 関数がない未実装 | absent |
| 23 | 0x00cb5240 | 0x00f60e30 | fPerkSneakAttackMarksmanNoviceMult | 0x40c00000 (f32 6.0) | 0x00d8e370 | 関数がない未実装 | absent |
| 24 | 0x00cb52a0 | 0x00f60e3c | fPerkSneakAttackMeleeApprenticeMult | 0x40c00000 (f32 6.0) | 0x00d8e380 | 関数がない未実装 | absent |
| 25 | 0x00cb5300 | 0x00f60e48 | fPerkSneakAttackMarksmanApprenticeMult | 0x41000000 (f32 8.0) | 0x00d8e390 | 関数がない未実装 | absent |

- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching initializer push — 26/26 incl. frontier; all objects vtable 0x00db3a94. Buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (slot +4 = Register). No modernization-layer / forwarding-thunk row in this span. No row stopped.
- Type per row from exe: 24 f32 rows + ONE i32 row (#6 iMinClipSizeToAddReloadDelay=2). No string-pointer rows.
- 0x53-gate: every name starts 'f' (0x66) or 'i' (0x69) — none equals 0x53 ('S'), gate branch never taken for all 25 rows.
- Next frontier row (verified in exe, NOT implemented): 0x00cb5380 fPerkSneakAttackMeleeJourneymanMult, object 0x00f60e54, bits 0x40c00000 (f32 6.0), thunk 0x00d8e3a0.
