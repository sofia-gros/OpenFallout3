# S2-W3-F3BLK-CA-35 status — f3blk frontier, thirty-fifth slice (ledger-S026)

- Lane start: 2026-12-05 11:42 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-34 commit 9eea69e12edc434371c83c80e9fca28d88297deb.
- Scope: next 25 initializer rows in VA order starting at exe frontier 0x00cb40a0 fBloodSplatterMaxSize, target crates/fo3_ui/src/setting_collection.rs (new block THIRTY_FIFTH_BLOCK_SETTINGS), header counts 850→875, blocks 34→35, +2 tests. Expected ledger-S026 lines 853–877.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5, re-verified in CA-34; re-verify this lane). Scripts/output: step2-scratch-ca35/.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 111 passed / 0 failed (CA-34 baseline 109/0 + 2 new tests). A count of 109 = stale-binary signature, never accept.
- Base VERIFIED: PC HEAD == 9eea69e12edc434371c83c80e9fca28d88297deb, branch port/s2-w05, tree clean (git status --porcelain empty). Exe MD5 cca1519163124089e768cfe336c416a5 re-verified this lane.
- FRONTIER VERIFIED in exe: 0x00cb40a0 fBloodSplatterMaxSize, object 0x00f60bfc, bits 0x3e000000 (f32 0.125), thunk 0x00d8e080 — matches brief exactly.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] VM tests [x] PC transfer + commit — DONE.
- VM VERIFICATION: flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite PASS — **111 passed, 0 failed** (108 unit incl. 2 new thirty-fifth-block tests and 875-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-34 was 109/0, +2 as expected — expectation stated BEFORE running).

## Implementation

