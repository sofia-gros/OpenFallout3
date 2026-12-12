# S2-W3-F3BLK-CA-25 status — f3blk_00ca0000 frontier, twenty-fifth slice (ledger-S026)

- Lane start: 2026-12-05 10:01 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-24 commit 78def22fcc7241c222d90546d52397590f439b51 per brief. Prior slices 1-24 implemented 600 rows.
- Stage: candidate listing + exe verification in progress.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief).

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Candidates in VA order starting at 0x00cae2e0 from audit/chunks/ledger-S026.tsv, next 25 rows. Header row verified against real exe: 0x00cae2e0 fWeaponConditionReloadJam9, object 0x00f60044, bits 0x00000000 (f32 0.0), thunk 0x00d8d0e0 — EXACT match to brief. All 25 initializers + frontier share ONE identical 28-instruction normalized signature — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Object VAs read from each initializer's push AND its thunk, never stride-computed. No modernization-layer forwarding thunk in this span. No row stopped. Type per row from exe: 22 f32 rows (f-prefixed) + 3 i32 rows (iArmorDamageCuirassChance 25, iArmorDamageGreavesChance 15, iArmorDamageHelmChance 10).

| VA | object | name | value bits | thunk | verdict |
|---|---|---|---|---|---|
| 0x00cae2e0 | 0x00f60044 | fWeaponConditionReloadJam9 | 0x00000000 (0.0) | 0x00d8d0e0 | 関数がない未実装 |
| 0x00cae340 | 0x00f60050 | fWeaponConditionReloadJam10 | 0x00000000 (0.0) | 0x00d8d0f0 | 関数がない未実装 |
| 0x00cae3a0 | 0x00f6005c | fWeaponConditionCriticalChanceMult | 0x3dcccccd (0.1) | 0x00d8d100 | 関数がない未実装 |
| 0x00cae400 | 0x00f60068 | fWeaponConditionSpread1 | 0x3f800000 (1.0) | 0x00d8d110 | 関数がない未実装 |
| 0x00cae460 | 0x00f60074 | fWeaponConditionSpread2 | 0x3f4ccccd (0.8) | 0x00d8d120 | 関数がない未実装 |
| 0x00cae4c0 | 0x00f60080 | fWeaponConditionSpread3 | 0x3f333333 (0.7) | 0x00d8d130 | 関数がない未実装 |
| 0x00cae520 | 0x00f6008c | fWeaponConditionSpread4 | 0x3f19999a (0.6) | 0x00d8d140 | 関数がない未実装 |
| 0x00cae580 | 0x00f60098 | fWeaponConditionSpread5 | 0x3f000000 (0.5) | 0x00d8d150 | 関数がない未実装 |
| 0x00cae5e0 | 0x00f600a4 | fWeaponConditionSpread6 | 0x3ecccccd (0.4) | 0x00d8d160 | 関数がない未実装 |
| 0x00cae640 | 0x00f600b0 | fWeaponConditionSpread7 | 0x3e99999a (0.3) | 0x00d8d170 | 関数がない未実装 |
| 0x00cae6a0 | 0x00f600bc | fWeaponConditionSpread8 | 0x3e4ccccd (0.2) | 0x00d8d180 | 関数がない未実装 |
| 0x00cae700 | 0x00f600c8 | fWeaponConditionSpread9 | 0x3dcccccd (0.1) | 0x00d8d190 | 関数がない未実装 |
| 0x00cae760 | 0x00f600d4 | fWeaponConditionSpread10 | 0x00000000 (0.0) | 0x00d8d1a0 | 関数がない未実装 |
| 0x00cae7c0 | 0x00f600e0 | fHandDamageSkillBase | 0x00000000 (0.0) | 0x00d8d1b0 | 関数がない未実装 |
| 0x00cae820 | 0x00f600ec | fHandDamageSkillMult | 0x3f800000 (1.0) | 0x00d8d1c0 | 関数がない未実装 |
| 0x00cae880 | 0x00f600f8 | fHandDamageStrengthBase | 0x00000000 (0.0) | 0x00d8d1d0 | 関数がない未実装 |
| 0x00cae8e0 | 0x00f60104 | fHandDamageStrengthMult | 0x3f400000 (0.75) | 0x00d8d1e0 | 関数がない未実装 |
| 0x00cae940 | 0x00f60110 | fHandHealthMin | 0x3f800000 (1.0) | 0x00d8d1f0 | 関数がない未実装 |
| 0x00cae9a0 | 0x00f6011c | fHandHealthMax | 0x41a00000 (20.0) | 0x00d8d200 | 関数がない未実装 |
| 0x00caea00 | 0x00f60128 | fHandFatigueDamageMult | 0x40a00000 (5.0) | 0x00d8d210 | 関数がない未実装 |
| 0x00caea60 | 0x00f60134 | fHandFatigueDamageBase | 0x00000000 (0.0) | 0x00d8d220 | 関数がない未実装 |
| 0x00caeac0 | 0x00f60140 | fHandReachMult | 0x3f000000 (0.5) | 0x00d8d230 | 関数がない未実装 |
| 0x00caeb20 | 0x00f6014c | iArmorDamageCuirassChance | 0x00000019 (i32 25) | 0x00d8d240 | 関数がない未実装 |
| 0x00caeb80 | 0x00f60158 | iArmorDamageGreavesChance | 0x0000000f (i32 15) | 0x00d8d250 | 関数がない未実装 |
| 0x00caebe0 | 0x00f60164 | iArmorDamageHelmChance | 0x0000000a (i32 10) | 0x00d8d260 | 関数がない未実装 |

