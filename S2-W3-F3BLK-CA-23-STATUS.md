# S2-W3-F3BLK-CA-23 status — f3blk_00ca0000 frontier, twenty-third slice (ledger-S026)

- Lane start: 2026-12-05 09:38 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-22 commit 404112e4f3068f2cbbaadcf1ded5c13a552252a7 per brief — to be verified on PC before commit. Prior slices 1–22 implemented 550 rows.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output in step2-scratch-f3blk-ca-23/exe_check23.py / exe_check23_out.txt.

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Candidates in VA order starting at 0x00cad020 from audit/chunks/ledger-S026.tsv, next 25 rows. Header row verified against the real exe this lane: 0x00cad020 fVATSGrenadeDistAimZMult, object 0x00f5fdec, bits 0x3ecccccd (f32 0.4), thunk 0x00d8cdc0 — EXACT match to brief. Binary check this lane: all 25 initializers + frontier share ONE identical 28-instruction normalized signature (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching the initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Object VAs read from each initializer's push AND its atexit thunk, never stride-computed. No 0x00ca74f0-style modernization-layer forwarding thunk in this span (all rows are the full initializer shape). No row stopped.

| VA | object | name | value bits | thunk | verdict |
|---|---|---|---|---|---|
| 0x00cad020 | 0x00f5fdec | fVATSGrenadeDistAimZMult | 0x3ecccccd (0.4) | 0x00d8cdc0 | 関数がない未実装 |
| 0x00cad080 | 0x00f5fdf8 | fVATSImageSpaceTransitionTime | 0x3e19999a (0.15) | 0x00d8cdd0 | 関数がない未実装 |
| 0x00cad0e0 | 0x00f5fe04 | fVATSPlaybackDelay | 0x40400000 (3.0) | 0x00d8cde0 | 関数がない未実装 |
| 0x00cad140 | 0x00f5fe10 | fVATSCamTransRBStrengthCap | 0x3f000000 (0.5) | 0x00d8cdf0 | 関数がない未実装 |
| 0x00cad1a0 | 0x00f5fe1c | fVATSCamTransRBRampup | 0x40000000 (2.0) | 0x00d8ce00 | 関数がない未実装 |
| 0x00cad200 | 0x00f5fe28 | fVATSCamTransRBStart | 0x00000000 (0.0) | 0x00d8ce10 | 関数がない未実装 |
| 0x00cad260 | 0x00f5fe34 | fVATSCamTransRBRampDown | 0x00000000 (0.0) | 0x00d8ce20 | 関数がない未実装 |
| 0x00cad2c0 | 0x00f5fe40 | fVATSCamTransRBDownStart | 0x00000000 (0.0) | 0x00d8ce30 | 関数がない未実装 |
| 0x00cad320 | 0x00f5fe4c | fVATSPlayerDamageMult | 0x3f800000 (1.0) | 0x00d8ce40 | 関数がない未実装 |
| 0x00cad380 | 0x00f5fe58 | fVATSMeleeMaxDistance | 0x43960000 (300.0) | 0x00d8ce50 | 関数がない未実装 |
| 0x00cad3e0 | 0x00f5fe64 | fVATSMeleeReachMult | 0x40000000 (2.0) | 0x00d8ce60 | 関数がない未実装 |
| 0x00cad440 | 0x00f5fe70 | fVATSStrangerDistance | 0x43400000 (192.0) | 0x00d8ce70 | 関数がない未実装 |
| 0x00cad4a0 | 0x00f5fe7c | fVATSStrangerOdds | 0x3dcccccd (0.1) | 0x00d8ce80 | 関数がない未実装 |
| 0x00cad500 | 0x00f5fe88 | iVATSStrangerMaxHP | 0x00000032 (i32 50) | 0x00d8ce90 | 関数がない未実装 |
| 0x00cad560 | 0x00f5fe94 | fVatsShotgunSpreadRatio | 0x3f800000 (1.0) | 0x00d8cea0 | 関数がない未実装 |
| 0x00cad5c0 | 0x00f5fea0 | fVATSParalyzePalmChance | 0x3dcccccd (0.1) | 0x00d8ceb0 | 関数がない未実装 |
| 0x00cad620 | 0x00f5feac | fVATSGrenadeSuccessExplodeTimer | 0x00000000 (0.0) | 0x00d8cec0 | 関数がない未実装 |
| 0x00cad680 | 0x00f5feb8 | fVATSGrenadeSuccessMaxDistance | 0x42960000 (75.0) | 0x00d8ced0 | 関数がない未実装 |
| 0x00cad6e0 | 0x00f5fec4 | fVATSCriticalChanceBonus | 0x41700000 (15.0) | 0x00d8cee0 | 関数がない未実装 |
| 0x00cad740 | 0x00f5fed0 | fVATSH2HWarpDistanceMult | 0x3f000000 (0.5) | 0x00d8cef0 | 関数がない未実装 |
| 0x00cad7a0 | 0x00f5fedc | fVATSMeleeWarpDistanceMult | 0x3f000000 (0.5) | 0x00d8cf00 | 関数がない未実装 |
| 0x00cad800 | 0x00f5fee8 | fVATSAutomaticMeleeDamageMult | 0x40000000 (2.0) | 0x00d8cf10 | 関数がない未実装 |
| 0x00cad860 | 0x00f5fef4 | fWeaponConditionJam1 | 0x3ecccccd (0.4) | 0x00d8cf20 | 関数がない未実装 |
| 0x00cad8c0 | 0x00f5ff00 | fWeaponConditionJam2 | 0x3e4ccccd (0.2) | 0x00d8cf30 | 関数がない未実装 |
| 0x00cad920 | 0x00f5ff0c | fWeaponConditionJam3 | 0x3dcccccd (0.1) | 0x00d8cf40 | 関数がない未実装 |

Notes:
- f-vs-i per row from the exe: 24 rows are f-prefixed f32; ONE i32 row: iVATSStrangerMaxHP (bits 0x00000032, i32 50). Four zero f32 values (fVATSCamTransRBStart / RBRampDown / RBDownStart, fVATSGrenadeSuccessExplodeTimer). No negative values.
- Canon spelling preserved verbatim from .rdata, including the exe's own "fVatsShotgunSpreadRatio" (lowercase "ats").
- Rows stopped: NONE so far.
- Next frontier row (verified in exe this lane, NOT implemented): 0x00cad980 fWeaponConditionJam4, object 0x00f5ff18, bits 0x3d4ccccd (0.05), thunk 0x00d8cf50.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **139738da748f44c8f528fa4c55dc4cb30c8428f8** on port/s2-w05, stacked on 404112e (CA-22). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 292 insertions, 5 deletions). Implemented rows: the 25 listed above (0x00cad020–0x00cad920 in VA order): fVATSGrenadeDistAimZMult, fVATSImageSpaceTransitionTime, fVATSPlaybackDelay, fVATSCamTransRBStrengthCap, fVATSCamTransRBRampup, fVATSCamTransRBStart, fVATSCamTransRBRampDown, fVATSCamTransRBDownStart, fVATSPlayerDamageMult, fVATSMeleeMaxDistance, fVATSMeleeReachMult, fVATSStrangerDistance, fVATSStrangerOdds, iVATSStrangerMaxHP, fVatsShotgunSpreadRatio, fVATSParalyzePalmChance, fVATSGrenadeSuccessExplodeTimer, fVATSGrenadeSuccessMaxDistance, fVATSCriticalChanceBonus, fVATSH2HWarpDistanceMult, fVATSMeleeWarpDistanceMult, fVATSAutomaticMeleeDamageMult, fWeaponConditionJam1, fWeaponConditionJam2, fWeaponConditionJam3. Post-commit tree verified clean, HEAD = 139738d.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: TWENTY_THIRD_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 550→575 / 22→23 blocks; lib.rs exports TWENTY_THIRD_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (whole-file grep for FUN_/DAT_/Cls_/GlobalObjectO2 over the new setting_collection.rs: ZERO hits). Unit tests in the established style: twenty_third_block_settings_carry_measured_names_and_value_bits (f32 reads 0.4/0.15/3.0/0.5/2.0/0.0/1.0/300.0/192.0/0.1/75.0/15.0/0.2; i32 read iVATSStrangerMaxHP = 50) and register_inserts_each_twenty_third_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 575 with twenty-third-block lookup.
- Transferred-file SHA-256 verified on PC before commit (setting_collection.rs 990deff3…, lib.rs 04afb46e… — both matched the VM-side hashes).
- Pre-commit PC process check: cargo/rustc processes were initially present (a `cargo test -p fo3_esm` from another lane, rustc children active); this lane WAITED until tasklist showed NO cargo.exe/rustc.exe processes at all before transferring/committing. At commit time HEAD was still 404112e with only the 2 intended files modified.
- VM VERIFICATION (before transfer, per brief): tree = CA-22's verified tree with the 2 new files overlaid, flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite `cargo test -p fo3_ui` **PASS — 87 passed, 0 failed** (84 unit tests incl. the 2 new twenty-third-block tests and the 575-count aggregate test, + 1 golden_formulas + 2 golden_real_data + 0 doc-tests; baseline at 404112e was 85/0, +2 as expected). `cargo check -p fo3_ui` PASS — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–22.
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00cad980 (fWeaponConditionJam4, object 0x00f5ff18, bits 0x3d4ccccd f32 0.05, thunk 0x00d8cf50 — exe-verified this lane, NOT implemented).
- Rows stopped: NONE. All 25 candidate rows implemented.
- Lane DONE 2026-12-05 ~10:05 JST.
