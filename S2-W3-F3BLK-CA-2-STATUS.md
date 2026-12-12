# S2-W3-F3BLK-CA-2 status — f3blk_00ca0000 frontier, second slice (ledger-S026)

- Lane start: 2026-12-05 06:59 JST. Worktree: PC A:\Project\openfo3-s2-w05.
- Worktree verification (PC, git): branch `port/s2-w05`, tree CLEAN, HEAD `b039100244fd9b4ff8fefc31e1a66885c9db55b1` — exactly the brief's stated base (slice 1's final commit). Proceeding on it.
- Prior slice read: S2-W3-F3BLK-CA-1-STATUS.md + S2-RA-F3BLK-CA-1-STATUS.md. Slice 1 implemented rows 0x00ca0030–0x00ca0930 (25 rows) as crates/fo3_ui/src/setting_collection.rs; all 25 flipped 合格 (BATCH-50). Canon model binary-verified there and reused unchanged here: 12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer); ensure singleton (bucket count 401); Register via collection vtable +4 (0x00402ef0); pointer-identity keying (hash = ptr % 401, equality = pointer equality); duplicate log string verbatim; atexit destructor thunk chain (thunk = mov ecx, object; jmp 0x00403170).
- EVIDENCE BASIS: **REAL-EXE VAs — binary arbitrates.** All reads below are from the VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (capstone disassembly + .data/.rdata reads; script + output in step2-scratch-f3blk-ca-2/exe_check2.py / exe_check2_out.txt).

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Next 25 rows in address order starting at 0x00ca0990, from audit/chunks/ledger-S026.tsv. ALL 25 verdicts are 未実装 （関数がない未実装）; none 合格， none 現代化層 (the only 現代化層 row, 0x00ca74f0, is far outside this range). Binary pattern check this lane: all 25 initializers are the identical 28-instruction shape (SEH prologue; call 0x00403080 ensure; mov ecx,[0x010701a8]; vtable+4 Register with the row's object pushed; push thunk; call atexit import 0x00c00d1f) — 25/25; all 25 atexit thunks = `mov ecx, <object>; jmp 0x00403170` — 25/25; all 25 objects carry vtable 0x00db3a94 — 25/25. No row stopped; no pattern change encountered. Object data read from exe .data, name strings from exe .rdata:

| VA | object | name | value bits | verdict |
|---|---|---|---|---|
| 0x00ca0990 | 0x00f5e430 | fDispTargetFactionRankMult | 0x3f000000 (f32 0.5) | 未実装 |
| 0x00ca09f0 | 0x00f5e43c | fDispTargetWeaponBase | 0xc1200000 (f32 -10.0) | 未実装 |
| 0x00ca0a50 | 0x00f5e448 | fDispTargetDiseaseBase | 0x00000000 (0.0) | 未実装 |
| 0x00ca0ab0 | 0x00f5e454 | fDispTargetCharOffset | 0x40a00000 (5.0) | 未実装 |
| 0x00ca0b10 | 0x00f5e460 | fFightDispBase | 0x42480000 (50.0) | 未実装 |
| 0x00ca0b70 | 0x00f5e46c | fFightDispMult | 0xbf800000 (-1.0) | 未実装 |
| 0x00ca0bd0 | 0x00f5e478 | fFightAggrBase | 0xc2a00000 (-80.0) | 未実装 |
| 0x00ca0c30 | 0x00f5e484 | fFightAggrMult | 0x3f800000 (1.0) | 未実装 |
| 0x00ca0c90 | 0x00f5e490 | fFightDistanceBase | 0x3f800000 (1.0) | 未実装 |
| 0x00ca0cf0 | 0x00f5e49c | fFightDistanceMult | 0xbba3d70a (f32 -0.005) | 未実装 |
| 0x00ca0d50 | 0x00f5e4a8 | fFightFriendDispBase | 0xc2480000 (-50.0) | 未実装 |
| 0x00ca0db0 | 0x00f5e4b4 | fFightFriendDispMult | 0x3f800000 (1.0) | 未実装 |
| 0x00ca0e10 | 0x00f5e4c0 | fFightAbleToDetectTimer | 0x40400000 (3.0) | 未実装 |
| 0x00ca0e70 | 0x00f5e4cc | iAIFriendlyHitMinDisposition | 0x0000000f (i32 15) | 未実装 |
| 0x00ca0ed0 | 0x00f5e4d8 | fSearchPackageTimer | 0x41200000 (10.0) | 未実装 |
| 0x00ca0f30 | 0x00f5e4e4 | fSearchPackageDistanceToTarget | 0x43af0000 (350.0) | 未実装 |
| 0x00ca0f90 | 0x00f5e4f0 | fAiAcquireStealBase | 0x00000000 (0.0) | 未実装 |
| 0x00ca0ff0 | 0x00f5e4fc | fAiAcquireStealMult | 0xbf800000 (-1.0) | 未実装 |
| 0x00ca1050 | 0x00f5e508 | fAiAcquirePickBase | 0x00000000 (0.0) | 未実装 |
| 0x00ca10b0 | 0x00f5e514 | fAiAcquirePickMult | 0xbf800000 (-1.0) | 未実装 |
| 0x00ca1110 | 0x00f5e520 | fAiAcquireKillBase | 0x42480000 (50.0) | 未実装 |
| 0x00ca1170 | 0x00f5e52c | fAiAcquireKillMult | 0xbf800000 (-1.0) | 未実装 |
| 0x00ca11d0 | 0x00f5e538 | fFriendHitTimer | 0x41200000 (10.0) | 未実装 |
| 0x00ca1230 | 0x00f5e544 | fFriendMinimumLastHitTime | 0x3f000000 (0.5) | 未実装 |
| 0x00ca1290 | 0x00f5e550 | iFriendHitCombatAllowed | 0x00000003 (i32 3) | 未実装 |

Notes:
- Destructor name-cleanup gate (first name byte == 0x53 'S', per slice 1 RA): all 25 new names begin 'f' (0x66) or 'i' (0x69), so the cleanup branch is binary-proven never taken for this slice either; no element lost.
- Exclusions: 0x00ca74f0 （現代化層） — outside range, excluded as in slice 1. Rows ≥ 0x00ca12f0 — beyond this slice.
- Rows stopped for pattern change: NONE.

## Implementation

- Extended `crates/fo3_ui/src/setting_collection.rs` following slice 1's pattern exactly: 25 new statics + `SECOND_BLOCK_SETTINGS` array + 25 `initialize_setting_*` functions (address order, VAs in doc comments), all reusing the existing ensure/Register/Remove/exit-cleanup machinery — no collaborator changes. `crates/fo3_ui/src/lib.rs`: `SECOND_BLOCK_SETTINGS` added to the `pub use setting_collection::{…}` list (only lib.rs change).
- Tests (slice-1 style): new `second_block_settings_carry_measured_names_and_value_bits` (per-object name/bits for all 25 + int/float reading asserts: i32 15 / 3; f32 0.5 / -10.0 / -80.0 / -0.005 / 350.0), new `register_inserts_each_second_block_setting_once_and_lookup_finds_it` (local collection, 25 → remove all → 0), and the existing global initializer test extended to all 50 initializers (count 50, cleanup → 0). Identity-keying behaviour unchanged and already covered by slice 1's test.
- Fix round 1: my human-readable float annotation for fFightDistanceMult bits 0xbba3d70a was wrong in the first test draft (-0.001 → correct value **-0.005**; the exe-read bits were always correct). Test assertion + this file's table corrected; commit amended (local only).
- Staging: files SHA-256 verified on PC before copy-in (setting_collection.rs final a4eb7ae9…, lib.rs 40c277b5…). Committed blobs = VM originals' git blob hashes (setting_collection.rs aefb8f1366963c7d6d80083dc34c158cdade7fb8, lib.rs 7841a371ad7621cd88d6d98308c71b20ae9f24e2). Final diff naming grep (FUN_/DAT_/Cls_/GlobalObjectO2 over the whole commit diff): 0 matches. Worktree clean after commit.
- COMMIT: **483afe16ef205c14dbc8476ece04212be5c89315** on port/s2-w05 (stacked on b039100; amended once from 5e4e557 for the float-annotation fix; local only, NO push).
- VM VERIFICATION of 483afe1 (fresh git archive, tar SHA-256 8ca9c42e6ab3f89255e8c8fa555d9c895474666d07b8d1b41fb2966e0551693c verified after transfer; extracted files identical to VM originals modulo CRLF; flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1): `cargo check -p fo3_ui` **PASS** — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slice 1. Scoped `cargo test -p fo3_ui setting_collection`: **9 passed, 0 failed** (33 filtered out).
- Rows implemented: **25** (0x00ca0990–0x00ca1290, all 未実装 at candidate time). Rows stopped: none. Rows excluded: 0x00ca74f0 （現代化層， outside range), all rows ≥ 0x00ca12f0 (beyond slice). Ledger rows NOT flipped by this lane (coordinator verification queue).
- Lane DONE 2026-12-05 ~07:15 JST.
