# S2-W3-F3BLK-CA-14 status — f3blk_00ca0000 frontier, fourteenth slice (ledger-S026)

- Lane start: 2026-12-05 08:39 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD verified 3461ff13abe6d5aa6dafece05a27cb7d170f24a1 (CA-13's commit) before coding, tree clean.
- Prior slices: CA-13 read. Slices 1–13 implemented 325 rows. Canon machinery reused UNCHANGED: 12-byte Setting (vtable 0x00db3a94, value-bits union, name pointer), ensure singleton (401 buckets), Register via vtable +4, pointer-identity keying, verbatim duplicate log, atexit destructor thunks.
- Object VAs read from each initializer's push AND its atexit thunk, never stride. This slice: NO stride interruption — objects run 0x00f5f360 + 12·k continuously through 0x00f5f480, frontier continues at 0x00f5f48c. All verified individually from pushes/thunks.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches CA-13 record). Scripts/output in step2-scratch-f3blk-ca-14/exe_check14.py / exe_check14_out.txt.

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Candidates in VA order starting at 0x00ca7bc0 from audit/chunks/ledger-S026.tsv, taking the next 25 open rows. Binary check this lane: all 25 initializers + frontier share ONE identical 28-instruction normalized signature (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching the initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. No row stopped; no forwarding thunk / non-Setting shape in span.

| VA | object | name | value bits | thunk | verdict |
|---|---|---|---|---|---|
| 0x00ca7bc0 | 0x00f5f360 | iCombatTargetPlayerSoftCap | 0x0000000f (i32 15) | 0x00d8bfb0 | 関数がない未実装 |
| 0x00ca7c20 | 0x00f5f36c | fCombatSplashDamageMinRadius | 0x42480000 (50.0) | 0x00d8bfc0 | 関数がない未実装 |
| 0x00ca7c80 | 0x00f5f378 | fCombatSplashDamageMinDamage | 0x41a00000 (20.0) | 0x00d8bfd0 | 関数がない未実装 |
| 0x00ca7ce0 | 0x00f5f384 | fCombatSplashDamageMaxSpeed | 0x453b8000 (3000.0) | 0x00d8bfe0 | 関数がない未実装 |
| 0x00ca7d40 | 0x00f5f390 | iAvoidHurtingNonTargetsResponsibility | 0x00000032 (i32 50) | 0x00d8bff0 | 関数がない未実装 |
| 0x00ca7da0 | 0x00f5f39c | fDangerousProjectileExplosionDamage | 0x40a00000 (5.0) | 0x00d8c000 | 関数がない未実装 |
| 0x00ca7e00 | 0x00f5f3a8 | fDangerousProjectileExplosionRadius | 0x41f00000 (30.0) | 0x00d8c010 | 関数がない未実装 |
| 0x00ca7e60 | 0x00f5f3b4 | fDangerousObjectExplosionDamage | 0x41c80000 (25.0) | 0x00d8c020 | 関数がない未実装 |
| 0x00ca7ec0 | 0x00f5f3c0 | fDangerousObjectExplosionRadius | 0x42c80000 (100.0) | 0x00d8c030 | 関数がない未実装 |
| 0x00ca7f20 | 0x00f5f3cc | fCombatAvoidThreatsChance | 0x3f000000 (0.5) | 0x00d8c040 | 関数がない未実装 |
| 0x00ca7f80 | 0x00f5f3d8 | fExplosiveProjectileBlockedWaitTime | 0x40200000 (2.5) | 0x00d8c050 | 関数がない未実装 |
| 0x00ca7fe0 | 0x00f5f3e4 | fExplosiveProjectileBlockedResetTime | 0x40a00000 (5.0) | 0x00d8c060 | 関数がない未実装 |
| 0x00ca8040 | 0x00f5f3f0 | fCombatFindBetterWeaponTime | 0x40a00000 (5.0) | 0x00d8c070 | 関数がない未実装 |
| 0x00ca80a0 | 0x00f5f3fc | fCombatDisarmedFindBetterWeaponTime | 0x40200000 (2.5) | 0x00d8c080 | 関数がない未実装 |
| 0x00ca8100 | 0x00f5f408 | fCombatDisarmedFindBetterWeaponInitialTime | 0x3f800000 (1.0) | 0x00d8c090 | 関数がない未実装 |
| 0x00ca8160 | 0x00f5f414 | fPickupWeaponMinDPSImprovementPercent | 0x3f000000 (0.5) | 0x00d8c0a0 | 関数がない未実装 |
| 0x00ca81c0 | 0x00f5f420 | fPickupWeaponUnarmedDistanceMin | 0x43800000 (256.0) | 0x00d8c0b0 | 関数がない未実装 |
| 0x00ca8220 | 0x00f5f42c | fPickupWeaponUnarmedDistanceMax | 0x45000000 (2048.0) | 0x00d8c0c0 | 関数がない未実装 |
| 0x00ca8280 | 0x00f5f438 | fPickupWeaponMeleeDistanceMin | 0x43800000 (256.0) | 0x00d8c0d0 | 関数がない未実装 |
| 0x00ca82e0 | 0x00f5f444 | fPickupWeaponMeleeDistanceMax | 0x44800000 (1024.0) | 0x00d8c0e0 | 関数がない未実装 |
| 0x00ca8340 | 0x00f5f450 | fPickupWeaponRangedDistanceMin | 0x44000000 (512.0) | 0x00d8c0f0 | 関数がない未実装 |
| 0x00ca83a0 | 0x00f5f45c | fPickupWeaponRangedDistanceMax | 0x45000000 (2048.0) | 0x00d8c100 | 関数がない未実装 |
| 0x00ca8400 | 0x00f5f468 | fDisarmedPickupWeaponDistanceMult | 0x40000000 (2.0) | 0x00d8c110 | 関数がない未実装 |
| 0x00ca8460 | 0x00f5f474 | fPickupWeaponTargetUnreachableDistanceMult | 0x40800000 (4.0) | 0x00d8c120 | 関数がない未実装 |
| 0x00ca84c0 | 0x00f5f480 | fPickupWeaponRangedMeleeDPSRatioThreshold | 0x3f000000 (0.5) | 0x00d8c130 | 関数がない未実装 |

Notes:
- f-vs-i: 23 f-prefixed rows + TWO i-prefixed rows (iCombatTargetPlayerSoftCap i32 15, iAvoidHurtingNonTargetsResponsibility i32 50). No negative values.
- Canon spelling preserved verbatim from .rdata (all names read byte-exact from the exe this lane).
- Rows stopped: NONE.
- Next frontier row (verified in exe this lane, NOT implemented): 0x00ca8520 fPickupWeaponDistanceMinMaxDPSMult, object 0x00f5f48c, bits 0x40a00000 (5.0), thunk 0x00d8c140.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **2d8a9aad9b3c185537a2fefc5ff53f0744a49e43** on port/s2-w05, stacked on 3461ff1. Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 294 insertions, 5 deletions). Implemented rows: the 25 listed in the candidate table above (0x00ca7bc0–0x00ca84c0 in VA order).
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: FOURTEENTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 325→350 / 13→14 blocks; lib.rs exports FOURTEENTH_BLOCK_SETTINGS. Unit tests in the established style: fourteenth_block_settings_carry_measured_names_and_value_bits (f32 reads 50.0/20.0/3000.0/5.0/30.0/25.0/100.0/0.5/2.5/1.0/256.0/2048.0/1024.0/512.0/2.0/4.0; i32 reads iCombatTargetPlayerSoftCap = 15, iAvoidHurtingNonTargetsResponsibility = 50) and register_inserts_each_fourteenth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 350 with fourteenth-block lookup.
- No decompiler identifiers in new code/comments (whole-file grep over the new setting_collection.rs: ZERO hits).
- Transferred-file SHA-256 verified on PC before commit (setting_collection.rs 2955af2c…, lib.rs 4b0abd1a…).
- Pre-commit hardening: PC process check found a running cargo (PID 24820) — WAITED until it finished (~2.5 min of polling), re-checked NO_CARGO_RUNNING immediately before committing, and confirmed w05 HEAD still 3461ff1 with only the 2 intended files modified.
- VM VERIFICATION (before commit, per brief): tree = CA-13's verified archive tree (81238ee archive + CA-13 overlay, confirmed identical to CA-13's setting_collection_new.rs) with the 2 new files overlaid (hash-verified), flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite `cargo test -p fo3_ui` **PASS — 69 passed, 0 failed** (66 unit tests incl. the 2 new fourteenth-block tests and the 350-count aggregate test, + 1 golden_formulas + 2 golden_real_data + 0 doc-tests; baseline at 3461ff1 was 67/0, +2 as expected). `cargo check -p fo3_ui` PASS — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–13.
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00ca8520 (fPickupWeaponDistanceMinMaxDPSMult, object 0x00f5f48c, bits 0x40a00000 f32 5.0, thunk 0x00d8c140 — exe-verified this lane, NOT implemented).
- Rows stopped: NONE. All 25 candidate rows implemented.
- Lane DONE 2026-12-05 ~09:1x JST.
