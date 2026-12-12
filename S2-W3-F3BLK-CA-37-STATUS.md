# S2-W3-F3BLK-CA-37 status — f3blk frontier, thirty-seventh slice (ledger-S026)

- Lane start: 2026-12-05 11:53 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-36 commit 9aff7a586f300a624cc5a787f9a81fbc2ad2a6e8 (expected HEAD).
- Scope: next 25 initializer rows in VA order starting at exe frontier 0x00cb5380 fPerkSneakAttackMeleeJourneymanMult, target crates/fo3_ui/src/setting_collection.rs (new block THIRTY_SEVENTH_BLOCK_SETTINGS), header counts 900→925, blocks 36→37, +2 tests. Expected ledger-S026 lines 903–927.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 — VERIFIED this lane). Scripts/output: step2-scratch-ca37/.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 115 passed / 0 failed (CA-36 baseline 113/0 + 2 new tests). A count of 113 = stale-binary signature, never accept.
- Base VERIFIED: PC HEAD == 9aff7a586f300a624cc5a787f9a81fbc2ad2a6e8, branch port/s2-w05, tree clean. Exe MD5 verified this lane.
- FRONTIER VERIFIED in exe: 0x00cb5380 fPerkSneakAttackMeleeJourneymanMult, object 0x00f60e54, bits 0x40c00000 (f32 6.0), thunk 0x00d8e3a0 — matches brief exactly.
- NOTE on ledger VA offset: ledger-S026 lines 903–927 carry FUN VAs 0x00cb5360–0x00cb5c60, uniformly 0x20 BELOW the real exe initializer entries 0x00cb5380–0x00cb5c80; row identity is established by object VA + atexit thunk (ledger line 903 names object 0x00f60e54 and thunk 0x00d8e3a0, matching the exe frontier exactly; all 25 ledger objects/thunks match the exe rows in order). Real exe VAs are used throughout this record.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] VM tests [x] PC transfer + commit — DONE.
- VM VERIFICATION: flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite PASS — **115 passed, 0 failed** (112 unit incl. 2 new thirty-seventh-block tests and 925-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-36 was 113/0, +2 as expected — expectation stated BEFORE running).

## Implementation

