# S2-W3-F3BLK-CA-24 status — f3blk_00ca0000 frontier, twenty-fourth slice (ledger-S026)

- Lane start: 2026-12-05 09:51 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-23 commit 139738da748f44c8f528fa4c55dc4cb30c8428f8 per brief. Prior slices 1-23 implemented 575 rows.
- Stage: candidate listing + exe verification in progress.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output in step2-scratch-f3blk-ca-24/exe_check24.py / exe_check24_out.txt.

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Candidates in VA order starting at 0x00cad980 from audit/chunks/ledger-S026.tsv, next 25 rows. Header row verified against real exe: 0x00cad980 fWeaponConditionJam4, object 0x00f5ff18, bits 0x3d4ccccd (f32 0.05), thunk 0x00d8cf50 — EXACT match to brief. All 25 initializers + frontier share ONE identical 28-instruction normalized signature — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Object VAs read from each initializer's push AND its thunk, never stride-computed. No modernization-layer forwarding thunk in this span. No row stopped. ALL 25 rows are f-prefixed f32 — NO i32 row in this slice (per-row exe check).

| VA | object | name | value bits | thunk | verdict |
|---|---|---|---|---|---|
| 0x00cad980 | 0x00f5ff18 | fWeaponConditionJam4 | 0x3d4ccccd (0.05) | 0x00d8cf50 | 関数がない未実装 |
| 0x00cad9e0 | 0x00f5ff24 | fWeaponConditionJam5 | 0x00000000 (0.0) | 0x00d8cf60 | 関数がない未実装 |
| 0x00cada40 | 0x00f5ff30 | fWeaponConditionJam6 | 0x00000000 (0.0) | 0x00d8cf70 | 関数がない未実装 |
| 0x00cadaa0 | 0x00f5ff3c | fWeaponConditionJam7 | 0x00000000 (0.0) | 0x00d8cf80 | 関数がない未実装 |
| 0x00cadb00 | 0x00f5ff48 | fWeaponConditionJam8 | 0x00000000 (0.0) | 0x00d8cf90 | 関数がない未実装 |
| 0x00cadb60 | 0x00f5ff54 | fWeaponConditionJam9 | 0x00000000 (0.0) | 0x00d8cfa0 | 関数がない未実装 |
| 0x00cadbc0 | 0x00f5ff60 | fWeaponConditionJam10 | 0x00000000 (0.0) | 0x00d8cfb0 | 関数がない未実装 |
| 0x00cadc20 | 0x00f5ff6c | fWeaponConditionRateOfFire1 | 0x3f000000 (0.5) | 0x00d8cfc0 | 関数がない未実装 |
| 0x00cadc80 | 0x00f5ff78 | fWeaponConditionRateOfFire2 | 0x3f0ccccd (0.55) | 0x00d8cfd0 | 関数がない未実装 |
| 0x00cadce0 | 0x00f5ff84 | fWeaponConditionRateOfFire3 | 0x3f19999a (0.6) | 0x00d8cfe0 | 関数がない未実装 |
| 0x00cadd40 | 0x00f5ff90 | fWeaponConditionRateOfFire4 | 0x3f266666 (0.65) | 0x00d8cff0 | 関数がない未実装 |
| 0x00cadda0 | 0x00f5ff9c | fWeaponConditionRateOfFire5 | 0x3f333333 (0.7) | 0x00d8d000 | 関数がない未実装 |
| 0x00cade00 | 0x00f5ffa8 | fWeaponConditionRateOfFire6 | 0x3f400000 (0.75) | 0x00d8d010 | 関数がない未実装 |
| 0x00cade60 | 0x00f5ffb4 | fWeaponConditionRateOfFire7 | 0x3f4ccccd (0.8) | 0x00d8d020 | 関数がない未実装 |
| 0x00cadec0 | 0x00f5ffc0 | fWeaponConditionRateOfFire8 | 0x3f59999a (0.85) | 0x00d8d030 | 関数がない未実装 |
| 0x00cadf20 | 0x00f5ffcc | fWeaponConditionRateOfFire9 | 0x3f666666 (0.9) | 0x00d8d040 | 関数がない未実装 |
| 0x00cadf80 | 0x00f5ffd8 | fWeaponConditionRateOfFire10 | 0x3f800000 (1.0) | 0x00d8d050 | 関数がない未実装 |
| 0x00cadfe0 | 0x00f5ffe4 | fWeaponConditionReloadJam1 | 0x3f800000 (1.0) | 0x00d8d060 | 関数がない未実装 |
| 0x00cae040 | 0x00f5fff0 | fWeaponConditionReloadJam2 | 0x3f400000 (0.75) | 0x00d8d070 | 関数がない未実装 |
| 0x00cae0a0 | 0x00f5fffc | fWeaponConditionReloadJam3 | 0x3f000000 (0.5) | 0x00d8d080 | 関数がない未実装 |
| 0x00cae100 | 0x00f60008 | fWeaponConditionReloadJam4 | 0x3e800000 (0.25) | 0x00d8d090 | 関数がない未実装 |
| 0x00cae160 | 0x00f60014 | fWeaponConditionReloadJam5 | 0x3dcccccd (0.1) | 0x00d8d0a0 | 関数がない未実装 |
| 0x00cae1c0 | 0x00f60020 | fWeaponConditionReloadJam6 | 0x00000000 (0.0) | 0x00d8d0b0 | 関数がない未実装 |
| 0x00cae220 | 0x00f6002c | fWeaponConditionReloadJam7 | 0x00000000 (0.0) | 0x00d8d0c0 | 関数がない未実装 |
| 0x00cae280 | 0x00f60038 | fWeaponConditionReloadJam8 | 0x00000000 (0.0) | 0x00d8d0d0 | 関数がない未実装 |

