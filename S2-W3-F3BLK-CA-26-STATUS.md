# S2-W3-F3BLK-CA-26 status — f3blk_00ca0000 frontier, twenty-sixth slice (ledger-S026)

- Lane start: 2026-12-05 10:27 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-25 commit 57ce305c1bd447ae5d260134d4de58bd757fffbb (verified: PC HEAD == 57ce305, tree clean). Prior slices 1-25 implemented 625 rows.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief, re-verified this lane). Scripts/output: step2-scratch-ca26/audit.py / audit_out.txt / exe_rows.json.
- Header row verified against real exe: 0x00caec40 iArmorDamageGauntletsChance, object 0x00f60170, bits 0x0000000a (i32 10), thunk 0x00d8d270 — EXACT match to brief.
- All 25 initializers + frontier share ONE identical 28-instruction normalized signature — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Object VAs read from each initializer's push AND its thunk, never stride-computed. No modernization-layer forwarding thunk in this span. No row stopped. Type per row from exe: 22 f32 rows + 3 i32 rows (iArmorDamageGauntletsChance 10, iArmorDamageBootsChance 10, iArmorDamageShieldChance 30). 0x53-gate: all names start 'f' (0x66) or 'i' (0x69), none 0x53 — gate branch never taken for all 25 rows.

## Pre-code candidate list WITH verdicts + tree grep (Improvement #10 + #23) — recorded BEFORE coding

Landed tree checked from PC git archive of 57ce305 (tar SHA-256 a990730740a0b2315b9a34fa0d9265216b60deba88bd506860b4bfead143d43b, 10,424,320 B, matching PC Get-FileHash; extraction via tarfile next/extractfile with length checks, 377 files; CR-normalized setting_collection.rs 0bdeddb9… / lib.rs 64d2ae66… = CA-25 recorded hashes). Every candidate name grepped in landed setting_collection.rs: ALL ABSENT. All ledger verdicts 関数がない未実装.

| VA | object | name | value bits | thunk | verdict | tree grep |
|---|---|---|---|---|---|---|
| 0x00caec40 | 0x00f60170 | iArmorDamageGauntletsChance | 0x0000000a (i32 10) | 0x00d8d270 | 関数がない未実装 | absent |
| 0x00caeca0 | 0x00f6017c | iArmorDamageBootsChance | 0x0000000a (i32 10) | 0x00d8d280 | 関数がない未実装 | absent |
| 0x00caed00 | 0x00f60188 | iArmorDamageShieldChance | 0x0000001e (i32 30) | 0x00d8d290 | 関数がない未実装 | absent |
| 0x00caed60 | 0x00f60194 | fBlockSkillBase | 0x00000000 (0.0) | 0x00d8d2a0 | 関数がない未実装 | absent |
| 0x00caedc0 | 0x00f601a0 | fBlockSkillMult | 0x3f800000 (1.0) | 0x00d8d2b0 | 関数がない未実装 | absent |
| 0x00caee20 | 0x00f601ac | fBlockMax | 0x3f400000 (0.75) | 0x00d8d2c0 | 関数がない未実装 | absent |
| 0x00caee80 | 0x00f601b8 | fBlockAmountWeaponMult | 0x3f000000 (0.5) | 0x00d8d2d0 | 関数がない未実装 | absent |
| 0x00caeee0 | 0x00f601c4 | fBlockAmountHandToHandMult | 0x3e800000 (0.25) | 0x00d8d2e0 | 関数がない未実装 | absent |
| 0x00caef40 | 0x00f601d0 | fBlockScoreNoShieldMult | 0x3f000000 (0.5) | 0x00d8d2f0 | 関数がない未実装 | absent |
| 0x00caefa0 | 0x00f601dc | fCombatMinEngageDistance | 0x42800000 (64.0) | 0x00d8d300 | 関数がない未実装 | absent |
| 0x00caf000 | 0x00f601e8 | fCombatDistance | 0x43000000 (128.0) | 0x00d8d310 | 関数がない未実装 | absent |
| 0x00caf060 | 0x00f601f4 | fCombatHitConeAngle | 0x420c0000 (35.0) | 0x00d8d320 | 関数がない未実装 | absent |
| 0x00caf0c0 | 0x00f60200 | fCombatDeadActorHitConeMult | 0x40000000 (2.0) | 0x00d8d330 | 関数がない未実装 | absent |
| 0x00caf120 | 0x00f6020c | fCombatStepAdvanceDistance | 0x43000000 (128.0) | 0x00d8d340 | 関数がない未実装 | absent |
| 0x00caf180 | 0x00f60218 | fCombatSpeakAttackChance | 0x3dcccccd (0.1) | 0x00d8d350 | 関数がない未実装 | absent |
| 0x00caf1e0 | 0x00f60224 | fCombatSpeakPowerAttackChance | 0x3f000000 (0.5) | 0x00d8d360 | 関数がない未実装 | absent |
| 0x00caf240 | 0x00f60230 | fCombatSpeakTauntChance | 0x3c23d70a (0.01) | 0x00d8d370 | 関数がない未実装 | absent |
| 0x00caf2a0 | 0x00f6023c | fCombatSpeakHitChance | 0x3eb33333 (0.35) | 0x00d8d380 | 関数がない未実装 | absent |
| 0x00caf300 | 0x00f60248 | fCombatSpeakHitThreshold | 0x3dcccccd (0.1) | 0x00d8d390 | 関数がない未実装 | absent |
| 0x00caf360 | 0x00f60254 | fCombatForwardAttackChance | 0x3e800000 (0.25) | 0x00d8d3a0 | 関数がない未実装 | absent |
| 0x00caf3c0 | 0x00f60260 | fCombatAdvanceNormalAttackChance | 0x00000000 (0.0) | 0x00d8d3b0 | 関数がない未実装 | absent |
| 0x00caf420 | 0x00f6026c | fCombatBetweenAdvanceTimer | 0x40000000 (2.0) | 0x00d8d3c0 | 関数がない未実装 | absent |
| 0x00caf480 | 0x00f60278 | fCombatStaffTimer | 0x40000000 (2.0) | 0x00d8d3d0 | 関数がない未実装 | absent |
| 0x00caf4e0 | 0x00f60284 | fKnockdownAgilBase | 0x00000000 (0.0) | 0x00d8d3e0 | 関数がない未実装 | absent |
| 0x00caf540 | 0x00f60290 | fKnockdownAgilMult | 0x3f800000 (1.0) | 0x00d8d3f0 | 関数がない未実装 | absent |