- COMMIT (recorded immediately per Improvement #19): **b990c1dcdd669f57a750fd88da660be5f5894580** on port/s2-w05, stacked on 9aff7a5 (CA-36). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 300 insertions, 5 deletions — identical shape to CA-36). Post-commit tree verified clean, HEAD = b990c1d.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: THIRTY_SEVENTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 900→925 / 36→37 blocks; lib.rs exports THIRTY_SEVENTH_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (added-lines grep: ZERO hits; only hex literals are value-bit patterns). Unit tests in established style: thirty_seventh_block_settings_carry_measured_names_and_value_bits (23 f32 reads + 2 i32 reads: iCombatDismemberPartChance=25, iCombatExplodePartChance=5) and register_inserts_each_thirty_seventh_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 925 with thirty-seventh-block lookup.
- Implemented rows (25, VA order 0x00cb5380–0x00cb5c80): fPerkSneakAttackMeleeJourneymanMult, fPerkSneakAttackMarksmanJourneymanMult, fPerkSneakAttackMeleeExpertMult, fPerkSneakAttackMarksmanExpertMult, fPerkSneakAttackMeleeMasterMult, fPerkSneakAttackMarksmanMasterMult, iCombatDismemberPartChance, iCombatExplodePartChance, fVATSThrownWeaponRangeMult, fVATSMaxChance, fVATSRangeSpreadMax, fVATSHitChanceMult, fVATSDistanceFactor, fVATSSpreadMult, fVATSScreenPercentFactor, fVATSMeleeChanceMult, fVATSSkillFactor, fVATSMeleeArmConditionMult, fVATSMeleeArmConditionBase, fVATSStealthMult, fVATSGrenadeTargetArea, fVATSGrenadeTargetMelee, fVATSDestructibleMult, fVATSGrenadeChanceMult, fVATSGrenadeRangeMult.
- Transferred-file SHA-256 verified on PC before commit (raw CRLF bytes: setting_collection.rs acf5c4a4…, lib.rs b08e44c1… — both matched VM-side hashes, re-verified in-place in the worktree after copy).
- Pre-commit PC process check: one cargo.exe running on the PC (PID 21244, `cargo test -p fo3_esm`) — traced via its parent chain to staging script s2-batch-next29.ps1, whose repo is A:\Project\openfo3-s2-w01, NOT w05 — proceeded per brief.
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE. All 25 candidate rows implemented.
- Next frontier row: 0x00cb5ce0 (fVATSGrenadeRangeMin, object 0x00f60f80, bits 0x43000000 f32 128.0, thunk 0x00d8e530 — exe-verified this lane, NOT implemented).
- Lane DONE 2026-12-05 ~12:00 JST.
- AGGREGATE VERIFICATION (before testing): first 900 entries of the new 925-entry aggregate are an EXACT prefix of the CA-36 base array, 925 distinct entries, tail = the 25 new block-37 initializer fns in exe VA order; 925 static definitions, all distinct; added-lines grep (300 lines across both files) for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits.

## Pre-code candidate table (ledger-S026 lines 903–927, all verdicts read this lane) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True)

| # | VA (exe) | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|
| 1 | 0x00cb5380 | 0x00f60e54 | fPerkSneakAttackMeleeJourneymanMult | 0x40c00000 (f32 6.0) | 0x00d8e3a0 | 関数がない未実装 | absent |
| 2 | 0x00cb53e0 | 0x00f60e60 | fPerkSneakAttackMarksmanJourneymanMult | 0x41000000 (f32 8.0) | 0x00d8e3b0 | 関数がない未実装 | absent |
| 3 | 0x00cb5440 | 0x00f60e6c | fPerkSneakAttackMeleeExpertMult | 0x40c00000 (f32 6.0) | 0x00d8e3c0 | 関数がない未実装 | absent |
| 4 | 0x00cb54a0 | 0x00f60e78 | fPerkSneakAttackMarksmanExpertMult | 0x41000000 (f32 8.0) | 0x00d8e3d0 | 関数がない未実装 | absent |
| 5 | 0x00cb5500 | 0x00f60e84 | fPerkSneakAttackMeleeMasterMult | 0x40c00000 (f32 6.0) | 0x00d8e3e0 | 関数がない未実装 | absent |
| 6 | 0x00cb5560 | 0x00f60e90 | fPerkSneakAttackMarksmanMasterMult | 0x41000000 (f32 8.0) | 0x00d8e3f0 | 関数がない未実装 | absent |
| 7 | 0x00cb55c0 | 0x00f60e9c | iCombatDismemberPartChance | 0x00000019 (i32 25) | 0x00d8e400 | 関数がない未実装 | absent |
| 8 | 0x00cb5620 | 0x00f60ea8 | iCombatExplodePartChance | 0x00000005 (i32 5) | 0x00d8e410 | 関数がない未実装 | absent |
| 9 | 0x00cb5680 | 0x00f60eb4 | fVATSThrownWeaponRangeMult | 0x40000000 (f32 2.0) | 0x00d8e420 | 関数がない未実装 | absent |
| 10 | 0x00cb56e0 | 0x00f60ec0 | fVATSMaxChance | 0x42be0000 (f32 95.0) | 0x00d8e430 | 関数がない未実装 | absent |
| 11 | 0x00cb5740 | 0x00f60ecc | fVATSRangeSpreadMax | 0x40000000 (f32 2.0) | 0x00d8e440 | 関数がない未実装 | absent |
| 12 | 0x00cb57a0 | 0x00f60ed8 | fVATSHitChanceMult | 0x3f800000 (f32 1.0) | 0x00d8e450 | 関数がない未実装 | absent |
| 13 | 0x00cb5800 | 0x00f60ee4 | fVATSDistanceFactor | 0x40000000 (f32 2.0) | 0x00d8e460 | 関数がない未実装 | absent |
| 14 | 0x00cb5860 | 0x00f60ef0 | fVATSSpreadMult | 0x3f800000 (f32 1.0) | 0x00d8e470 | 関数がない未実装 | absent |
| 15 | 0x00cb58c0 | 0x00f60efc | fVATSScreenPercentFactor | 0x3f800000 (f32 1.0) | 0x00d8e480 | 関数がない未実装 | absent |
| 16 | 0x00cb5920 | 0x00f60f08 | fVATSMeleeChanceMult | 0x3f800000 (f32 1.0) | 0x00d8e490 | 関数がない未実装 | absent |
| 17 | 0x00cb5980 | 0x00f60f14 | fVATSSkillFactor | 0x3f800000 (f32 1.0) | 0x00d8e4a0 | 関数がない未実装 | absent |
| 18 | 0x00cb59e0 | 0x00f60f20 | fVATSMeleeArmConditionMult | 0x3f4ccccd (f32 0.8) | 0x00d8e4b0 | 関数がない未実装 | absent |
| 19 | 0x00cb5a40 | 0x00f60f2c | fVATSMeleeArmConditionBase | 0x3e4ccccd (f32 0.2) | 0x00d8e4c0 | 関数がない未実装 | absent |
| 20 | 0x00cb5aa0 | 0x00f60f38 | fVATSStealthMult | 0x3f000000 (f32 0.5) | 0x00d8e4d0 | 関数がない未実装 | absent |
| 21 | 0x00cb5b00 | 0x00f60f44 | fVATSGrenadeTargetArea | 0x41c80000 (f32 25.0) | 0x00d8e4e0 | 関数がない未実装 | absent |
| 22 | 0x00cb5b60 | 0x00f60f50 | fVATSGrenadeTargetMelee | 0x3f400000 (f32 0.75) | 0x00d8e4f0 | 関数がない未実装 | absent |
| 23 | 0x00cb5bc0 | 0x00f60f5c | fVATSDestructibleMult | 0x3fa00000 (f32 1.25) | 0x00d8e500 | 関数がない未実装 | absent |
| 24 | 0x00cb5c20 | 0x00f60f68 | fVATSGrenadeChanceMult | 0x3f800000 (f32 1.0) | 0x00d8e510 | 関数がない未実装 | absent |
| 25 | 0x00cb5c80 | 0x00f60f74 | fVATSGrenadeRangeMult | 0x40000000 (f32 2.0) | 0x00d8e520 | 関数がない未実装 | absent |

- "tree grep = absent" means absent from the target implementation file crates/fo3_ui/src/setting_collection.rs (verified per name this lane). Some names also appear as GMST lookup strings in fo3_combat/src/settings.rs / hit.rs — a different layer, not a Setting-object initializer implementation; the ledger verdict (function missing) stands.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching initializer push — 26/26 incl. frontier; all objects vtable 0x00db3a94. Buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (slot +4 = Register). No modernization-layer / forwarding-thunk row in this span. No row stopped.
- Type per row from exe: 23 f32 rows + TWO i32 rows (#7 iCombatDismemberPartChance=25, #8 iCombatExplodePartChance=5). No string-pointer rows.
- 0x53-gate: every name starts 'f' (0x66) or 'i' (0x69) — none equals 0x53 ('S'), gate branch never taken for all 25 rows.
- Next frontier row (verified in exe, NOT implemented): 0x00cb5ce0 fVATSGrenadeRangeMin, object 0x00f60f80, bits 0x43000000 (f32 128.0), thunk 0x00d8e530.
