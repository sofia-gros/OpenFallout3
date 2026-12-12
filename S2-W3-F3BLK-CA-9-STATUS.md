# S2-W3-F3BLK-CA-9 status — f3blk_00ca0000 frontier, ninth slice (ledger-S026)

- Lane start: 2026-12-05 07:53 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD verified a47733aae1398bec6b46794e77ecd8219424609f (CA-8's commit), tree clean.
- Prior slices: CA-8 read. Slices 1–8 implemented 200 rows (0x00ca0030–0x00ca4ad0). Canon machinery reused UNCHANGED: 12-byte Setting (vtable 0x00db3a94, value-bits union, name pointer), ensure singleton (401 buckets), Register via vtable +4, pointer-identity keying, verbatim duplicate log, atexit destructor thunks.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (capstone + .data/.rdata; script/output in step2-scratch-f3blk-ca-9/exe_check9.py / exe_check9_out.txt).

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Next 25 rows in address order after CA-8's last row (0x00ca4ad0), from audit/chunks/ledger-S026.tsv. ALL 25 verdicts are 未実装 (関数がない未実装); none 合格, none 現代化層 (only 現代化層 row 0x00ca74f0 far outside range). Binary check: all 25 initializers identical 28-instruction shape (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 25/25; all 25 thunks = mov ecx,<obj>; jmp 0x00403170 — 25/25; all 25 objects vtable 0x00db3a94 — 25/25. No row stopped.

| VA | object | name | value bits | verdict |
|---|---|---|---|---|
| 0x00ca4b30 | 0x00f5ec64 | fCheckDeadBodyTimer | 0x41a00000 (20.0) | 未実装 |
| 0x00ca4b90 | 0x00f5ec70 | fAIIdleAnimationDistance | 0x44fa0000 (2000.0) | 未実装 |
| 0x00ca4bf0 | 0x00f5ec7c | fAIUseWeaponDistance | 0x459c4000 (5000.0) | 未実装 |
| 0x00ca4c50 | 0x00f5ec88 | iAINumberActorsComplexScene | 0x00000014 (i32 20) | 未実装 |
| 0x00ca4cb0 | 0x00f5ec94 | fShaderShadowUpdateDistance | 0x453b8000 (3000.0) | 未実装 |
| 0x00ca4d10 | 0x00f5eca0 | fSortActorDistanceListTimer | 0x40400000 (3.0) | 未実装 |
| 0x00ca4d70 | 0x00f5ecac | iDispKaramMax | 0x00000014 (i32 20) | 未実装 |
| 0x00ca4dd0 | 0x00f5ecb8 | iStealWarnings | 0x00000002 (i32 2) | 未実装 |
| 0x00ca4e30 | 0x00f5ecc4 | iPickPocketWarnings | 0x00000002 (i32 2) | 未実装 |
| 0x00ca4e90 | 0x00f5ecd0 | iGuardWarnings | 0x00000002 (i32 2) | 未実装 |
| 0x00ca4ef0 | 0x00f5ecdc | fWarningTimer | 0x40a00000 (5.0) | 未実装 |
| 0x00ca4f50 | 0x00f5ece8 | fTakeBackTimerSetting | 0x41a00000 (20.0) | 未実装 |
| 0x00ca4fb0 | 0x00f5ecf4 | iCoolDownTimerSetting | 0x00000003 (i32 3) | 未実装 |
| 0x00ca5010 | 0x00f5ed00 | fPerceptionMult | 0x43c80000 (400.0) | 未実装 |
| 0x00ca5070 | 0x00f5ed0c | fGuardPackageAttackRadiusMult | 0x3e800000 (0.25) | 未実装 |
| 0x00ca50d0 | 0x00f5ed18 | fAmbushOverRideRadiusforPlayerDetection | 0x447a0000 (1000.0) | 未実装 |
| 0x00ca5130 | 0x00f5ed24 | fSandBoxSearchRadius | 0x45bb8000 (6000.0) | 未実装 |
| 0x00ca5190 | 0x00f5ed30 | fSandBoxExtraDialogueRange | 0x43c00000 (384.0) | 未実装 |
| 0x00ca51f0 | 0x00f5ed3c | iSandBoxPreventRepeatedActionTime | 0x0000001e (i32 30) | 未実装 |
| 0x00ca5250 | 0x00f5ed48 | iMinSandboxRescanSeconds | 0x00000003 (i32 3) | 未実装 |
| 0x00ca52b0 | 0x00f5ed54 | iMaxSandboxRescanSeconds | 0x00000006 (i32 6) | 未実装 |
| 0x00ca5310 | 0x00f5ed60 | fSandboxSleepStartMin | 0x41980000 (19.0) | 未実装 |
| 0x00ca5370 | 0x00f5ed6c | fSandboxSleepStartMax | 0x3f800000 (1.0) | 未実装 |
| 0x00ca53d0 | 0x00f5ed78 | fSandboxSleepDurationMin | 0x40c00000 (6.0) | 未実装 |
| 0x00ca5430 | 0x00f5ed84 | fSandboxSleepDurationMax | 0x41200000 (10.0) | 未実装 |

Notes:
- Canon name bytes reproduce the exe exactly, including `iDispKaramMax` at 0x00ca4d70 ("Karam", not "Karma") and `fAmbushOverRideRadiusforPlayerDetection` at 0x00ca50d0 (capital R in "OverRide", lowercase "for").
- f-vs-i: 9 i-prefixed rows (i32), other 16 f-prefixed with f32-sensible bits.
- Exclusions: 0x00ca74f0 (現代化層, outside range); rows ≥ 0x00ca5490 beyond slice. Rows stopped: NONE.

## Implementation

- Extended crates/fo3_ui/src/setting_collection.rs in the established style: NINTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 200→225 / 8→9 blocks; lib.rs exports NINTH_BLOCK_SETTINGS. Unit tests in the established style: ninth_block_settings_carry_measured_names_and_value_bits (incl. i32 reads 20/20/2/3/30/6, f32 reads 20.0/5000.0/0.25/1000.0/6000.0/19.0) and register_inserts_each_ninth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 225 with ninth-block lookup.
- No decompiler identifiers in new code/comments.
- COMMIT (PC, local only, no push): **eac3d599a3fe6dbec252a0f074c951748f942782** on port/s2-w05, stacked on a47733a. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 290 insertions, 5 deletions). Transferred-file SHA-256 verified on PC before commit (setting_collection.rs 4049f280…, lib.rs 86bd1680…).
- VM VERIFICATION of eac3d59 (fresh git archive, tar SHA-256 16cce84611215e33511b0afea6e4f40cc71677a4cb8855ce7e74a874b82b3cb5 verified after transfer; flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir): `cargo check -p fo3_ui` **PASS** — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–8. Scoped `cargo test -p fo3_ui setting_collection`: **23 passed, 0 failed** (33 filtered out; slice 8 had 21, +2 new tests).
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00ca5490 (fSandboxBreakfastMin).
- Rows stopped: NONE. All 25 candidate rows implemented.
