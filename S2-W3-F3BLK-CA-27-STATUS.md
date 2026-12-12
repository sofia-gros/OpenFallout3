# S2-W3-F3BLK-CA-27 status — f3blk_00ca0000 frontier, twenty-seventh slice (ledger-S026)

- Lane start: 2026-12-05 10:36 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-26 commit 3e51bd6a853bfb57ee5dcec8c7a6f32e3490d681 (verified: PC HEAD == 3e51bd6, tree clean — git status --porcelain empty). Prior slices 1-26 implemented 650 rows.
- Scope: next 25 initializer rows in VA order starting at exe-verified frontier 0x00caf5a0, target crates/fo3_ui/src/setting_collection.rs (new block TWENTY_SEVENTH_BLOCK_SETTINGS), header counts 650→675, blocks 26→27, +2 tests.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief, re-verified this lane). Scripts/output: step2-scratch-ca27/audit.py / audit_out.txt / exe_rows.json.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 95 passed / 0 failed (CA-26 baseline 93/0 + 2 new tests).
- Stage: candidate enumeration + exe audit in progress (pre-code).
| VA | object | name | value bits | thunk | verdict | tree grep |
|---|---|---|---|---|---|---|
| 0x00caf5a0 | 0x00f6029c | fKnockdownDamageBase | 0x00000000 (0.0) | 0x00d8d400 | 関数がない未実装 | absent |
| 0x00caf600 | 0x00f602a8 | fKnockdownDamageMult | 0x3e99999a (0.3) | 0x00d8d410 | 関数がない未実装 | absent |
| 0x00caf660 | 0x00f602b4 | fKnockdownChance | 0x3e800000 (0.25) | 0x00d8d420 | 関数がない未実装 | absent |
| 0x00caf6c0 | 0x00f602c0 | fKnockbackAgilBase | 0x3f800000 (1.0) | 0x00d8d430 | 関数がない未実装 | absent |
| 0x00caf720 | 0x00f602cc | fKnockbackAgilMult | 0xbc03126f (-0.008) | 0x00d8d440 | 関数がない未実装 | absent |
| 0x00caf780 | 0x00f602d8 | fKnockbackDamageBase | 0x42480000 (50.0) | 0x00d8d450 | 関数がない未実装 | absent |
| 0x00caf7e0 | 0x00f602e4 | fKnockbackDamageMult | 0x41200000 (10.0) | 0x00d8d460 | 関数がない未実装 | absent |
| 0x00caf840 | 0x00f602f0 | fKnockbackForceMax | 0x44000000 (512.0) | 0x00d8d470 | 関数がない未実装 | absent |
| 0x00caf8a0 | 0x00f602fc | fKnockbackTime | 0x3f800000 (1.0) | 0x00d8d480 | 関数がない未実装 | absent |
| 0x00caf900 | 0x00f60308 | fFatigueAttackWeaponBase | 0x41000000 (8.0) | 0x00d8d490 | 関数がない未実装 | absent |
| 0x00caf960 | 0x00f60314 | fFatigueAttackWeaponMult | 0x3dcccccd (0.1) | 0x00d8d4a0 | 関数がない未実装 | absent |
| 0x00caf9c0 | 0x00f60320 | fPowerAttackFatiguePenalty | 0x40a00000 (5.0) | 0x00d8d4b0 | 関数がない未実装 | absent |
| 0x00cafa20 | 0x00f6032c | fFatigueBlockBase | 0x00000000 (0.0) | 0x00d8d4c0 | 関数がない未実装 | absent |
| 0x00cafa80 | 0x00f60338 | fFatigueBlockMult | 0x3f800000 (1.0) | 0x00d8d4d0 | 関数がない未実装 | absent |
| 0x00cafae0 | 0x00f60344 | fFatigueBlockSkillBase | 0x40a00000 (5.0) | 0x00d8d4e0 | 関数がない未実装 | absent |
| 0x00cafb40 | 0x00f60350 | fFatigueBlockSkillMult | 0xbd23d70a (-0.04) | 0x00d8d4f0 | 関数がない未実装 | absent |
| 0x00cafba0 | 0x00f6035c | fMarksmanFatigueBurnPerSecond | 0x41700000 (15.0) | 0x00d8d500 | 関数がない未実装 | absent |
| 0x00cafc00 | 0x00f60368 | iMarksmanFatigueBurnPerSecondSkill | 0x00000014 (i32 20) | 0x00d8d510 | 関数がない未実装 | absent |
| 0x00cafc60 | 0x00f60374 | fMarksmanFatigueBurnPerShot | 0x40a00000 (5.0) | 0x00d8d520 | 関数がない未実装 | absent |
| 0x00cafcc0 | 0x00f60380 | fFleeDistanceExterior | 0x44fa0000 (2000.0) | 0x00d8d530 | 関数がない未実装 | absent |
| 0x00cafd20 | 0x00f6038c | fFleeDistanceInterior | 0x43960000 (300.0) | 0x00d8d540 | 関数がない未実装 | absent |
| 0x00cafd80 | 0x00f60398 | fFleeDoneDistanceExterior | 0x451c4000 (2500.0) | 0x00d8d550 | 関数がない未実装 | absent |
| 0x00cafde0 | 0x00f603a4 | fFleeDoneDistanceInterior | 0x44160000 (600.0) | 0x00d8d560 | 関数がない未実装 | absent |
| 0x00cafe40 | 0x00f603b0 | fAICombatFleeScoreThreshold | 0x41200000 (10.0) | 0x00d8d570 | 関数がない未実装 | absent |
| 0x00cafea0 | 0x00f603bc | fGunSpreadCondBase | 0x3f800000 (1.0) | 0x00d8d580 | 関数がない未実装 | absent |

