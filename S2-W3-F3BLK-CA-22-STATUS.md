# S2-W3-F3BLK-CA-22 status — f3blk_00ca0000 frontier, twenty-second slice (ledger-S026)

- Lane start: 2026-12-05 09:28 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD dff295c5f (CA-21) per brief — to be verified on PC before commit. Prior slices 1–21 implemented 525 rows.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output in step2-scratch-f3blk-ca-22/exe_check22.py / exe_check22_out.txt.

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Candidates in VA order starting at 0x00cac6c0 from audit/chunks/ledger-S026.tsv, next 25 rows. Binary check this lane: all 25 initializers + frontier share ONE identical 28-instruction normalized signature (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching the initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Object VAs read from each initializer's push AND its atexit thunk, never stride-computed. No row stopped.

| VA | object | name | value bits | thunk | verdict |
|---|---|---|---|---|---|
| 0x00cac6c0 | 0x00f5fcc0 | fAutoAimMeleeChaseMult | 0x3f800000 (1.0) | 0x00d8cc30 | 関数がない未実装 |
| 0x00cac720 | 0x00f5fccc | fAutoAimMissRatioLow | 0x3f5c28f6 (0.86) | 0x00d8cc40 | 関数がない未実装 |
| 0x00cac780 | 0x00f5fcd8 | fAutoAimMissRatioHigh | 0x3f933333 (1.15) | 0x00d8cc50 | 関数がない未実装 |
| 0x00cac7e0 | 0x00f5fce4 | fDOFDistanceMult | 0x40a00000 (5.0) | 0x00d8cc60 | 関数がない未実装 |
| 0x00cac840 | 0x00f5fcf0 | fIronSightsDOFSwitchSeconds | 0x3e19999a (0.15) | 0x00d8cc70 | 関数がない未実装 |
| 0x00cac8a0 | 0x00f5fcfc | fIronSightsDOFStrengthCap | 0x3fd9999a (1.7) | 0x00d8cc80 | 関数がない未実装 |
| 0x00cac900 | 0x00f5fd08 | fIronSightsDOFDistance | 0x439b0000 (310.0) | 0x00d8cc90 | 関数がない未実装 |
| 0x00cac960 | 0x00f5fd14 | fIronSightsDOFRange | 0x44160000 (600.0) | 0x00d8cca0 | 関数がない未実装 |
| 0x00cac9c0 | 0x00f5fd20 | fVATSDOFSwitchSeconds | 0x3e19999a (0.15) | 0x00d8ccb0 | 関数がない未実装 |
| 0x00caca20 | 0x00f5fd2c | fVATSDOFStrengthCap | 0x3f800000 (1.0) | 0x00d8ccc0 | 関数がない未実装 |
| 0x00caca80 | 0x00f5fd38 | fVATSDOFRange | 0x43960000 (300.0) | 0x00d8ccd0 | 関数がない未実装 |
| 0x00cacae0 | 0x00f5fd44 | fVATSRadialStrength | 0x3e800000 (0.25) | 0x00d8cce0 | 関数がない未実装 |
| 0x00cacb40 | 0x00f5fd50 | fVATSRadialRampup | 0x40a00000 (5.0) | 0x00d8ccf0 | 関数がない未実装 |
| 0x00cacba0 | 0x00f5fd5c | fVATSRadialStart | 0x3e99999a (0.3) | 0x00d8cd00 | 関数がない未実装 |
| 0x00cacc00 | 0x00f5fd68 | fIronSightsMotionBlur | 0x3e19999a (0.15) | 0x00d8cd10 | 関数がない未実装 |
| 0x00cacc60 | 0x00f5fd74 | fIronSightsGunMotionBlur | 0x3dcccccd (0.1) | 0x00d8cd20 | 関数がない未実装 |
| 0x00caccc0 | 0x00f5fd80 | fMotionBlur | 0x00000000 (0.0) | 0x00d8cd30 | 関数がない未実装 |
| 0x00cacd20 | 0x00f5fd8c | fObjectMotionBlur | 0x42c80000 (100.0) | 0x00d8cd40 | 関数がない未実装 |
| 0x00cacd80 | 0x00f5fd98 | fVATSPlayerTimeUpdateMult | 0x40400000 (3.0) | 0x00d8cd50 | 関数がない未実装 |
| 0x00cacde0 | 0x00f5fda4 | fVATSTargetTimeUpdateMult | 0x3f800000 (1.0) | 0x00d8cd60 | 関数がない未実装 |
| 0x00cace40 | 0x00f5fdb0 | fVATSShotBurstTime | 0x3edc28f6 (0.43) | 0x00d8cd70 | 関数がない未実装 |
| 0x00cacea0 | 0x00f5fdbc | fVATSShotLongBurstTime | 0x3f400000 (0.75) | 0x00d8cd80 | 関数がない未実装 |
| 0x00cacf00 | 0x00f5fdc8 | iVATSCameraHitDist | 0x00000064 (i32 100) | 0x00d8cd90 | 関数がない未実装 |
| 0x00cacf60 | 0x00f5fdd4 | fVATSCameraMaxTime | 0x41a00000 (20.0) | 0x00d8cda0 | 関数がない未実装 |
| 0x00cacfc0 | 0x00f5fde0 | fVATSCameraMinTime | 0x00000000 (0.0) | 0x00d8cdb0 | 関数がない未実装 |

Notes:
- f-vs-i: 24 rows are f-prefixed f32; ONE i32 row: iVATSCameraHitDist (bits 0x00000064, i32 100). Two zero f32 values (fMotionBlur, fVATSCameraMinTime). No negative values.
- Canon spelling preserved verbatim from .rdata (all names read byte-exact from the exe this lane).
- Rows stopped: NONE.
- Next frontier row (verified in exe this lane, NOT implemented): 0x00cad020 fVATSGrenadeDistAimZMult, object 0x00f5fdec, bits 0x3ecccccd (0.4), thunk 0x00d8cdc0.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **404112e4f3068f2cbbaadcf1ded5c13a552252a7** on port/s2-w05, stacked on dff295c. Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 295 insertions, 5 deletions). Implemented rows: the 25 listed above (0x00cac6c0–0x00cacfc0 in VA order). Post-commit tree verified clean, HEAD = 404112e.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: TWENTY_SECOND_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 525→550 / 21→22 blocks; lib.rs exports TWENTY_SECOND_BLOCK_SETTINGS. Unit tests in the established style: twenty_second_block_settings_carry_measured_names_and_value_bits (f32 reads 1.0/0.86/1.15/5.0/0.15/1.7/310.0/600.0/300.0/0.25/0.3/0.1/0.0/100.0/3.0/0.43/0.75/20.0; i32 read iVATSCameraHitDist = 100) and register_inserts_each_twenty_second_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 550 with twenty-second-block lookup.
- No decompiler identifiers in new code/comments (whole-file grep for FUN_/DAT_ over the new setting_collection.rs: ZERO hits).
- Transferred-file SHA-256 verified on PC before commit (setting_collection.rs 28b225c8…, lib.rs fe507803… — both matched the VM-side hashes).
- Pre-commit PC process check: NO cargo.exe/rustc.exe processes running at all (tasklist: no matching tasks) — nothing against w05; HEAD still dff295c with only the 2 intended files modified immediately before committing.
- VM VERIFICATION (before transfer, per brief): tree = CA-21's verified archive tree with the 2 new files overlaid (hash-verified, diff shows only those 2 files differ), flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite `cargo test -p fo3_ui` **PASS — 85 passed, 0 failed** (82 unit tests incl. the 2 new twenty-second-block tests and the 550-count aggregate test, + 1 golden_formulas + 2 golden_real_data + 0 doc-tests; baseline at dff295c was 83/0, +2 as expected). `cargo check -p fo3_ui` PASS — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–21.
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00cad020 (fVATSGrenadeDistAimZMult, object 0x00f5fdec, bits 0x3ecccccd f32 0.4, thunk 0x00d8cdc0 — exe-verified this lane, NOT implemented).
- Rows stopped: NONE. All 25 candidate rows implemented.
- Lane DONE 2026-12-05 ~09:45 JST.

