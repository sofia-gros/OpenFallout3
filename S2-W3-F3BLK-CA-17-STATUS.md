# S2-W3-F3BLK-CA-17 status — f3blk_00ca0000 frontier, seventeenth slice (ledger-S026)

- Lane start: 2026-12-05 08:59 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD verified 70633b2d72a3dbca62cfcee366f3936c28c4be87 (CA-16's commit) before coding, tree clean.
- Prior slices: CA-16 read. Slices 1–16 implemented 400 rows. Canon machinery reused UNCHANGED.
- Object VAs read from each initializer's push AND its atexit thunk, never stride. This slice: objects run 0x00f5f6e4 + 12·k continuously through 0x00f5f804, frontier continues at 0x00f5f810. All verified individually from pushes/thunks.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches CA-16 record). Scripts/output in step2-scratch-f3blk-ca-17/exe_check17.py / exe_check17_out.txt.

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Candidates in VA order starting at 0x00ca97e0 from audit/chunks/ledger-S026.tsv, taking the next 25 open rows. Binary check this lane: all 25 initializers + frontier share ONE identical 28-instruction normalized signature (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching the initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. No row stopped; no forwarding thunk / non-Setting shape in span.

| VA | object | name | value bits | thunk | verdict |
|---|---|---|---|---|---|
| 0x00ca97e0 | 0x00f5f6e4 | fCombatFollowRadiusBase | 0x44000000 (512.0) | 0x00d8c460 | 関数がない未実装 |
| 0x00ca9840 | 0x00f5f6f0 | fCombatTeammateFollowRadiusMult | 0x40400000 (3.0) | 0x00d8c470 | 関数がない未実装 |
| 0x00ca98a0 | 0x00f5f6fc | fCombatTeammateFollowRadiusMin | 0x44000000 (512.0) | 0x00d8c480 | 関数がない未実装 |
| 0x00ca9900 | 0x00f5f708 | fCombatTeammateFollowRadiusBase | 0x44000000 (512.0) | 0x00d8c490 | 関数がない未実装 |
| 0x00ca9960 | 0x00f5f714 | fCombatGuardRadiusMult | 0x3fc00000 (1.5) | 0x00d8c4a0 | 関数がない未実装 |
| 0x00ca99c0 | 0x00f5f720 | fCombatGuardRadiusMin | 0x43c00000 (384.0) | 0x00d8c4b0 | 関数がない未実装 |
| 0x00ca9a20 | 0x00f5f72c | fCombatLocationTargetRadiusMin | 0x41200000 (10.0) | 0x00d8c4c0 | 関数がない未実装 |
| 0x00ca9a80 | 0x00f5f738 | fCombatGuardFollowBufferDistance | 0x43c00000 (384.0) | 0x00d8c4d0 | 関数がない未実装 |
| 0x00ca9ae0 | 0x00f5f744 | fCombatItemRestoreTimer | 0x41f00000 (30.0) | 0x00d8c4e0 | 関数がない未実装 |
| 0x00ca9b40 | 0x00f5f750 | fCombatItemBuffTimer | 0x42340000 (45.0) | 0x00d8c4f0 | 関数がない未実装 |
| 0x00ca9ba0 | 0x00f5f75c | fCombatInventoryUpdateTimer | 0x40a00000 (5.0) | 0x00d8c500 | 関数がない未実装 |
| 0x00ca9c00 | 0x00f5f768 | fCombatFiringArcStationaryTurnMult | 0x3f400000 (0.75) | 0x00d8c510 | 関数がない未実装 |
| 0x00ca9c60 | 0x00f5f774 | fCombatRadiusMinMult | 0x3f666666 (0.9) | 0x00d8c520 | 関数がない未実装 |
| 0x00ca9cc0 | 0x00f5f780 | fCombatMoveToActorBufferDistance | 0x42800000 (64.0) | 0x00d8c530 | 関数がない未実装 |
| 0x00ca9d20 | 0x00f5f78c | fCombatHideFailedTargetDistance | 0x43c00000 (384.0) | 0x00d8c540 | 関数がない未実装 |
| 0x00ca9d80 | 0x00f5f798 | fCombatFleeWaitTime | 0x42700000 (60.0) | 0x00d8c550 | 関数がない未実装 |
| 0x00ca9de0 | 0x00f5f7a4 | fCombatFleeMinAllyDistance | 0x44c00000 (1536.0) | 0x00d8c560 | 関数がない未実装 |
| 0x00ca9e40 | 0x00f5f7b0 | fCombatFleeMaxAllyDistance | 0x45800000 (4096.0) | 0x00d8c570 | 関数がない未実装 |
| 0x00ca9ea0 | 0x00f5f7bc | fCombatFleeMaxDoorDistance | 0x44800000 (1024.0) | 0x00d8c580 | 関数がない未実装 |
| 0x00ca9f00 | 0x00f5f7c8 | fCombatFleeMinCoverDistance | 0x44c00000 (1536.0) | 0x00d8c590 | 関数がない未実装 |
| 0x00ca9f60 | 0x00f5f7d4 | fCombatFleeMaxCoverDistance | 0x45400000 (3072.0) | 0x00d8c5a0 | 関数がない未実装 |
| 0x00ca9fc0 | 0x00f5f7e0 | fCombatFleeNormalDistance | 0x45000000 (2048.0) | 0x00d8c5b0 | 関数がない未実装 |
| 0x00caa020 | 0x00f5f7ec | fCombatFleeBoostConfidenceTargetRadius | 0x44000000 (512.0) | 0x00d8c5c0 | 関数がない未実装 |
| 0x00caa080 | 0x00f5f7f8 | fCombatFleeTargetAvoidRadius | 0x45000000 (2048.0) | 0x00d8c5d0 | 関数がない未実装 |
| 0x00caa0e0 | 0x00f5f804 | fCombatFleeTargetGatherRadius | 0x45400000 (3072.0) | 0x00d8c5e0 | 関数がない未実装 |

Notes:
- All 25 rows are f-prefixed float settings; no i-prefixed rows, no negative values.
- Canon spelling preserved verbatim from .rdata (all names read byte-exact from the exe this lane).
- Rows stopped: NONE.
- Next frontier row (verified in exe this lane, NOT implemented): 0x00caa140 fCombatFleeTargetAvoidCost, object 0x00f5f810, bits 0x40a00000 (5.0), thunk 0x00d8c5f0.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **a0f49dca787e2cd85b5af95f691ce54897c98104** on port/s2-w05, stacked on 70633b2. Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 292 insertions, 5 deletions). Implemented rows: the 25 listed above (0x00ca97e0–0x00caa0e0 in VA order). Post-commit tree verified clean, HEAD = a0f49dc.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: SEVENTEENTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 400→425 / 16→17 blocks; lib.rs exports SEVENTEENTH_BLOCK_SETTINGS. Unit tests in the established style: seventeenth_block_settings_carry_measured_names_and_value_bits (f32 reads 512.0/3.0/1.5/384.0/10.0/30.0/45.0/5.0/0.75/0.9/64.0/60.0/1536.0/4096.0/1024.0/3072.0/2048.0) and register_inserts_each_seventeenth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 425 with seventeenth-block lookup.
- No decompiler identifiers in new code/comments (whole-file grep over the new setting_collection.rs: ZERO hits).
- Transferred-file SHA-256 verified on PC before commit (setting_collection.rs 86cb38b9…, lib.rs c3d6dce4… — both matched the VM-side hashes).
- Pre-commit PC process check: NO cargo.exe/rustc.exe processes running at all — nothing against w05, commit proceeded. HEAD still 70633b2 with only the 2 intended files modified immediately before committing.
- VM VERIFICATION (before transfer, per brief): tree = CA-16's verified archive tree with the 2 new files overlaid (hash-verified), flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite `cargo test -p fo3_ui` **PASS — 75 passed, 0 failed** (72 unit tests incl. the 2 new seventeenth-block tests and the 425-count aggregate test, + 1 golden_formulas + 2 golden_real_data + 0 doc-tests; baseline at 70633b2 was 73/0, +2 as expected). `cargo check -p fo3_ui` PASS — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–16.
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00caa140 (fCombatFleeTargetAvoidCost, object 0x00f5f810, bits 0x40a00000 f32 5.0, thunk 0x00d8c5f0 — exe-verified this lane, NOT implemented).
- Rows stopped: NONE. All 25 candidate rows implemented.
- Lane DONE 2026-12-05 ~09:25 JST.