- Next frontier row (verified in exe, NOT implemented): 0x00cae2e0 fWeaponConditionReloadJam9, object 0x00f60044, bits 0x00000000 (f32 0.0), thunk 0x00d8d0e0.
- Stage: generation + VM verification next.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **78def22fcc7241c222d90546d52397590f439b51** on port/s2-w05, stacked on 139738d (CA-23). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 300 insertions, 5 deletions). Post-commit tree verified clean, HEAD = 78def22.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: TWENTY_FOURTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 575→600 / 23→24 blocks; lib.rs exports TWENTY_FOURTH_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (whole-file grep for FUN_/DAT_/Cls_/GlobalObjectO2: ZERO hits). Unit tests in established style: twenty_fourth_block_settings_carry_measured_names_and_value_bits (all 25 f32 reads incl. 0.05/0.5/0.55/0.6/0.65/0.7/0.75/0.8/0.85/0.9/1.0/0.25/0.1/0.0) and register_inserts_each_twenty_fourth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 600 with twenty-fourth-block lookup.
- Implemented rows (25, VA order 0x00cad980–0x00cae280): fWeaponConditionJam4, fWeaponConditionJam5, fWeaponConditionJam6, fWeaponConditionJam7, fWeaponConditionJam8, fWeaponConditionJam9, fWeaponConditionJam10, fWeaponConditionRateOfFire1, fWeaponConditionRateOfFire2, fWeaponConditionRateOfFire3, fWeaponConditionRateOfFire4, fWeaponConditionRateOfFire5, fWeaponConditionRateOfFire6, fWeaponConditionRateOfFire7, fWeaponConditionRateOfFire8, fWeaponConditionRateOfFire9, fWeaponConditionRateOfFire10, fWeaponConditionReloadJam1, fWeaponConditionReloadJam2, fWeaponConditionReloadJam3, fWeaponConditionReloadJam4, fWeaponConditionReloadJam5, fWeaponConditionReloadJam6, fWeaponConditionReloadJam7, fWeaponConditionReloadJam8.
- VM VERIFICATION (before transfer): flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite PASS — 89 passed, 0 failed (86 unit incl. 2 new twenty-fourth-block tests and 600-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-23 was 87/0, +2 as expected).
- Transferred-file SHA-256 verified on PC before commit (setting_collection.rs e8ac2826…, lib.rs 7b68d541… — both matched VM-side hashes).
- Pre-commit PC process check: a cargo test -p fo3_esm from another lane was RUNNING at first check; this lane WAITED (~4 min, 8 polls) until no cargo.exe/rustc.exe remained before transferring/committing. At commit time HEAD was still 139738d with only the 2 intended files modified.
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE. All 25 candidate rows implemented.
- Next frontier row: 0x00cae2e0 (fWeaponConditionReloadJam9, object 0x00f60044, bits 0x00000000 f32 0.0, thunk 0x00d8d0e0 — exe-verified this lane, NOT implemented).
- Lane DONE 2026-12-05 ~10:20 JST.