- Exe audit summary: all 25 initializers + frontier share ONE identical 28-instruction normalized signature — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Object VAs read from each initializer's push AND its thunk, never stride-computed. No modernization-layer forwarding thunk in this span. No row stopped. Type per row from exe: 24 f32 rows + 1 i32 row (iMarksmanFatigueBurnPerSecondSkill 20). 0x53-gate: all names start 'f' (0x66) or 'i' (0x69), none 0x53 — gate branch never taken for all 25 rows. Header row verified against real exe: 0x00caf5a0 fKnockdownDamageBase, object 0x00f6029c, bits 0x00000000 (f32 0.0), thunk 0x00d8d400 — EXACT match to brief.
- Next frontier row (verified in exe, NOT implemented): 0x00caff00 fGunSpreadCondMult, object 0x00f603c8, bits 0xbf800000 (f32 -1.0), thunk 0x00d8d590.
- Landed tree: PC git archive of 3e51bd6, tar SHA-256 9c6758f6bfdce36d2a6e9dad162831f16e7a3105c57d7f1afeb939cfe705ec05, 10,444,800 B, matching PC Get-FileHash; extraction via tarfile next/extractfile with length checks, 440 members; raw setting_collection.rs 9d356d98… / lib.rs 6a83cd2a… = CA-26 recorded hashes. Every candidate name grepped in landed setting_collection.rs: ALL ABSENT. All ledger verdicts 関数がない未実装.
- Stage: generation next.
- Stage: generation done (diff shape identical to CA-26: 299 insertions / 5 deletions across setting_collection.rs + lib.rs; added lines contain no decompiler identifiers and no canon addresses). VM test next — expectation stated above: 95 passed / 0 failed.
- VM VERIFICATION (before transfer): flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite PASS — **95 passed, 0 failed** (92 unit incl. 2 new twenty-seventh-block tests and 675-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-26 was 93/0, +2 as expected — expectation stated above BEFORE running).
- Stage: transfer to PC + commit next.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **8a3acd97352f06e6a3acd27f8b6cca21b321b18e** on port/s2-w05, stacked on 3e51bd6 (CA-26). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 300 insertions, 5 deletions — CA-26 shape plus one extra blank line in the test insertion). Post-commit tree verified clean, HEAD = 8a3acd9.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: TWENTY_SEVENTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 650→675 / 26→27 blocks; lib.rs exports TWENTY_SEVENTH_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (whole-file grep for FUN_/DAT_/Cls_/GlobalObjectO2: ZERO hits). Unit tests in established style: twenty_seventh_block_settings_carry_measured_names_and_value_bits (24 f32 reads incl. 0.0/0.1/0.25/0.3/1.0/5.0/8.0/10.0/15.0/50.0/300.0/512.0/600.0/2000.0/2500.0/-0.008/-0.04 + 1 i32 read 20) and register_inserts_each_twenty_seventh_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 675 with twenty-seventh-block lookup.
- Implemented rows (25, VA order 0x00caf5a0–0x00cafea0): fKnockdownDamageBase, fKnockdownDamageMult, fKnockdownChance, fKnockbackAgilBase, fKnockbackAgilMult, fKnockbackDamageBase, fKnockbackDamageMult, fKnockbackForceMax, fKnockbackTime, fFatigueAttackWeaponBase, fFatigueAttackWeaponMult, fPowerAttackFatiguePenalty, fFatigueBlockBase, fFatigueBlockMult, fFatigueBlockSkillBase, fFatigueBlockSkillMult, fMarksmanFatigueBurnPerSecond, iMarksmanFatigueBurnPerSecondSkill, fMarksmanFatigueBurnPerShot, fFleeDistanceExterior, fFleeDistanceInterior, fFleeDoneDistanceExterior, fFleeDoneDistanceInterior, fAICombatFleeScoreThreshold, fGunSpreadCondBase.
- Transferred-file SHA-256 verified on PC before commit (raw CRLF bytes: setting_collection.rs 5642d5d4…, lib.rs 211eea66… — both matched VM-side hashes, re-verified in-place in the worktree after copy).
- Pre-commit PC process check (Window 19): one cargo.exe (PID 21400, `cargo test -p fo3_esm`, CPU 0.34s, no rustc child) whose child test exe path shows it runs against snapshot dir A:\tmp\s2t-snap-w01 — NOT openfo3-s2-w05; snapshot-dir cargo of other lanes is not a conflict. Committed with only the 2 intended files modified and HEAD still 3e51bd6.
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE. All 25 candidate rows implemented.
- Next frontier row: 0x00caff00 (fGunSpreadCondMult, object 0x00f603c8, bits 0xbf800000 f32 -1.0, thunk 0x00d8d590 — exe-verified this lane, NOT implemented).
- Lane DONE 2026-12-05 ~10:52 JST.
