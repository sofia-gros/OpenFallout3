# S2-W3-F3BLK-CA-6 status — f3blk_00ca0000 frontier, sixth slice (ledger-S026)

- Lane start: 2026-12-05 07:30 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, expected HEAD ac61b45b4f1a7074ab9c2c549b6c0b5236a12224 (CA-5's commit — to verify).
- Prior slices: CA-5 read (CA-1..4 via summaries). Slices 1–5 implemented 125 rows (0x00ca0030–0x00ca2eb0). Canon machinery reused UNCHANGED: 12-byte Setting (vtable 0x00db3a94, value-bits union, name pointer), ensure singleton (401 buckets), Register via vtable +4, pointer-identity keying, verbatim duplicate log, atexit destructor thunks.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (capstone + .data/.rdata; script/output in step2-scratch-f3blk-ca-6/exe_check6.py / exe_check6_out.txt).

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Next 25 rows in address order after CA-5's last row (0x00ca2eb0), from audit/chunks/ledger-S026.tsv. ALL 25 verdicts are 未実装 (関数がない未実装); none 合格, none 現代化層 (only 現代化層 row 0x00ca74f0 far outside range). Binary check: all 25 initializers identical 28-instruction shape (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 25/25; all 25 thunks = mov ecx,<obj>; jmp 0x00403170 — 25/25; all 25 objects vtable 0x00db3a94 — 25/25. No row stopped.

| VA | object | name | value bits | verdict |
|---|---|---|---|---|
| 0x00ca2f10 | 0x00f5e8e0 | fAIGreetingTimer | 0x41a00000 (20.0) | 未実装 |
| 0x00ca2f70 | 0x00f5e8ec | fAIDefaultSpeechMult | 0x3d4ccccd (0.05) | 未実装 |
| 0x00ca2fd0 | 0x00f5e8f8 | fAIHoldDefaultHeadTrackTimer | 0x41200000 (10.0) | 未実装 |
| 0x00ca3030 | 0x00f5e904 | fAIExteriorSpectatorDetection | 0x447a0000 (1000.0) | 未実装 |
| 0x00ca3090 | 0x00f5e910 | fAIExteriorSpectatorDistance | 0x43e10000 (450.0) | 未実装 |
| 0x00ca30f0 | 0x00f5e91c | fAIInteriorSpectatorDetection | 0x44160000 (600.0) | 未実装 |
| 0x00ca3150 | 0x00f5e928 | fAIInteriorSpectatorDistance | 0x43480000 (200.0) | 未実装 |
| 0x00ca31b0 | 0x00f5e934 | iAIDistanceRadiusMinLocation | 0x00000064 (i32 100) | 未実装 |
| 0x00ca3210 | 0x00f5e940 | fAITrespassWarningTimer | 0x41200000 (10.0) | 未実装 |
| 0x00ca3270 | 0x00f5e94c | fAIAwareofPlayerTimer | 0x40a00000 (5.0) | 未実装 |
| 0x00ca32d0 | 0x00f5e958 | fAIConversationExploreTime | 0x3e800000 (0.25) | 未実装 |
| 0x00ca3330 | 0x00f5e964 | fPowerAttackDelay | 0x3e99999a (0.3) | 未実装 |
| 0x00ca3390 | 0x00f5e970 | fVanityModeDelay | 0x3e800000 (0.25) | 未実装 |
| 0x00ca33f0 | 0x00f5e97c | fVanityModeWheelInMult | 0x3d4ccccd (0.05) | 未実装 |
| 0x00ca3450 | 0x00f5e988 | fVanityModeWheelOutMult | 0x3dcccccd (0.1) | 未実装 |
| 0x00ca34b0 | 0x00f5e994 | fVanityModeWheelMin | 0x41f00000 (30.0) | 未実装 |
| 0x00ca3510 | 0x00f5e9a0 | fVanityModeWheelMax | 0x44160000 (600.0) | 未実装 |
| 0x00ca3570 | 0x00f5e9ac | fVanityModeWheelDefault | 0x42700000 (60.0) | 未実装 |
| 0x00ca35d0 | 0x00f5e9b8 | fVanityModeForceDefault | 0x43960000 (300.0) | 未実装 |
| 0x00ca3630 | 0x00f5e9c4 | fVanityModeWheelDeadMin | 0x42960000 (75.0) | 未実装 |
| 0x00ca3690 | 0x00f5e9d0 | fVanityModeXMult | 0x41f00000 (30.0) | 未実装 |
| 0x00ca36f0 | 0x00f5e9dc | fVanityModeYMult | 0x41200000 (10.0) | 未実装 |
| 0x00ca3750 | 0x00f5e9e8 | fVanityModeXBoxXMult | 0x40800000 (4.0) | 未実装 |
| 0x00ca37b0 | 0x00f5e9f4 | fVanityModeAutoDelay | 0x41f00000 (30.0) | 未実装 |
| 0x00ca3810 | 0x00f5ea00 | fVanityModeAutoXSpeed | 0x40e00000 (7.0) | 未実装 |

Notes:
- Exact exe spellings preserved byte-for-byte: `fAIAwareofPlayerTimer` (lowercase "of" as in exe).
- f-vs-i: only 1 i-prefixed row (0x00ca31b0, i32 100); other 24 are f-prefixed with f32-sensible bits.
- Destructor cleanup gate (first byte 'S'): all names begin 'i'/'f', never taken.
- Exclusions: 0x00ca74f0 (現代化層, outside range); rows ≥ 0x00ca3870 beyond slice. Rows stopped: NONE.

## Implementation

- Worktree verified on PC before coding: branch port/s2-w05, tree CLEAN, HEAD ac61b45b4f1a7074ab9c2c549b6c0b5236a12224 — exactly the brief's stated base (CA-5 final).
- Extended `crates/fo3_ui/src/setting_collection.rs` following slices 1–5 exactly: 25 new statics + `SIXTH_BLOCK_SETTINGS` array + 25 `initialize_setting_*` functions (address order, VAs in doc comments), reusing existing ensure/Register/Remove/exit-cleanup machinery — no collaborator changes. Header doc updated 125→150 settings (6 blocks). `crates/fo3_ui/src/lib.rs`: `SIXTH_BLOCK_SETTINGS` added to the `pub use setting_collection::{…}` list (only lib.rs change).
- Tests (established style): new `sixth_block_settings_carry_measured_names_and_value_bits` (per-object name/bits for all 25 + asserts: i32 100; f32 20.0 / 0.05 / 1000.0 / 0.25 / 0.3 / 600.0 / 7.0), new `register_inserts_each_sixth_block_setting_once_and_lookup_finds_it` (local collection, 25 → remove all → 0), and the global initializer test extended to all 150 initializers (count 150, cleanup → 0, lookup of SIXTH_BLOCK_SETTINGS[24] added).
- Staging: files SHA-256 verified on PC before copy-in (setting_collection.rs de440bf8…, lib.rs 2b02a929…). Committed blobs: setting_collection.rs 0ace73e79faf2d8c620904c1e3f39c1c2b7fce86, lib.rs 6e1e69a31aed23dd039b24c2ba6075ec23cde073. Commit-diff naming grep (FUN_/DAT_/Cls_/GlobalObjectO2): 0 matches in added lines. Worktree clean after commit.
- COMMIT: **800cc9dfcfc96cd9c4da1b0563b9c5b428c338e0** on port/s2-w05 (stacked on ac61b45; local only, NO push).
- VM VERIFICATION of 800cc9d (fresh git archive, tar SHA-256 a33627c54ebe799c781d72ee2c7879cd2e135c3a9a92a2290154a1d7f10e6b6b verified after transfer; extracted files identical to VM originals modulo CRLF; flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1): `cargo check -p fo3_ui` **PASS** — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–5. Scoped `cargo test -p fo3_ui setting_collection`: **17 passed, 0 failed** (33 filtered out; slice 5 had 15, +2 new tests).
- Rows implemented: **25** (0x00ca2f10–0x00ca3810, all 未実装 at candidate time). Rows stopped: none. Rows excluded: 0x00ca74f0 (現代化層, outside range), all rows ≥ 0x00ca3870 (beyond slice). Ledger rows NOT flipped by this lane (coordinator verification queue).
- Lane DONE 2026-12-05 ~07:50 JST.
