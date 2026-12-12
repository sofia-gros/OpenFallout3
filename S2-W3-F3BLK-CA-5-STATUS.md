# S2-W3-F3BLK-CA-5 status — f3blk_00ca0000 frontier, fifth slice (ledger-S026)

- Lane start: 2026-12-05 07:24 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, expected HEAD 113e7781e59804b844baa33f5259bce1fc198db2 (slice 4).
- Prior slices read: CA-3, CA-4 (CA-1/2 via their summaries). Slices 1–4 implemented 100 rows (0x00ca0030–0x00ca2550). Canon machinery reused UNCHANGED: 12-byte Setting (vtable 0x00db3a94, value-bits union, name pointer), ensure singleton (401 buckets), Register via vtable +4, pointer-identity keying, verbatim duplicate log, atexit destructor thunks.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (capstone + .data/.rdata; script/output in step2-scratch-f3blk-ca-5/exe_check5.py / exe_check5_out.txt).

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Next 25 rows in address order starting at 0x00ca25b0, from audit/chunks/ledger-S026.tsv. ALL 25 verdicts are 未実装 (関数がない未実装); none 合格, none 現代化層 (only 現代化層 row 0x00ca74f0 far outside range). Binary check: all 25 initializers identical 28-instruction shape (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 25/25; all 25 thunks = mov ecx,<obj>; jmp 0x00403170 — 25/25; all 25 objects vtable 0x00db3a94 — 25/25. No row stopped.

| VA | object | name | value bits | verdict |
|---|---|---|---|---|
| 0x00ca25b0 | 0x00f5e7b4 | fLockPickQualityBase | 0x3f800000 (1.0) | 未実装 |
| 0x00ca2610 | 0x00f5e7c0 | fLockPickQualityMult | 0x3ca3d70a (0.02) | 未実装 |
| 0x00ca2670 | 0x00f5e7cc | fLockPickBreakBase | 0x3d4ccccd (0.05) | 未実装 |
| 0x00ca26d0 | 0x00f5e7d8 | fLockPickBreakMult | 0xba83126f (-0.001) | 未実装 |
| 0x00ca2730 | 0x00f5e7e4 | fLockTrapGoOffBase | 0x3ca3d70a (0.02) | 未実装 |
| 0x00ca2790 | 0x00f5e7f0 | fLockTrapGoOffMult | 0xbb03126f (-0.002) | 未実装 |
| 0x00ca27f0 | 0x00f5e7fc | iAlertAgressionMin | 0x00000032 (i32 50) | 未実装 |
| 0x00ca2850 | 0x00f5e808 | iCrimeAlarmRecDistance | 0x00002710 (i32 10000) | 未実装 |
| 0x00ca28b0 | 0x00f5e814 | fCrimeAlarmRespMult | 0x3fd9999a (1.7) | 未実装 |
| 0x00ca2910 | 0x00f5e820 | iNumberGuardsCrimeResponse | 0x00000004 (i32 4) | 未実装 |
| 0x00ca2970 | 0x00f5e82c | iNumberActorsInCombatPlayer | 0x00000014 (i32 20) | 未実装 |
| 0x00ca29d0 | 0x00f5e838 | iNumberActorsAllowedToFollowPlayer | 0x00000006 (i32 6) | 未実装 |
| 0x00ca2a30 | 0x00f5e844 | fAIMoveDistanceToRecalcFollowPath | 0x43960000 (300.0) | 未実装 |
| 0x00ca2a90 | 0x00f5e850 | fAIPursueDistanceLineOfSight | 0x451c4000 (2500.0) | 未実装 |
| 0x00ca2af0 | 0x00f5e85c | fAIEscortWaitDistanceExterior | 0x40000000 (2.0) | 未実装 |
| 0x00ca2b50 | 0x00f5e868 | fAIEscortWaitDistanceInterior | 0x44000000 (512.0) | 未実装 |
| 0x00ca2bb0 | 0x00f5e874 | fAIEscortHysteresisWidth | 0x42480000 (50.0) | 未実装 |
| 0x00ca2c10 | 0x00f5e880 | fAItalktosameNPCtimer | 0x42f00000 (120.0) | 未実装 |
| 0x00ca2c70 | 0x00f5e88c | fAItalktoNPCtimer | 0x42700000 (60.0) | 未実装 |
| 0x00ca2cd0 | 0x00f5e898 | fAIMaxHeadTrackDistanceFromPC | 0x44fa0000 (2000.0) | 未実装 |
| 0x00ca2d30 | 0x00f5e8a4 | fAIMaxHeadTrackDistance | 0x43c80000 (400.0) | 未実装 |
| 0x00ca2d90 | 0x00f5e8b0 | fAIBestHeadTrackDistance | 0x43fa0000 (500.0) | 未実装 |
| 0x00ca2df0 | 0x00f5e8bc | fAIInteriorHeadTrackMult | 0x3f000000 (0.5) | 未実装 |
| 0x00ca2e50 | 0x00f5e8c8 | fAIMinGreetingDistance | 0x43160000 (150.0) | 未実装 |
| 0x00ca2eb0 | 0x00f5e8d4 | fAIMaxSmileDistance | 0x43480000 (200.0) | 未実装 |

Notes:
- Exact exe spellings preserved byte-for-byte: `iAlertAgressionMin` (exe spells "Agression", one 'g'), `fAIPursueDistanceLineOfSight` (exe spells "Pursue"), `fAItalktosameNPCtimer` / `fAItalktoNPCtimer` (lowercase "talk"/"to"/"same"/"timer" as in exe).
- f-vs-i: 5 i-prefixed rows (0x00ca27f0, 2850, 2910, 2970, 29d0) carry small-integer bits; other 20 are f-prefixed with f32-sensible bits.
- Destructor cleanup gate (first byte 'S'): all names begin 'i'/'f', never taken.
- Exclusions: 0x00ca74f0 (現代化層, outside range); rows ≥ 0x00ca2f10 beyond slice. Rows stopped: NONE.

## Implementation

- Worktree verified on PC before coding: branch port/s2-w05, tree CLEAN, HEAD 113e7781e59804b844baa33f5259bce1fc198db2 — exactly the brief's stated base (slice 4 final).
- Extended `crates/fo3_ui/src/setting_collection.rs` following slices 1–4 exactly: 25 new statics + `FIFTH_BLOCK_SETTINGS` array + 25 `initialize_setting_*` functions (address order, VAs in doc comments), reusing existing ensure/Register/Remove/exit-cleanup machinery — no collaborator changes. Header doc updated 100→125 settings (5 blocks). `crates/fo3_ui/src/lib.rs`: `FIFTH_BLOCK_SETTINGS` added to the `pub use setting_collection::{…}` list (only lib.rs change).
- Tests (established style): new `fifth_block_settings_carry_measured_names_and_value_bits` (per-object name/bits for all 25 + asserts: i32 50 / 10000 / 4 / 20 / 6; f32 1.0 / -0.001 / 1.7 / 2500.0 / 512.0 / 0.5), new `register_inserts_each_fifth_block_setting_once_and_lookup_finds_it` (local collection, 25 → remove all → 0), and the global initializer test extended to all 125 initializers (count 125, cleanup → 0, lookup of FIFTH_BLOCK_SETTINGS[24] added).
- Staging: files SHA-256 verified on PC before copy-in (setting_collection.rs 9b9f7b06…, lib.rs a1baafa5…). Committed blobs = VM originals' git blob hashes (setting_collection.rs 61c9ea7176666feea816d1f974f0a14f6acb749c, lib.rs 96eaa0a1620c5e63c087ac61a43f80f4df5288c6). Commit-diff naming grep (FUN_/DAT_/Cls_/GlobalObjectO2): 0 matches in the diff. Worktree clean after commit.
- COMMIT: **ac61b45b4f1a7074ab9c2c549b6c0b5236a12224** on port/s2-w05 (stacked on 113e778; local only, NO push).
- VM VERIFICATION of ac61b45 (fresh git archive, tar SHA-256 d331f31dc2ab9ca914a99547ee8a0cf02847d81cfe35fcc8154ab2a2d7bf20f9 verified after transfer; extracted files identical to VM originals modulo CRLF; flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1): `cargo check -p fo3_ui` **PASS** — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–4. Scoped `cargo test -p fo3_ui setting_collection`: **15 passed, 0 failed** (33 filtered out; slice 4 had 13, +2 new tests).
- Rows implemented: **25** (0x00ca25b0–0x00ca2eb0, all 未実装 at candidate time). Rows stopped: none. Rows excluded: 0x00ca74f0 (現代化層, outside range), all rows ≥ 0x00ca2f10 (beyond slice). Ledger rows NOT flipped by this lane (coordinator verification queue).
- Lane DONE 2026-12-05 ~07:40 JST.
