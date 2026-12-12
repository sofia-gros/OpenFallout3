# S2-W3-F3BLK-CA-10 status — f3blk_00ca0000 frontier, tenth slice (ledger-S026)

- Lane start: 2026-12-05 08:01 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD verified eac3d599a3fe6dbec252a0f074c951748f942782 (CA-9's commit), tree clean.
- BATCH-CA-8 check: its status file shows fold-forward accepted at eac3d59 with build/test marked running, but PC process check at lane start found NO cargo/rustc processes — no batch build running against w05; safe to edit. This lane's commit lands on top; fold-forward covers the batch.
- Prior slices: CA-9 read. Slices 1–9 implemented 225 rows (0x00ca0030–0x00ca5430). Canon machinery reused UNCHANGED: 12-byte Setting (vtable 0x00db3a94, value-bits union, name pointer), ensure singleton (401 buckets), Register via vtable +4, pointer-identity keying, verbatim duplicate log, atexit destructor thunks.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (capstone + .data/.rdata; script/output in step2-scratch-f3blk-ca-10/exe_check10.py / exe_check10_out.txt).

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Next 25 rows in address order after CA-9's last row (0x00ca5430), from audit/chunks/ledger-S026.tsv. ALL 25 verdicts are 関数がない未実装; none 合格, none 現代化層 (only 現代化層 row 0x00ca74f0 far outside range, excluded permanently). Binary check this lane: all 25 initializers identical 28-instruction shape (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 25/25; all 25 thunks = mov ecx,<obj>; jmp 0x00403170 — 25/25; all 25 objects vtable 0x00db3a94 — 25/25. No row stopped.

| VA | object | name | value bits | verdict |
|---|---|---|---|---|
| 0x00ca5490 | 0x00f5ed90 | fSandboxBreakfastMin | 0x40c00000 (6.0) | 関数がない未実装 |
| 0x00ca54f0 | 0x00f5ed9c | fSandboxBreakfastMax | 0x41100000 (9.0) | 関数がない未実装 |
| 0x00ca5550 | 0x00f5eda8 | fSandboxLunchMin | 0x41300000 (11.0) | 関数がない未実装 |
| 0x00ca55b0 | 0x00f5edb4 | fSandboxLunchMax | 0x41600000 (14.0) | 関数がない未実装 |
| 0x00ca5610 | 0x00f5edc0 | fSandboxDinnerMin | 0x41880000 (17.0) | 関数がない未実装 |
| 0x00ca5670 | 0x00f5edcc | fSandboxDinnerMax | 0x41a00000 (20.0) | 関数がない未実装 |
| 0x00ca56d0 | 0x00f5edd8 | fSandboxMealDurationMin | 0x3f000000 (0.5) | 関数がない未実装 |
| 0x00ca5730 | 0x00f5ede4 | fSandboxMealDurationMax | 0x40000000 (2.0) | 関数がない未実装 |
| 0x00ca5790 | 0x00f5edf0 | fSandboxDurationBase | 0x41200000 (10.0) | 関数がない未実装 |
| 0x00ca57f0 | 0x00f5edfc | fSandboxDurationMultFurniture | 0x40000000 (2.0) | 関数がない未実装 |
| 0x00ca5850 | 0x00f5ee08 | fSandboxDurationMultIdleMarker | 0x3f800000 (1.0) | 関数がない未実装 |
| 0x00ca58b0 | 0x00f5ee14 | fSandboxDurationMultEating | 0x3f400000 (0.75) | 関数がない未実装 |
| 0x00ca5910 | 0x00f5ee20 | fSandboxDurationMultWandering | 0x3f000000 (0.5) | 関数がない未実装 |
| 0x00ca5970 | 0x00f5ee2c | fSandboxEnergyMult | 0x3d4ccccd (0.05) | 関数がない未実装 |
| 0x00ca59d0 | 0x00f5ee38 | fSandboxEnergyMultFurniture | 0xbdcccccd (-0.1) | 関数がない未実装 |
| 0x00ca5a30 | 0x00f5ee44 | fSandboxEnergyMultIdleMarker | 0x3d4ccccd (0.05) | 関数がない未実装 |
| 0x00ca5a90 | 0x00f5ee50 | fSandboxEnergyMultEating | 0xbd4ccccd (-0.05) | 関数がない未実装 |
| 0x00ca5af0 | 0x00f5ee5c | fSandboxEnergyMultWandering | 0x3e4ccccd (0.2) | 関数がない未実装 |
| 0x00ca5b50 | 0x00f5ee68 | fSandboxDurationRangeMult | 0x3e800000 (0.25) | 関数がない未実装 |
| 0x00ca5bb0 | 0x00f5ee74 | fRadiationResistanceAvoidLevel | 0x41200000 (10.0) | 関数がない未実装 |
| 0x00ca5c10 | 0x00f5ee80 | iSkillPointsTagSkillMult | 0x00000001 (i32 1) | 関数がない未実装 |
| 0x00ca5c70 | 0x00f5ee8c | fKarmaModKillingEvilActor | 0x3f800000 (1.0) | 関数がない未実装 |
| 0x00ca5cd0 | 0x00f5ee98 | fKarmaModMurderingNonEvilNPC | 0xc2c80000 (-100.0) | 関数がない未実装 |
| 0x00ca5d30 | 0x00f5eea4 | fKarmaModMurderingNonEvilCreature | 0xc1c80000 (-25.0) | 関数がない未実装 |
| 0x00ca5d90 | 0x00f5eeb0 | fKarmaModStealing | 0xc0a00000 (-5.0) | 関数がない未実装 |

Notes:
- f-vs-i: only 1 i-prefixed row (iSkillPointsTagSkillMult, i32 1); other 24 f-prefixed with f32-sensible bits, including negative karma modifiers.
- No canon misspellings in this slice's name bytes (all read verbatim from .rdata this lane).
- Exclusions: 0x00ca74f0 (現代化層, outside range, permanently excluded); rows ≥ 0x00ca5df0 beyond slice. Rows stopped: NONE.
- Next frontier row (verified in exe this lane, NOT implemented): 0x00ca5df0 iKarmaMin, object 0x00f5eebc, bits 0xfffffc18 (i32 -1000), thunk 0x00d8bb00.

## Implementation

- Extended crates/fo3_ui/src/setting_collection.rs in the established style: TENTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 225→250 / 9→10 blocks; lib.rs exports TENTH_BLOCK_SETTINGS. Unit tests in the established style: tenth_block_settings_carry_measured_names_and_value_bits (incl. i32 read 1, f32 reads 6.0/20.0/0.75/0.05/-0.1/0.25/-100.0/-25.0/-5.0) and register_inserts_each_tenth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 250 with tenth-block lookup.
- No decompiler identifiers in new code/comments (added-lines grep: ZERO).
- COMMIT (PC, local only, no push): **7959db21f153b07481996deece8d01f2f1eb4dac** on port/s2-w05, stacked on eac3d59. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 286 insertions, 5 deletions). Transferred-file SHA-256 verified on PC before commit (setting_collection.rs 9c8617a3…, lib.rs 3a88568f…).
- VM VERIFICATION of 7959db2 (fresh git archive, tar SHA-256 b001f6f8de08339937a8192309d4b23c281e3a2cc81e84a83bc2166335a2bc59 verified after transfer; flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir): FULL fo3_ui suite `cargo test -p fo3_ui` **PASS — 61 passed, 0 failed** (58 unit tests incl. the 2 new tenth-block tests and the 250-count aggregate test, + 1 golden_formulas + 2 golden_real_data + 0 doc-tests). `cargo check -p fo3_ui` PASS — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–9.
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00ca5df0 (iKarmaMin).
- Rows stopped: NONE. All 25 candidate rows implemented.
- Lane DONE 2026-12-05 ~08:2x JST.
