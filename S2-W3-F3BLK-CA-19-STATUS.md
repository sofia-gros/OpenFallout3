# S2-W3-F3BLK-CA-19 status — f3blk_00ca0000 frontier, nineteenth slice (ledger-S026)

- Lane start: 2026-12-05 09:10 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD 9314e4db (CA-18) per brief — to be verified on PC before commit. Prior slices 1–18 implemented 450 rows.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output in step2-scratch-f3blk-ca-19/exe_check19.py / exe_check19_out.txt.

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Candidates in VA order starting at 0x00caaaa0 from audit/chunks/ledger-S026.tsv, next 25 rows. Binary check this lane: all 25 initializers + frontier share ONE identical 28-instruction normalized signature (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching the initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Object VAs read from each initializer's push AND its atexit thunk, never stride-computed. No row stopped.

| VA | object | name | value bits | thunk | verdict |
|---|---|---|---|---|---|
| 0x00caaaa0 | 0x00f5f93c | fCombatSearchCheckDoorDistance | 0x44c00000 (1536.0) | 0x00d8c780 | 関数がない未実装 |
| 0x00caab00 | 0x00f5f948 | fCombatSearchCheckDoorMovingDistance | 0x44800000 (1024.0) | 0x00d8c790 | 関数がない未実装 |
| 0x00caab60 | 0x00f5f954 | fCombatSearchCheckDoorLowDistance | 0x45800000 (4096.0) | 0x00d8c7a0 | 関数がない未実装 |
| 0x00caabc0 | 0x00f5f960 | fCombatSearchCheckDoorMovingTime | 0x40a00000 (5.0) | 0x00d8c7b0 | 関数がない未実装 |
| 0x00caac20 | 0x00f5f96c | fCombatDialogueAttackMinElapsedTime | 0x3f800000 (1.0) | 0x00d8c7c0 | 関数がない未実装 |
| 0x00caac80 | 0x00f5f978 | fCombatDialogueAttackMaxElapsedTime | 0x40a00000 (5.0) | 0x00d8c7d0 | 関数がない未実装 |
| 0x00caace0 | 0x00f5f984 | fCombatDialogueFireExplosiveMinElapsedTime | 0x3f800000 (1.0) | 0x00d8c7e0 | 関数がない未実装 |
| 0x00caad40 | 0x00f5f990 | fCombatDialogueFireExplosiveMaxElapsedTime | 0x40a00000 (5.0) | 0x00d8c7f0 | 関数がない未実装 |
| 0x00caada0 | 0x00f5f99c | fCombatDialogueAvoidThreatMinElapsedTime | 0x40400000 (3.0) | 0x00d8c800 | 関数がない未実装 |
| 0x00caae00 | 0x00f5f9a8 | fCombatDialogueAvoidThreatMaxElapsedTime | 0x40a00000 (5.0) | 0x00d8c810 | 関数がない未実装 |
| 0x00caae60 | 0x00f5f9b4 | fCombatDialogueFleeMinElapsedTime | 0x40400000 (3.0) | 0x00d8c820 | 関数がない未実装 |
| 0x00caaec0 | 0x00f5f9c0 | fCombatDialogueFleeMaxElapsedTime | 0x40a00000 (5.0) | 0x00d8c830 | 関数がない未実装 |
| 0x00caaf20 | 0x00f5f9cc | fCombatDetectionDialogueMinElapsedTime | 0x3f800000 (1.0) | 0x00d8c840 | 関数がない未実装 |
| 0x00caaf80 | 0x00f5f9d8 | fCombatDetectionDialogueMaxElapsedTime | 0x40400000 (3.0) | 0x00d8c850 | 関数がない未実装 |
| 0x00caafe0 | 0x00f5f9e4 | fCombatDetectionDialogueIdleMinElapsedTime | 0x40400000 (3.0) | 0x00d8c860 | 関数がない未実装 |
| 0x00cab040 | 0x00f5f9f0 | fCombatDetectionDialogueIdleMaxElapsedTime | 0x41200000 (10.0) | 0x00d8c870 | 関数がない未実装 |
| 0x00cab0a0 | 0x00f5f9fc | fCombatThreatExtrudeVelocityThreshold | 0x40000000 (2.0) | 0x00d8c880 | 関数がない未実装 |
| 0x00cab100 | 0x00f5fa08 | fCombatThreatExtrudeTime | 0x40000000 (2.0) | 0x00d8c890 | 関数がない未実装 |
| 0x00cab160 | 0x00f5fa14 | fCombatThreatNegativeExtrudeTime | 0x3f000000 (0.5) | 0x00d8c8a0 | 関数がない未実装 |
| 0x00cab1c0 | 0x00f5fa20 | fCombatThreatTimedExplosionLength | 0x40a00000 (5.0) | 0x00d8c8b0 | 関数がない未実装 |
| 0x00cab220 | 0x00f5fa2c | fCombatThreatExplosiveObjectThreatTime | 0x40400000 (3.0) | 0x00d8c8c0 | 関数がない未実装 |
| 0x00cab280 | 0x00f5fa38 | fCombatThreatDangerousObjectHealth | 0x41f00000 (30.0) | 0x00d8c8d0 | 関数がない未実装 |
| 0x00cab2e0 | 0x00f5fa44 | fCombatThreatSignificantScore | 0x3d4ccccd (0.05) | 0x00d8c8e0 | 関数がない未実装 |
| 0x00cab340 | 0x00f5fa50 | fCombatThreatAvoidCost | 0x3f800000 (1.0) | 0x00d8c8f0 | 関数がない未実装 |
| 0x00cab3a0 | 0x00f5fa5c | fCombatThreatProximityExplosionAvoidTime | 0x41200000 (10.0) | 0x00d8c900 | 関数がない未実装 |

Notes:
- f-vs-i: ALL 25 rows are f-prefixed f32. No i32 rows, no negative values.
- Canon spelling preserved verbatim from .rdata (all names read byte-exact from the exe this lane).
- Rows stopped: NONE.
- Next frontier row (verified in exe this lane, NOT implemented): 0x00cab400 fCombatMusicUpdateTime, object 0x00f5fa68, bits 0x3f800000 (1.0), thunk 0x00d8c910.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **8a9579fbfb420770875d0680db18ff68e6ecbcc6** on port/s2-w05, stacked on 9314e4d. Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 288 insertions, 5 deletions). Implemented rows: the 25 listed above (0x00caaaa0–0x00cab3a0 in VA order). Post-commit tree verified clean, HEAD = 8a9579f.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: NINETEENTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 450→475 / 18→19 blocks; lib.rs exports NINETEENTH_BLOCK_SETTINGS. Unit tests in the established style: nineteenth_block_settings_carry_measured_names_and_value_bits (f32 reads 1536.0/1024.0/4096.0/5.0/1.0/3.0/10.0/2.0/0.5/30.0/0.05) and register_inserts_each_nineteenth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 475 with nineteenth-block lookup.
- No decompiler identifiers in new code/comments (whole-file grep for FUN_/DAT_ over the new setting_collection.rs: ZERO hits).
- Transferred-file SHA-256 verified on PC before commit (setting_collection.rs 6d55dfdf…, lib.rs b6341f08… — both matched the VM-side hashes).
- Pre-commit PC process check: one cargo.exe (PID 5756) was running `cargo test -p fo3_esm`, but its child test binary runs from A:\tmp\s2t-snap-w01\ (a batch-lane snapshot tree) — NO cargo/rustc against the w05 worktree; HEAD still 9314e4d with only the 2 intended files modified immediately before committing.
- VM VERIFICATION (before transfer, per brief): tree = CA-18's verified archive tree with the 2 new files overlaid (hash-verified), flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite `cargo test -p fo3_ui` **PASS — 79 passed, 0 failed** (76 unit tests incl. the 2 new nineteenth-block tests and the 475-count aggregate test, + 1 golden_formulas + 2 golden_real_data + 0 doc-tests; baseline at 9314e4d was 77/0, +2 as expected). `cargo check -p fo3_ui` PASS — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–18.
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00cab400 (fCombatMusicUpdateTime, object 0x00f5fa68, bits 0x3f800000 f32 1.0, thunk 0x00d8c910 — exe-verified this lane, NOT implemented).
- Rows stopped: NONE. All 25 candidate rows implemented.
- Lane DONE 2026-12-05 ~09:35 JST.