- COMMIT (recorded immediately per Improvement #19): **4cf346b1180f76325cfe716c87839822608888b7** on port/s2-w05, stacked on 9eea69e (CA-34). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 300 insertions, 5 deletions — identical shape to CA-34). Post-commit tree verified clean, HEAD = 4cf346b.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: THIRTY_FIFTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 850→875 / 34→35 blocks; lib.rs exports THIRTY_FIFTH_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (added-lines grep: ZERO hits; only hex literals are value-bit patterns). Unit tests in established style: thirty_fifth_block_settings_carry_measured_names_and_value_bits (20 f32 reads + 2 i32 reads: iBloodSplatterMaxCount=10, iWeaponCriticalHitDropChance=100 + 3 string rows asserted by value_bits) and register_inserts_each_thirty_fifth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 875 with thirty-fifth-block lookup.
- Implemented rows (25, VA order 0x00cb40a0–0x00cb49a0): fBloodSplatterMaxSize, fBloodSplatterMinOpacity, fBloodSplatterMaxOpacity, fBloodSplatterMinOpacity2, fBloodSplatterMaxOpacity2, fBloodSplatterOpacityChance, fBloodSplatterFlareOffsetScale, fBloodSplatterFlareSize, fBloodSplatterFlareMult, iBloodSplatterMaxCount, sBloodSplatterAlpha01OPTFilename, sBloodSplatterColor01OPTFilename, sBloodSplatterFlare01Filename, fBloodSplatterCountBase, fBloodSplatterCountDamageBase, fBloodSplatterCountDamageMult, fBloodSplatterCountRandomMargin, fCombatEnvironmentBloodChance, fCombatSneakAttackBonusMult, fCombatDamageBonusSneakingMult, fCombatDamageBonusMeleeSneakingMult, fMinimumFatigue, iWeaponCriticalHitDropChance, fCombatPlayerLimbDamageMult, fCombatDismemberedLimbVelocity.
- Transferred-file SHA-256 verified on PC before commit (raw CRLF bytes: setting_collection.rs b32cc55a…, lib.rs fe5d082d… — both matched VM-side hashes, re-verified in-place in the worktree after copy).
- Pre-commit PC process check: one cargo process (fo3_esm test) was running on the PC, but w05 has NO target directory at all (Test-Path False, as do all s2 worktrees) — it does not target w05, proceeded per brief.
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE. All 25 candidate rows implemented.
- Next frontier row: 0x00cb4a00 (fCombatUnarmedCritDamageMult, object 0x00f60d28, bits 0x3f000000 f32 0.5, thunk 0x00d8e210 — exe-verified this lane, NOT implemented).
- Lane DONE 2026-12-05 ~11:57 JST.

## Pre-code candidate table (ledger-S026 lines 853–877, all verdicts read this lane) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True)

| # | VA | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|
| 1 | 0x00cb40a0 | 0x00f60bfc | fBloodSplatterMaxSize | 0x3e000000 (f32 0.125) | 0x00d8e080 | 関数がない未実装 | absent |
| 2 | 0x00cb4100 | 0x00f60c08 | fBloodSplatterMinOpacity | 0x3dcccccd (f32 0.1) | 0x00d8e090 | 関数がない未実装 | absent |
| 3 | 0x00cb4160 | 0x00f60c14 | fBloodSplatterMaxOpacity | 0x3f800000 (f32 1.0) | 0x00d8e0a0 | 関数がない未実装 | absent |
| 4 | 0x00cb41c0 | 0x00f60c20 | fBloodSplatterMinOpacity2 | 0x3dcccccd (f32 0.1) | 0x00d8e0b0 | 関数がない未実装 | absent |
| 5 | 0x00cb4220 | 0x00f60c2c | fBloodSplatterMaxOpacity2 | 0x3f800000 (f32 1.0) | 0x00d8e0c0 | 関数がない未実装 | absent |
| 6 | 0x00cb4280 | 0x00f60c38 | fBloodSplatterOpacityChance | 0x3f4ccccd (f32 0.8) | 0x00d8e0d0 | 関数がない未実装 | absent |
| 7 | 0x00cb42e0 | 0x00f60c44 | fBloodSplatterFlareOffsetScale | 0x3edc28f6 (f32 0.43) | 0x00d8e0e0 | 関数がない未実装 | absent |
| 8 | 0x00cb4340 | 0x00f60c50 | fBloodSplatterFlareSize | 0x3d851eb8 (f32 0.065) | 0x00d8e0f0 | 関数がない未実装 | absent |
| 9 | 0x00cb43a0 | 0x00f60c5c | fBloodSplatterFlareMult | 0x3f800000 (f32 1.0) | 0x00d8e100 | 関数がない未実装 | absent |
| 10 | 0x00cb4400 | 0x00f60c68 | iBloodSplatterMaxCount | 0x0000000a (i32 10) | 0x00d8e110 | 関数がない未実装 | absent |
| 11 | 0x00cb4460 | 0x00f60c74 | sBloodSplatterAlpha01OPTFilename | 0x00dee058 (str ptr) → "Textures\Gore\ScreenBloodAlpha01OPT.dds" | 0x00d8e120 | 関数がない未実装 | absent |
| 12 | 0x00cb44c0 | 0x00f60c80 | sBloodSplatterColor01OPTFilename | 0x00dee0a4 (str ptr) → "Textures\Gore\ScreenBloodColor01OPT.dds" | 0x00d8e130 | 関数がない未実装 | absent |
| 13 | 0x00cb4520 | 0x00f60c8c | sBloodSplatterFlare01Filename | 0x00dee0f0 (str ptr) → "Textures\Effects\FXBloodFlare.dds" | 0x00d8e140 | 関数がない未実装 | absent |
| 14 | 0x00cb4580 | 0x00f60c98 | fBloodSplatterCountBase | 0x40000000 (f32 2.0) | 0x00d8e150 | 関数がない未実装 | absent |
| 15 | 0x00cb45e0 | 0x00f60ca4 | fBloodSplatterCountDamageBase | 0x00000000 (f32 0.0) | 0x00d8e160 | 関数がない未実装 | absent |
| 16 | 0x00cb4640 | 0x00f60cb0 | fBloodSplatterCountDamageMult | 0x3dcccccd (f32 0.1) | 0x00d8e170 | 関数がない未実装 | absent |
| 17 | 0x00cb46a0 | 0x00f60cbc | fBloodSplatterCountRandomMargin | 0x3f800000 (f32 1.0) | 0x00d8e180 | 関数がない未実装 | absent |
| 18 | 0x00cb4700 | 0x00f60cc8 | fCombatEnvironmentBloodChance | 0x3f400000 (f32 0.75) | 0x00d8e190 | 関数がない未実装 | absent |
| 19 | 0x00cb4760 | 0x00f60cd4 | fCombatSneakAttackBonusMult | 0x40400000 (f32 3.0) | 0x00d8e1a0 | 関数がない未実装 | absent |
| 20 | 0x00cb47c0 | 0x00f60ce0 | fCombatDamageBonusSneakingMult | 0x3f800000 (f32 1.0) | 0x00d8e1b0 | 関数がない未実装 | absent |
| 21 | 0x00cb4820 | 0x00f60cec | fCombatDamageBonusMeleeSneakingMult | 0x40a00000 (f32 5.0) | 0x00d8e1c0 | 関数がない未実装 | absent |
| 22 | 0x00cb4880 | 0x00f60cf8 | fMinimumFatigue | 0xc1c80000 (f32 -25.0) | 0x00d8e1d0 | 関数がない未実装 | absent |
| 23 | 0x00cb48e0 | 0x00f60d04 | iWeaponCriticalHitDropChance | 0x00000064 (i32 100) | 0x00d8e1e0 | 関数がない未実装 | absent |
| 24 | 0x00cb4940 | 0x00f60d10 | fCombatPlayerLimbDamageMult | 0x3f000000 (f32 0.5) | 0x00d8e1f0 | 関数がない未実装 | absent |
| 25 | 0x00cb49a0 | 0x00f60d1c | fCombatDismemberedLimbVelocity | 0x41200000 (f32 10.0) | 0x00d8e200 | 関数がない未実装 | absent |

- Exe audit summary: all 25 initializers + frontier share ONE identical 28-instruction normalized signature — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (slot +4 = Register). Object VAs read from each initializer's push AND its thunk, never stride-computed. No modernization-layer row / forwarding thunk in this span. No row stopped.
- Type per row from exe: 20 f32 rows + TWO i32 rows (#10, #23) + THREE string-pointer rows (#11–13, pointer bits stored, value_bits asserted per sFirstPersonSkeleton precedent; pointed strings recorded in table above).
- 0x53-gate: every name starts 'f' (0x66), 'i' (0x69) or 's' (0x73) — none equals 0x53 ('S'), gate branch never taken for all 25 rows.
- Next frontier row (verified in exe, NOT implemented): 0x00cb4a00 fCombatUnarmedCritDamageMult, object 0x00f60d28, bits 0x3f000000 (f32 0.5), thunk 0x00d8e210.
- AGGREGATE VERIFICATION (before testing): first 850 entries of the new 875-entry aggregate are an EXACT prefix of the CA-34 base array, 875 distinct entries, tail = the 25 new block-35 initializer fns in exe VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits (300 added lines across both files).
