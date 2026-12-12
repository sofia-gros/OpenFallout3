# S2-W3-F3BLK-CA-3 status — f3blk_00ca0000 frontier, third slice (ledger-S026)

- Lane start: 2026-12-05 07:09 JST. Worktree: PC A:\Project\openfo3-s2-w05.
- Worktree verification (PC, git): branch `port/s2-w05`, tree CLEAN, HEAD `483afe16ef205c14dbc8476ece04212be5c89315` — exactly the brief's stated base (slice 2's final commit). Proceeding on it.
- Prior slices read: CA-1, CA-2, RA-1, RA-2 statuses. Slices 1–2 implemented 50 rows (0x00ca0030–0x00ca1290); slice 1 flipped 合格, slice 2 RA-PASS awaiting batch. Canon machinery reused UNCHANGED: 12-byte Setting (vtable 0x00db3a94, value-bits union, name pointer), ensure singleton (401 buckets), Register via collection vtable +4, pointer-identity keying, verbatim duplicate log, atexit destructor thunks.
- EVIDENCE BASIS: **REAL-EXE VAs — binary arbitrates.** All reads from VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (capstone + .data/.rdata reads; script/output in step2-scratch-f3blk-ca-3/exe_check3.py / exe_check3_out.txt).

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Next 25 rows in address order starting at 0x00ca12f0, from audit/chunks/ledger-S026.tsv. ALL 25 verdicts are 未実装 (関数がない未実装); none 合格, none 現代化層 (only 現代化層 row 0x00ca74f0 is far outside this range). Binary pattern check this lane: all 25 initializers are the identical 28-instruction shape (SEH prologue; call 0x00403080 ensure; Register via collection vtable +4 with the row's object pushed; push thunk; call atexit import 0x00c00d1f) — 25/25; all 25 atexit thunks = `mov ecx, <object>; jmp 0x00403170` — 25/25; all 25 objects carry vtable 0x00db3a94 — 25/25. No row stopped; no pattern change. Object data from exe .data, names from exe .rdata:

| VA | object | name | value bits | verdict |
|---|---|---|---|---|
| 0x00ca12f0 | 0x00f5e55c | iFriendHitNonCombatAllowed | 0x00000000 (i32 0) | 未実装 |
| 0x00ca1350 | 0x00f5e568 | iAllyHitCombatAllowed | 0x000003e8 (i32 1000) | 未実装 |
| 0x00ca13b0 | 0x00f5e574 | iAllyHitNonCombatAllowed | 0x00000003 (i32 3) | 未実装 |
| 0x00ca1410 | 0x00f5e580 | fAIAcquireObjectDistance | 0x457a0000 (f32 4000.0) | 未実装 |
| 0x00ca1470 | 0x00f5e58c | fAIFindBedChairsDistance | 0x45fa0000 (f32 8000.0) | 未実装 |
| 0x00ca14d0 | 0x00f5e598 | fAISocialRadiusToTriggerConversation | 0x44fa0000 (f32 2000.0) | 未実装 |
| 0x00ca1530 | 0x00f5e5a4 | fAISocialRadiusToTriggerConversationInterior | 0x43fa0000 (f32 500.0) | 未実装 |
| 0x00ca1590 | 0x00f5e5b0 | fAISocialchanceForConversation | 0x42700000 (f32 60.0) | 未実装 |
| 0x00ca15f0 | 0x00f5e5bc | fAISocialchanceForConversationInterior | 0x41c80000 (f32 25.0) | 未実装 |
| 0x00ca1650 | 0x00f5e5c8 | fAISocialTimerForConversationsMax | 0x41f00000 (f32 30.0) | 未実装 |
| 0x00ca16b0 | 0x00f5e5d4 | fAISocialTimerForConversationsMin | 0x40a00000 (f32 5.0) | 未実装 |
| 0x00ca1710 | 0x00f5e5e0 | fAIFurnitureDestinationRadius | 0x40a00000 (f32 5.0) | 未実装 |
| 0x00ca1770 | 0x00f5e5ec | fAIRadiusToRunDetectionExterior | 0x44fa0000 (f32 2000.0) | 未実装 |
| 0x00ca17d0 | 0x00f5e5f8 | fAIRadiusToRunDetectionInterior | 0x44480000 (f32 800.0) | 未実装 |
| 0x00ca1830 | 0x00f5e604 | fAISpectatorCommentTimer | 0x41a00000 (f32 20.0) | 未実装 |
| 0x00ca1890 | 0x00f5e610 | fAISpectatorRememberThreatTimer | 0x41a00000 (f32 20.0) | 未実装 |
| 0x00ca18f0 | 0x00f5e61c | fDetectionCommentTimer | 0x41a00000 (f32 20.0) | 未実装 |
| 0x00ca1950 | 0x00f5e628 | fDistancetoPlayerforConversations | 0x453b8000 (f32 3000.0) | 未実装 |
| 0x00ca19b0 | 0x00f5e634 | iDistancetoAttackedTarget | 0x00000180 (i32 384) | 未実装 |
| 0x00ca1a10 | 0x00f5e640 | fIdleChatterCommentTimer | 0x40a00000 (f32 5.0) | 未実装 |
| 0x00ca1a70 | 0x00f5e64c | fIdleChatterCommentTimerMax | 0x41f00000 (f32 30.0) | 未実装 |
| 0x00ca1ad0 | 0x00f5e658 | fDistanceProjectileExplosionDetection | 0x43c80000 (f32 400.0) | 未実装 |
| 0x00ca1b30 | 0x00f5e664 | fSneakCombatMod | 0xbecccccd (f32 -0.4) | 未実装 |
| 0x00ca1b90 | 0x00f5e670 | fSneakAmbushTargetMod | 0x40200000 (f32 2.5) | 未実装 |
| 0x00ca1bf0 | 0x00f5e67c | fSneakAmbushNonTargetMod | 0xbe800000 (f32 -0.25) | 未実装 |

Notes:
- Exact name casing copied from exe .rdata, including the lowercase quirks: `fAISocialchanceForConversation` / `...Interior` (lowercase 'c' in "chance"), `fDistancetoPlayerforConversations` (lowercase 'f' in "for"), `iDistancetoAttackedTarget`.
- f-vs-i interpretation follows the name prefix, consistent with slices 1–2: i-prefixed rows (4: 0x00ca12f0, 0x00ca1350, 0x00ca13b0, 0x00ca19b0) carry small-integer bits; f-prefixed rows (21) carry f32-sensible bits (verified by decoding each).
- Destructor name-cleanup gate (first name byte == 0x53 'S'): all 25 names begin 'i' (0x69) or 'f' (0x66), so the cleanup branch is never taken for this slice either.
- Exclusions: 0x00ca74f0 (現代化層) — outside range. Rows ≥ 0x00ca1c50 — beyond this slice.
- Rows stopped for pattern change: NONE.

## Implementation

- Extended `crates/fo3_ui/src/setting_collection.rs` following slices 1–2 exactly: 25 new statics + `THIRD_BLOCK_SETTINGS` array + 25 `initialize_setting_*` functions (address order, VAs in doc comments), all reusing the existing ensure/Register/Remove/exit-cleanup machinery — no collaborator changes. Header doc updated 50→75 settings (3 blocks). `crates/fo3_ui/src/lib.rs`: `THIRD_BLOCK_SETTINGS` added to the `pub use setting_collection::{…}` list (only lib.rs change).
- Tests (established style): new `third_block_settings_carry_measured_names_and_value_bits` (per-object name/bits for all 25 + int/float asserts: i32 0 / 1000 / 3 / 384; f32 4000.0 / 8000.0 / 500.0 / -0.4 / 2.5 / -0.25), new `register_inserts_each_third_block_setting_once_and_lookup_finds_it` (local collection, 25 → remove all → 0), and the global initializer test extended to all 75 initializers (count 75, cleanup → 0, lookup of THIRD_BLOCK_SETTINGS[24] added).
- Staging: files SHA-256 verified on PC before copy-in (setting_collection.rs 2627bd53…, lib.rs f3654500…). Committed blobs = VM originals' git blob hashes (setting_collection.rs 182c559927074da463fda9a563ea9ea9dd73318b, lib.rs afc2e3ee07a0b602fa576c9a217d8986dc33de7b). Naming grep (FUN_/DAT_/Cls_/GlobalObjectO2) on the new module: 0 matches; the only lib.rs change is the pub-use line.
- COMMIT: **b4992d7c707afe3a2df775b4d06988ee29d3dc3a** on port/s2-w05 (stacked on 483afe1; local only, NO push). Worktree clean after commit.
- VM VERIFICATION of b4992d7 (fresh git archive, tar SHA-256 7be9872ad45884e93ef8e9c3c762875457b685a221fbfa1840155ff3fe0d3f05 verified after transfer; extracted files identical to VM originals modulo CRLF; flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1): `cargo check -p fo3_ui` **PASS** — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–2. Scoped `cargo test -p fo3_ui setting_collection`: **11 passed, 0 failed** (33 filtered out; slices 1–2 had 9, +2 new tests).
- Rows implemented: **25** (0x00ca12f0–0x00ca1bf0, all 未実装 at candidate time). Rows stopped: none. Rows excluded: 0x00ca74f0 (現代化層, outside range), all rows ≥ 0x00ca1c50 (beyond slice). Ledger rows NOT flipped by this lane (coordinator verification queue).
- Lane DONE 2026-12-05 ~07:22 JST.