- Next frontier row (verified in exe, NOT implemented): 0x00caec40 iArmorDamageGauntletsChance, object 0x00f60170, bits 0x0000000a (i32 10), thunk 0x00d8d270.
- Stage: generation + VM verification next.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **57ce305c1bd447ae5d260134d4de58bd757fffbb** on port/s2-w05, stacked on 78def22 (CA-24). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 300 insertions, 5 deletions). Post-commit tree verified clean, HEAD = 57ce305.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: TWENTY_FIFTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 600→625 / 24→25 blocks; lib.rs exports TWENTY_FIFTH_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (whole-file grep for FUN_/DAT_/Cls_/GlobalObjectO2: ZERO hits). Unit tests in established style: twenty_fifth_block_settings_carry_measured_names_and_value_bits (22 f32 reads incl. 0.0/0.1/0.2/0.3/0.4/0.5/0.6/0.7/0.75/0.8/1.0/5.0/20.0 + 3 i32 reads 25/15/10) and register_inserts_each_twenty_fifth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 625 with twenty-fifth-block lookup.
- Implemented rows (25, VA order 0x00cae2e0–0x00caebe0): fWeaponConditionReloadJam9, fWeaponConditionReloadJam10, fWeaponConditionCriticalChanceMult, fWeaponConditionSpread1, fWeaponConditionSpread2, fWeaponConditionSpread3, fWeaponConditionSpread4, fWeaponConditionSpread5, fWeaponConditionSpread6, fWeaponConditionSpread7, fWeaponConditionSpread8, fWeaponConditionSpread9, fWeaponConditionSpread10, fHandDamageSkillBase, fHandDamageSkillMult, fHandDamageStrengthBase, fHandDamageStrengthMult, fHandHealthMin, fHandHealthMax, fHandFatigueDamageMult, fHandFatigueDamageBase, fHandReachMult, iArmorDamageCuirassChance, iArmorDamageGreavesChance, iArmorDamageHelmChance.
- VM VERIFICATION (before transfer): flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite PASS — 91 passed, 0 failed (88 unit incl. 2 new twenty-fifth-block tests and 625-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-24 was 89/0, +2 as expected).
- Transferred-file SHA-256 verified on PC before commit (setting_collection.rs 0bdeddb9…, lib.rs 64d2ae66… — both matched VM-side hashes).
- Pre-commit PC process check: another lane's `cargo test -p fo3_esm` processes were present but demonstrably NOT building against this worktree — PID 8636 idled at CPU 0.42s with no rustc ever spawned, then exited; its successor PID 1496 likewise froze at CPU 0.5s across 8 polls over ~4 min with no rustc. No cargo/rustc was ever actively building openfo3-s2-w05; committed with only the 2 intended files modified and HEAD still 78def22.
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE. All 25 candidate rows implemented.
- Next frontier row: 0x00caec40 (iArmorDamageGauntletsChance, object 0x00f60170, bits 0x0000000a i32 10, thunk 0x00d8d270 — exe-verified this lane, NOT implemented).
- Lane DONE 2026-12-05 ~10:22 JST.
