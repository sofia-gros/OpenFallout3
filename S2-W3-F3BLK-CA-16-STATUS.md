# S2-W3-F3BLK-CA-16 status — f3blk_00ca0000 frontier, sixteenth slice (ledger-S026)

- Lane start: 2026-12-05 08:52 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD verified 302cfb84e3370a5972de31bc84341bac273ddb55 (CA-15's commit) before coding, tree clean.
- Prior slices: CA-15 read. Slices 1–15 implemented 375 rows. Canon machinery reused UNCHANGED: 12-byte Setting (vtable 0x00db3a94, value-bits union, name pointer), ensure singleton (401 buckets), Register via vtable +4, pointer-identity keying, verbatim duplicate log, atexit destructor thunks.
- Object VAs read from each initializer's push AND its atexit thunk, never stride. This slice: NO stride interruption — objects run 0x00f5f5b8 + 12·k continuously through 0x00f5f6d8, frontier continues at 0x00f5f6e4. All verified individually from pushes/thunks.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches CA-15 record). Scripts/output in step2-scratch-f3blk-ca-16/exe_check16.py / exe_check16_out.txt.

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Candidates in VA order starting at 0x00ca8e80 from audit/chunks/ledger-S026.tsv, taking the next 25 open rows. Binary check this lane: all 25 initializers + frontier share ONE identical 28-instruction normalized signature (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching the initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. No row stopped; no forwarding thunk / non-Setting shape in span.

| VA | object | name | value bits | thunk | verdict |
|---|---|---|---|---|---|
| 0x00ca8e80 | 0x00f5f5b8 | fAutomaticWeaponBurstCooldownTime | 0x3f800000 (1.0) | 0x00d8c2d0 | 関数がない未実装 |
| 0x00ca8ee0 | 0x00f5f5c4 | fCombatAbsoluteMaxRangeMult | 0x3fc00000 (1.5) | 0x00d8c2e0 | 関数がない未実装 |
| 0x00ca8f40 | 0x00f5f5d0 | fCombatCurrentWeaponAbsoluteMaxRangeMult | 0x3fc00000 (1.5) | 0x00d8c2f0 | 関数がない未実装 |
| 0x00ca8fa0 | 0x00f5f5dc | fCombatProjectileMaxRangeOptimalMult | 0x3f59999a (0.85) | 0x00d8c300 | 関数がない未実装 |
| 0x00ca9000 | 0x00f5f5e8 | fCombatCoverMaxRangeMult | 0x3fc00000 (1.5) | 0x00d8c310 | 関数がない未実装 |
| 0x00ca9060 | 0x00f5f5f4 | fCombatMissileStickDepth | 0x41200000 (10.0) | 0x00d8c320 | 関数がない未実装 |
| 0x00ca90c0 | 0x00f5f600 | fCombatMissileImpaleDepth | 0x41400000 (12.0) | 0x00d8c330 | 関数がない未実装 |
| 0x00ca9120 | 0x00f5f60c | fCombatPathingLookAheadDelta | 0x3f000000 (0.5) | 0x00d8c340 | 関数がない未実装 |
| 0x00ca9180 | 0x00f5f618 | fCoveredAdvanceMinAdvanceDistanceMin | 0x43800000 (256.0) | 0x00d8c350 | 関数がない未実装 |
| 0x00ca91e0 | 0x00f5f624 | fCoveredAdvanceMinAdvanceDistanceMax | 0x44000000 (512.0) | 0x00d8c360 | 関数がない未実装 |
| 0x00ca9240 | 0x00f5f630 | fCombatGroupFleeingTargetLostRemoveTime | 0x41f00000 (30.0) | 0x00d8c370 | 関数がない未実装 |
| 0x00ca92a0 | 0x00f5f63c | fCombatGroupFleeingTargetLostRemoveDistanceTime | 0x41700000 (15.0) | 0x00d8c380 | 関数がない未実装 |
| 0x00ca9300 | 0x00f5f648 | fCombatGroupFleeingTargetLostRemoveDistance | 0x45400000 (3072.0) | 0x00d8c390 | 関数がない未実装 |
| 0x00ca9360 | 0x00f5f654 | fCombatTargetLostRemoveTime | 0x41f00000 (30.0) | 0x00d8c3a0 | 関数がない未実装 |
| 0x00ca93c0 | 0x00f5f660 | fCombatTargetLostRemoveDistanceTime | 0x42700000 (60.0) | 0x00d8c3b0 | 関数がない未実装 |
| 0x00ca9420 | 0x00f5f66c | fCombatTargetLostRemoveDistance | 0x45800000 (4096.0) | 0x00d8c3c0 | 関数がない未実装 |
| 0x00ca9480 | 0x00f5f678 | iCombatTargetLostRemoveSearchCount | 0x00000002 (i32 2) | 0x00d8c3d0 | 関数がない未実装 |
| 0x00ca94e0 | 0x00f5f684 | fCombatSearchTargetHiddenRemoveTime | 0x41200000 (10.0) | 0x00d8c3e0 | 関数がない未実装 |
| 0x00ca9540 | 0x00f5f690 | fCombatSearchTargetHiddenMaxTime | 0x41a00000 (20.0) | 0x00d8c3f0 | 関数がない未実装 |
| 0x00ca95a0 | 0x00f5f69c | fCombatLOSBufferTime | 0x40a00000 (5.0) | 0x00d8c400 | 関数がない未実装 |
| 0x00ca9600 | 0x00f5f6a8 | fCombatDetectionBufferTime | 0x41200000 (10.0) | 0x00d8c410 | 関数がない未実装 |
| 0x00ca9660 | 0x00f5f6b4 | fCombatDetectionLostTime | 0x41700000 (15.0) | 0x00d8c420 | 関数がない未実装 |
| 0x00ca96c0 | 0x00f5f6c0 | fCombatFollowSneakFollowRadius | 0x44000000 (512.0) | 0x00d8c430 | 関数がない未実装 |
| 0x00ca9720 | 0x00f5f6cc | fCombatFollowRadiusMult | 0x40400000 (3.0) | 0x00d8c440 | 関数がない未実装 |
| 0x00ca9780 | 0x00f5f6d8 | fCombatFollowRadiusMin | 0x44000000 (512.0) | 0x00d8c450 | 関数がない未実装 |

Notes:
- f-vs-i: 24 f-prefixed rows + ONE i-prefixed row (iCombatTargetLostRemoveSearchCount i32 2). No negative values.
- Canon spelling preserved verbatim from .rdata (all names read byte-exact from the exe this lane).
- Rows stopped: NONE.
- Next frontier row (verified in exe this lane, NOT implemented): 0x00ca97e0 fCombatFollowRadiusBase, object 0x00f5f6e4, bits 0x44000000 (512.0), thunk 0x00d8c460.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **70633b2d72a3dbca62cfcee366f3936c28c4be87** on port/s2-w05, stacked on 302cfb8. Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 293 insertions, 5 deletions). Implemented rows: the 25 listed in the candidate table above (0x00ca8e80–0x00ca9780 in VA order). Post-commit tree verified clean, HEAD = 70633b2.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: SIXTEENTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 375→400 / 15→16 blocks; lib.rs exports SIXTEENTH_BLOCK_SETTINGS. Unit tests in the established style: sixteenth_block_settings_carry_measured_names_and_value_bits (f32 reads 1.0/1.5/0.85/10.0/12.0/0.5/256.0/512.0/30.0/15.0/3072.0/60.0/4096.0/20.0/5.0/3.0; i32 read iCombatTargetLostRemoveSearchCount = 2) and register_inserts_each_sixteenth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 400 with sixteenth-block lookup.
- No decompiler identifiers in new code/comments (whole-file grep over the new setting_collection.rs: ZERO hits).
- Transferred-file SHA-256 verified on PC before commit (setting_collection.rs bcc77b13…, lib.rs a3313328…).
- Pre-commit PC process check: two cargo.exe processes were running `cargo test -p fo3_esm` (another lane); verified NOT against w05 (w05 has no target dir at all, and both command lines are fo3_esm-only) — no cargo/rustc against w05, so commit proceeded per brief. HEAD still 302cfb8 with only the 2 intended files modified immediately before committing.
- VM VERIFICATION (before transfer, per brief): tree = CA-15's verified archive tree with the 2 new files overlaid (hash-verified), flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite `cargo test -p fo3_ui` **PASS — 73 passed, 0 failed** (70 unit tests incl. the 2 new sixteenth-block tests and the 400-count aggregate test, + 1 golden_formulas + 2 golden_real_data + 0 doc-tests; baseline at 302cfb8 was 71/0, +2 as expected). `cargo check -p fo3_ui` PASS — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–15.
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00ca97e0 (fCombatFollowRadiusBase, object 0x00f5f6e4, bits 0x44000000 f32 512.0, thunk 0x00d8c460 — exe-verified this lane, NOT implemented).
- Rows stopped: NONE. All 25 candidate rows implemented.
- Lane DONE 2026-12-05 ~09:15 JST.