- Next frontier row (verified in exe, NOT implemented): 0x00caf5a0 fKnockdownDamageBase, object 0x00f6029c, bits 0x00000000 (f32 0.0), thunk 0x00d8d400.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 93 passed / 0 failed (CA-25 baseline 91/0 + 2 new tests).
- Stage: generation next.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **3e51bd6a853bfb57ee5dcec8c7a6f32e3490d681** on port/s2-w05, stacked on 57ce305 (CA-25). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 299 insertions, 5 deletions — same shape as CA-25). Post-commit tree verified clean, HEAD = 3e51bd6.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: TWENTY_SIXTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 625→650 / 25→26 blocks; lib.rs exports TWENTY_SIXTH_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (whole-file grep for FUN_/DAT_/Cls_/GlobalObjectO2: ZERO hits). Unit tests in established style: twenty_sixth_block_settings_carry_measured_names_and_value_bits (22 f32 reads incl. 0.0/0.01/0.1/0.25/0.35/0.5/0.75/1.0/2.0/35.0/64.0/128.0 + 3 i32 reads 10/10/30) and register_inserts_each_twenty_sixth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 650 with twenty-sixth-block lookup.
- Implemented rows (25, VA order 0x00caec40–0x00caf540): iArmorDamageGauntletsChance, iArmorDamageBootsChance, iArmorDamageShieldChance, fBlockSkillBase, fBlockSkillMult, fBlockMax, fBlockAmountWeaponMult, fBlockAmountHandToHandMult, fBlockScoreNoShieldMult, fCombatMinEngageDistance, fCombatDistance, fCombatHitConeAngle, fCombatDeadActorHitConeMult, fCombatStepAdvanceDistance, fCombatSpeakAttackChance, fCombatSpeakPowerAttackChance, fCombatSpeakTauntChance, fCombatSpeakHitChance, fCombatSpeakHitThreshold, fCombatForwardAttackChance, fCombatAdvanceNormalAttackChance, fCombatBetweenAdvanceTimer, fCombatStaffTimer, fKnockdownAgilBase, fKnockdownAgilMult.
- VM VERIFICATION (before transfer): flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite PASS — **93 passed, 0 failed** (90 unit incl. 2 new twenty-sixth-block tests and 650-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-25 was 91/0, +2 as expected — expectation stated above BEFORE running).
- Transferred-file SHA-256 verified on PC before commit (raw CRLF bytes: setting_collection.rs 9d356d98…, lib.rs 6a83cd2a… — both matched VM-side hashes, re-verified in-place in the worktree after copy).
- Pre-commit PC process check (Window 19): cargo/rustc processes were running but demonstrably against A:\Project\openfo3-int6 (release fo3_viewer build; rustc command lines show openfo3-int6 target dirs) plus a `cargo test -p fo3_esm` — NO cargo/rustc was building openfo3-s2-w05; committed with only the 2 intended files modified and HEAD still 57ce305.
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE. All 25 candidate rows implemented.
- Next frontier row: 0x00caf5a0 (fKnockdownDamageBase, object 0x00f6029c, bits 0x00000000 f32 0.0, thunk 0x00d8d400 — exe-verified this lane, NOT implemented).
- Lane DONE 2026-12-05 ~10:40 JST.
