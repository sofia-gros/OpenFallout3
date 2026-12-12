# S2-W3-F3BLK-CA-11 status — f3blk_00ca0000 frontier, eleventh slice (ledger-S026)

- Lane start: 2026-12-05 08:11 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD verified 7959db21f153b07481996deece8d01f2f1eb4dac (CA-10's commit), tree clean.
- BATCH-CA-9 check: no BATCH-CA-9 status file exists yet; PC process check at lane start found NO cargo/rustc processes — no batch build running against w05; safe to edit. This lane's commit lands on top; fold-forward covers the batch.
- Prior slices: CA-10 + RA-CA-9 read. Slices 1–10 implemented 250 rows (0x00ca0030–0x00ca5d90). Canon machinery reused UNCHANGED: 12-byte Setting (vtable 0x00db3a94, value-bits union, name pointer), ensure singleton (401 buckets), Register via vtable +4, pointer-identity keying, verbatim duplicate log, atexit destructor thunks.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (capstone + .data/.rdata; scripts/output in step2-scratch-f3blk-ca-11/exe_check11*.py / *_out.txt).

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Next 25 rows in address order after CA-10's last row (0x00ca5d90), from audit/chunks/ledger-S026.tsv. ALL 25 verdicts are 関数がない未実装; none 合格, none 現代化層 (only 現代化層 row 0x00ca74f0 far outside range, excluded permanently). Binary check this lane: all 25 initializers identical 28-instruction shape (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 25/25 normalized signatures equal; all 25 thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching the initializer push — 25/25; all 25 objects vtable 0x00db3a94 — 25/25. No row stopped.

**Object-address discontinuity found and handled (exe-verified):** rows 0–12 sit at 0x00f5eebc + 12·k, but row 13's initializer pushes object **0x00f5ef98**, not 0x00f5ef58 — the 64 bytes at 0x00f5ef58..0x00f5ef97 hold 16 dwords pointing at earlier (CA-9/CA-10) Setting objects, i.e. some other pointer-array structure, NOT Settings. Rows 13–24 resume the 12-byte stride from 0x00f5ef98. Object VAs below are the ones actually pushed by each initializer and carried by each thunk (verified individually, not stride-assumed).

| VA | object | name | value bits | verdict |
|---|---|---|---|---|
| 0x00ca5df0 | 0x00f5eebc | iKarmaMin | 0xfffffc18 (i32 −1000) | 関数がない未実装 |
| 0x00ca5e50 | 0x00f5eec8 | iKarmaMax | 0x000003e8 (i32 1000) | 関数がない未実装 |
| 0x00ca5eb0 | 0x00f5eed4 | fFollowWalkMaxSpeedupMultiplier | 0x3fc00000 (1.5) | 関数がない未実装 |
| 0x00ca5f10 | 0x00f5eee0 | fFollowWalkMinSlowdownMultiplier | 0x3f400000 (0.75) | 関数がない未実装 |
| 0x00ca5f70 | 0x00f5eeec | fFollowRunMaxSpeedupMultiplier | 0x3fa00000 (1.25) | 関数がない未実装 |
| 0x00ca5fd0 | 0x00f5eef8 | fFollowRunMinSlowdownMultiplier | 0x3f666666 (0.9) | 関数がない未実装 |
| 0x00ca6030 | 0x00f5ef04 | fFollowSlowdownZoneWidth | 0x43160000 (150.0) | 関数がない未実装 |
| 0x00ca6090 | 0x00f5ef10 | fFollowStopZoneMinMult | 0x3f000000 (0.5) | 関数がない未実装 |
| 0x00ca60f0 | 0x00f5ef1c | fFollowWalkZoneMult | 0x3f800000 (1.0) | 関数がない未実装 |
| 0x00ca6150 | 0x00f5ef28 | fFollowMatchSpeedZoneWidth | 0x43000000 (128.0) | 関数がない未実装 |
| 0x00ca61b0 | 0x00f5ef34 | fFollowExtraCatchUpSpeedMult | 0x3e4ccccd (0.2) | 関数がない未実装 |
| 0x00ca6210 | 0x00f5ef40 | fFollowSpaceBetweenFollowers | 0x42c80000 (100.0) | 関数がない未実装 |
| 0x00ca6270 | 0x00f5ef4c | fRadiationAvoidThreshold | 0x42480000 (50.0) | 関数がない未実装 |
| 0x00ca62d0 | 0x00f5ef98 | fDetectionLargeActorThreshold | 0x43070000 (135.0) | 関数がない未実装 |
| 0x00ca6330 | 0x00f5efa4 | fDetectionLargeActorSizeMult | 0x3f800000 (1.0) | 関数がない未実装 |
| 0x00ca6390 | 0x00f5efb0 | fAVDHealthEnduranceMult | 0x40a00000 (5.0) | 関数がない未実装 |
| 0x00ca63f0 | 0x00f5efbc | fAVDHealthEnduranceOffset | 0xbf800000 (−1.0) | 関数がない未実装 |
| 0x00ca6450 | 0x00f5efc8 | fAVDHealthLevelMult | 0x41a00000 (20.0) | 関数がない未実装 |
| 0x00ca64b0 | 0x00f5efd4 | fAVDNPCHealthEnduranceMult | 0x40a00000 (5.0) | 関数がない未実装 |
| 0x00ca6510 | 0x00f5efe0 | fAVDNPCHealthEnduranceOffset | 0xbf800000 (−1.0) | 関数がない未実装 |
| 0x00ca6570 | 0x00f5efec | fAVDNPCHealthLevelMult | 0x41a00000 (20.0) | 関数がない未実装 |
| 0x00ca65d0 | 0x00f5eff8 | fAVDActionPointsMult | 0x40000000 (2.0) | 関数がない未実装 |
| 0x00ca6630 | 0x00f5f004 | fAVDActionPointsBase | 0x42820000 (65.0) | 関数がない未実装 |
| 0x00ca6690 | 0x00f5f010 | fAVDCarryWeightMult | 0x41c80000 (25.0) | 関数がない未実装 |
| 0x00ca66f0 | 0x00f5f01c | fAVDCarryWeightsBase | 0x43160000 (150.0) | 関数がない未実装 |

Notes:
- f-vs-i: 2 i-prefixed rows (iKarmaMin i32 −1000, iKarmaMax i32 1000); other 23 f-prefixed with f32-sensible bits, including negative offsets (−1.0).
- Canon spelling preserved verbatim: "fAVDCarryWeightsBase" (plural "Weights", row 0x00ca66f0) vs "fAVDCarryWeightMult" (singular, row 0x00ca6690) — read from .rdata this lane, NOT normalized.
- Exclusions: 0x00ca74f0 (現代化層, outside range, permanently excluded); rows ≥ 0x00ca6750 beyond slice. Rows stopped: NONE.
- Next frontier row (verified in exe this lane, NOT implemented): 0x00ca6750 fAVDDefaultBodyPartCondition, object 0x00f5f028, bits 0x42c80000 (100.0), thunk 0x00d8bc90.

## Implementation

- Extended crates/fo3_ui/src/setting_collection.rs in the established style: ELEVENTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 250→275 / 10→11 blocks; lib.rs exports ELEVENTH_BLOCK_SETTINGS. Unit tests in the established style: eleventh_block_settings_carry_measured_names_and_value_bits (incl. i32 reads −1000/1000, f32 reads 1.5/0.75/1.25/150.0/128.0/0.2/135.0/−1.0/65.0/25.0) and register_inserts_each_eleventh_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 275 with eleventh-block lookup.
- No decompiler identifiers in new code/comments (added-lines grep: ZERO; the 15 whole-file grep hits are pre-existing in lib.rs base, untouched).
- COMMIT (PC, local only, no push): **5094afb1c6c0c29f9934c82e29153ab326f57509** on port/s2-w05, stacked on 7959db2. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 288 insertions, 5 deletions). Transferred-file SHA-256 verified on PC before commit (setting_collection.rs 6f52a4ef…, lib.rs 30460932…).
- VM VERIFICATION of 5094afb (fresh git archive, tar SHA-256 c4790e94ed2380e9fc8a610daa0cd2b0e21cb5f85b1decfa99f40a474bed1ddf verified after transfer; flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir): FULL fo3_ui suite `cargo test -p fo3_ui` **PASS — 63 passed, 0 failed** (60 unit tests incl. the 2 new eleventh-block tests and the 275-count aggregate test, + 1 golden_formulas + 2 golden_real_data + 0 doc-tests). `cargo check -p fo3_ui` PASS — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–10.
- Notable exe finding for future slices: the Setting object array is NOT one unbroken 12-byte stride — at 0x00f5ef58 a 64-byte pointer-array structure (16 dwords referencing earlier Setting objects) interrupts it, and the chain resumes at 0x00f5ef98. Object VAs must be read from each initializer's push / thunk, never stride-assumed.
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00ca6750 (fAVDDefaultBodyPartCondition).
- Rows stopped: NONE. All 25 candidate rows implemented.
- Lane DONE 2026-12-05 ~08:4x JST.
