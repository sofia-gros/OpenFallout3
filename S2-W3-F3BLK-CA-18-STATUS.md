# S2-W3-F3BLK-CA-18 status — f3blk_00ca0000 frontier, eighteenth slice (ledger-S026)

- Lane start: 2026-12-05 09:05 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD verified a0f49dca787e2cd85b5af95f691ce54897c98104 (CA-17's commit) before coding, tree clean.
- Prior slices: CA-17 read. Slices 1–17 implemented 425 rows. Canon machinery reused UNCHANGED.
- Object VAs read from each initializer's push AND its atexit thunk, never stride. This slice: objects run 0x00f5f810 + 12·k continuously through 0x00f5f930, frontier continues at 0x00f5f93c. All verified individually from pushes/thunks.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches CA-17 record). Scripts/output in step2-scratch-f3blk-ca-18/exe_check18.py / exe_check18_out.txt.

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Candidates in VA order starting at 0x00caa140 from audit/chunks/ledger-S026.tsv, taking the next 25 open rows. Binary check this lane: all 25 initializers + frontier share ONE identical 28-instruction normalized signature (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching the initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. No row stopped; no forwarding thunk / non-Setting shape in span.

| VA | object | name | value bits | thunk | verdict |
|---|---|---|---|---|---|
| 0x00caa140 | 0x00f5f810 | fCombatFleeTargetAvoidCost | 0x40a00000 (5.0) | 0x00d8c5f0 | 関数がない未実装 |
| 0x00caa1a0 | 0x00f5f81c | fCombatFleeLastDoorRestrictTime | 0x41f00000 (30.0) | 0x00d8c600 | 関数がない未実装 |
| 0x00caa200 | 0x00f5f828 | fCombatFleeUseDoorRestrictTime | 0x41700000 (15.0) | 0x00d8c610 | 関数がない未実装 |
| 0x00caa260 | 0x00f5f834 | fCombatFleeInitialDoorRestrictChance | 0x3f400000 (0.75) | 0x00d8c620 | 関数がない未実装 |
| 0x00caa2c0 | 0x00f5f840 | fCombatFleeDoorTargetCheckDistance | 0x43000000 (128.0) | 0x00d8c630 | 関数がない未実装 |
| 0x00caa320 | 0x00f5f84c | fCombatSearchUpdateTime | 0x3f800000 (1.0) | 0x00d8c640 | 関数がない未実装 |
| 0x00caa380 | 0x00f5f858 | fCombatSearchAreaUpdateTime | 0x40a00000 (5.0) | 0x00d8c650 | 関数がない未実装 |
| 0x00caa3e0 | 0x00f5f864 | fCombatSearchSightRadius | 0x44c00000 (1536.0) | 0x00d8c660 | 関数がない未実装 |
| 0x00caa440 | 0x00f5f870 | fCombatSearchExteriorMinRadius | 0x44800000 (1024.0) | 0x00d8c670 | 関数がない未実装 |
| 0x00caa4a0 | 0x00f5f87c | fCombatSearchExteriorMediumRadius | 0x45000000 (2048.0) | 0x00d8c680 | 関数がない未実装 |
| 0x00caa500 | 0x00f5f888 | fCombatSearchExteriorMaxRadius | 0x45800000 (4096.0) | 0x00d8c690 | 関数がない未実装 |
| 0x00caa560 | 0x00f5f894 | fCombatSearchInteriorMinRadius | 0x44000000 (512.0) | 0x00d8c6a0 | 関数がない未実装 |
| 0x00caa5c0 | 0x00f5f8a0 | fCombatSearchInteriorMediumRadius | 0x44800000 (1024.0) | 0x00d8c6b0 | 関数がない未実装 |
| 0x00caa620 | 0x00f5f8ac | fCombatSearchInteriorMaxRadius | 0x45000000 (2048.0) | 0x00d8c6c0 | 関数がない未実装 |
| 0x00caa680 | 0x00f5f8b8 | fCombatSearchBufferDistance | 0x43800000 (256.0) | 0x00d8c6d0 | 関数がない未実装 |
| 0x00caa6e0 | 0x00f5f8c4 | fCombatSearchLocationRemoveDistance | 0x43800000 (256.0) | 0x00d8c6e0 | 関数がない未実装 |
| 0x00caa740 | 0x00f5f8d0 | iCombatSearchMaxSearchDoorFailure | 0x00000005 (i32 5) | 0x00d8c6f0 | 関数がない未実装 |
| 0x00caa7a0 | 0x00f5f8dc | fCombatSearchLookTime | 0x3f800000 (1.0) | 0x00d8c700 | 関数がない未実装 |
| 0x00caa800 | 0x00f5f8e8 | fCombatSearchCheckDestinationMaxDistance | 0x44000000 (512.0) | 0x00d8c710 | 関数がない未実装 |
| 0x00caa860 | 0x00f5f8f4 | fCombatSearchCheckDestinationMidDistance | 0x43c00000 (384.0) | 0x00d8c720 | 関数がない未実装 |
| 0x00caa8c0 | 0x00f5f900 | fCombatSearchCheckDestinationMinDistance | 0x43800000 (256.0) | 0x00d8c730 | 関数がない未実装 |
| 0x00caa920 | 0x00f5f90c | fCombatSearchCheckDestinationTime | 0x3f800000 (1.0) | 0x00d8c740 | 関数がない未実装 |
| 0x00caa980 | 0x00f5f918 | fCombatSearchCheckInvestigateMaxDistance | 0x44000000 (512.0) | 0x00d8c750 | 関数がない未実装 |
| 0x00caa9e0 | 0x00f5f924 | fCombatSearchCheckInvestigateTime | 0x3f800000 (1.0) | 0x00d8c760 | 関数がない未実装 |
| 0x00caaa40 | 0x00f5f930 | fCombatSearchCheckInvestigateInitialTime | 0x40000000 (2.0) | 0x00d8c770 | 関数がない未実装 |

Notes:
- f-vs-i: 24 f-prefixed rows + ONE i-prefixed row (iCombatSearchMaxSearchDoorFailure i32 5). No negative values.
- Canon spelling preserved verbatim from .rdata (all names read byte-exact from the exe this lane).
- Rows stopped: NONE.
- Next frontier row (verified in exe this lane, NOT implemented): 0x00caaaa0 fCombatSearchCheckDoorDistance, object 0x00f5f93c, bits 0x44c00000 (1536.0), thunk 0x00d8c780.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **9314e4db75b5eb19f7d604a0e63a6b074cf48170** on port/s2-w05, stacked on a0f49dc. Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 294 insertions, 5 deletions). Implemented rows: the 25 listed above (0x00caa140–0x00caaa40 in VA order). Post-commit tree verified clean, HEAD = 9314e4d.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: EIGHTEENTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 425→450 / 17→18 blocks; lib.rs exports EIGHTEENTH_BLOCK_SETTINGS. Unit tests in the established style: eighteenth_block_settings_carry_measured_names_and_value_bits (f32 reads 5.0/30.0/15.0/0.75/128.0/1.0/1536.0/1024.0/2048.0/4096.0/512.0/256.0/384.0/2.0; i32 read iCombatSearchMaxSearchDoorFailure = 5) and register_inserts_each_eighteenth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 450 with eighteenth-block lookup.
- No decompiler identifiers in new code/comments (whole-file grep over the new setting_collection.rs: ZERO hits).
- Transferred-file SHA-256 verified on PC before commit (setting_collection.rs eee8baa3…, lib.rs e72a4d71… — both matched the VM-side hashes).
- Pre-commit PC process check: NO cargo.exe/rustc.exe processes running at all — nothing against w05, commit proceeded. HEAD still a0f49dc with only the 2 intended files modified immediately before committing.
- VM VERIFICATION (before transfer, per brief): tree = CA-17's verified archive tree with the 2 new files overlaid (hash-verified), flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite `cargo test -p fo3_ui` **PASS — 77 passed, 0 failed** (74 unit tests incl. the 2 new eighteenth-block tests and the 450-count aggregate test, + 1 golden_formulas + 2 golden_real_data + 0 doc-tests; baseline at a0f49dc was 75/0, +2 as expected). `cargo check -p fo3_ui` PASS — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–17.
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00caaaa0 (fCombatSearchCheckDoorDistance, object 0x00f5f93c, bits 0x44c00000 f32 1536.0, thunk 0x00d8c780 — exe-verified this lane, NOT implemented).
- Rows stopped: NONE. All 25 candidate rows implemented.
- Lane DONE 2026-12-05 ~09:20 JST.
