# S2-W3-F3BLK-CA-8 status — f3blk_00ca0000 frontier, eighth slice (ledger-S026)

- Lane start: 2026-12-05 07:42 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD verified 792522dfde5c0841d848a44ab70871b4c8b772f8 (CA-7's commit), tree clean.
- Prior slices: CA-7 read. Slices 1–7 implemented 175 rows (0x00ca0030–0x00ca4170). Canon machinery reused UNCHANGED: 12-byte Setting (vtable 0x00db3a94, value-bits union, name pointer), ensure singleton (401 buckets), Register via vtable +4, pointer-identity keying, verbatim duplicate log, atexit destructor thunks.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (capstone + .data/.rdata; script/output in step2-scratch-f3blk-ca-8/exe_check8.py / exe_check8_out.txt).
- Base files pulled from PC match CA-7's committed SHA-256 exactly (setting_collection.rs 9d7f5e45…, lib.rs 4b876ca3…).

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Next 25 rows in address order after CA-7's last row (0x00ca4170), from audit/chunks/ledger-S026.tsv. ALL 25 verdicts are 未実装 (関数がない未実装); none 合格, none 現代化層 (only 現代化層 row 0x00ca74f0 far outside range). Binary check: all 25 initializers identical 28-instruction shape (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 25/25; all 25 thunks = mov ecx,<obj>; jmp 0x00403170 — 25/25; all 25 objects vtable 0x00db3a94 — 25/25. No row stopped.

| VA | object | name | value bits | verdict |
|---|---|---|---|---|
| 0x00ca41d0 | 0x00f5eb38 | fOverShoulderOffsetPointZoomingZ | 0xc1200000 (-10.0) | 未実装 |
| 0x00ca4230 | 0x00f5eb44 | fOverShoulderOffsetPointX | 0x42c4cccd (98.4) | 未実装 |
| 0x00ca4290 | 0x00f5eb50 | fOverShoulderOffsetPointY | 0x41800000 (16.0) | 未実装 |
| 0x00ca42f0 | 0x00f5eb5c | fOverShoulderOffsetPointZ | 0xc1c66666 (-24.8) | 未実装 |
| 0x00ca4350 | 0x00f5eb68 | fMountedMaxLookingDown | 0x42200000 (40.0) | 未実装 |
| 0x00ca43b0 | 0x00f5eb74 | fSittingMaxLookingDown | 0x42200000 (40.0) | 未実装 |
| 0x00ca4410 | 0x00f5eb80 | iLowResponsiblityLevel | 0x00000024 (i32 36) | 未実装 |
| 0x00ca4470 | 0x00f5eb8c | iMediumResponsiblityLevel | 0x00000032 (i32 50) | 未実装 |
| 0x00ca44d0 | 0x00f5eb98 | iHighResponsibility | 0x0000005a (i32 90) | 未実装 |
| 0x00ca4530 | 0x00f5eba4 | fDistanceExteriorReactCombat | 0x44160000 (600.0) | 未実装 |
| 0x00ca4590 | 0x00f5ebb0 | fDistanceInteriorReactCombat | 0x43960000 (300.0) | 未実装 |
| 0x00ca45f0 | 0x00f5ebbc | fFleeIsSafeTimer | 0x41f00000 (30.0) | 未実装 |
| 0x00ca4650 | 0x00f5ebc8 | fBowHoldTimer | 0x3f4ccccd (0.8) | 未実装 |
| 0x00ca46b0 | 0x00f5ebd4 | fCombatRoundAmount | 0x40400000 (3.0) | 未実装 |
| 0x00ca4710 | 0x00f5ebe0 | iCurrentTargetBonus | 0x00000032 (i32 50) | 未実装 |
| 0x00ca4770 | 0x00f5ebec | fRemoteCombatMissedAttack | 0x40800000 (4.0) | 未実装 |
| 0x00ca47d0 | 0x00f5ebf8 | fDyingTimer | 0x40000000 (2.0) | 未実装 |
| 0x00ca4830 | 0x00f5ec04 | fReEquipArmorTime | 0x3f800000 (1.0) | 未実装 |
| 0x00ca4890 | 0x00f5ec10 | fPlayerDeathReloadTime | 0x40a00000 (5.0) | 未実装 |
| 0x00ca48f0 | 0x00f5ec1c | fPlayerWeaponReloadTimer | 0x3f000000 (0.5) | 未実装 |
| 0x00ca4950 | 0x00f5ec28 | fPlayerPipBoyLightTimer | 0x3f4ccccd (0.8) | 未実装 |
| 0x00ca49b0 | 0x00f5ec34 | fObjectWeightPickupDetectionMult | 0x3f800000 (1.0) | 未実装 |
| 0x00ca4a10 | 0x00f5ec40 | fSpellCastingDetectionMod | 0x41200000 (10.0) | 未実装 |
| 0x00ca4a70 | 0x00f5ec4c | fSpellCastingDetectionHitActorMod | 0x42200000 (40.0) | 未実装 |
| 0x00ca4ad0 | 0x00f5ec58 | fDetectionActionTimer | 0x3f99999a (1.2) | 未実装 |

Notes:
- Canon name bytes reproduce the exe exactly, including the misspellings `iLowResponsiblityLevel` / `iMediumResponsiblityLevel` (missing the second "i" of Responsibility) at 0x00ca4410 / 0x00ca4470; `iHighResponsibility` at 0x00ca44d0 is spelled correctly in the exe and has no "Level" suffix.
- f-vs-i: 4 i-prefixed rows (i32), other 21 f-prefixed with f32-sensible bits.
- Exclusions: 0x00ca74f0 (現代化層, outside range); rows ≥ 0x00ca4b30 beyond slice. Rows stopped: NONE.

## Implementation

- Extended crates/fo3_ui/src/setting_collection.rs in the established style: EIGHTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 175→200 / 7→8 blocks; lib.rs exports EIGHTH_BLOCK_SETTINGS. Unit tests in the established style: eighth_block_settings_carry_measured_names_and_value_bits (incl. i32 reads 36/50/90/50, f32 reads -10.0/98.4/-24.8/600.0/0.8/1.2) and register_inserts_each_eighth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 200 with eighth-block lookup.
- No decompiler identifiers in new code/comments.
- COMMIT (PC, local only, no push): **a47733aae1398bec6b46794e77ecd8219424609f** on port/s2-w05, stacked on 792522d. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 288 insertions, 5 deletions). Transferred-file SHA-256 verified on PC before commit (setting_collection.rs 18ab3272…, lib.rs d1aa4f5a…).
- VM VERIFICATION of a47733a (fresh git archive, tar SHA-256 fd4970cefed4f7f951268f8d53ff80718d25c21c5fa618104a1251f38933f829 verified after transfer; flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir): `cargo check -p fo3_ui` **PASS** — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–7. Scoped `cargo test -p fo3_ui setting_collection`: **21 passed, 0 failed** (33 filtered out; slice 7 had 19, +2 new tests).
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00ca4b30 (fCheckDeadBodyTimer).
- Rows stopped: NONE. All 25 candidate rows implemented.
