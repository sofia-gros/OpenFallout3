# S2-W3-F3BLK-CA-15 status — f3blk_00ca0000 frontier, fifteenth slice (ledger-S026)

- Lane start: 2026-12-05 08:47 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD verified 2d8a9aad9b3c185537a2fefc5ff53f0744a49e43 (CA-14's commit) before coding, tree clean.
- Prior slices: CA-14 read. Slices 1–14 implemented 350 rows. Canon machinery reused UNCHANGED: 12-byte Setting (vtable 0x00db3a94, value-bits union, name pointer), ensure singleton (401 buckets), Register via vtable +4, pointer-identity keying, verbatim duplicate log, atexit destructor thunks.
- Object VAs read from each initializer's push AND its atexit thunk, never stride. This slice: NO stride interruption — objects run 0x00f5f48c + 12·k continuously through 0x00f5f5ac, frontier continues at 0x00f5f5b8. All verified individually from pushes/thunks.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches CA-14 record). Scripts/output in step2-scratch-f3blk-ca-15/exe_check15.py / exe_check15_out.txt.

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Candidates in VA order starting at 0x00ca8520 from audit/chunks/ledger-S026.tsv, taking the next 25 open rows. Binary check this lane: all 25 initializers + frontier share ONE identical 28-instruction normalized signature (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching the initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. No row stopped; no forwarding thunk / non-Setting shape in span.

| VA | object | name | value bits | thunk | verdict |
|---|---|---|---|---|---|
| 0x00ca8520 | 0x00f5f48c | fPickupWeaponDistanceMinMaxDPSMult | 0x40a00000 (5.0) | 0x00d8c140 | 関数がない未実装 |
| 0x00ca8580 | 0x00f5f498 | fPickupWeaponMeleeWeaponDPSMult | 0x3f000000 (0.5) | 0x00d8c150 | 関数がない未実装 |
| 0x00ca85e0 | 0x00f5f4a4 | fPickupItemDistanceFudge | 0x42000000 (32.0) | 0x00d8c160 | 関数がない未実装 |
| 0x00ca8640 | 0x00f5f4b0 | fGrenadeHighArcSpeedPercentage | 0x3f2b851f (0.67) | 0x00d8c170 | 関数がない未実装 |
| 0x00ca86a0 | 0x00f5f4bc | fCoverEvaluationLastSeenExpireTime | 0x40a00000 (5.0) | 0x00d8c180 | 関数がない未実装 |
| 0x00ca8700 | 0x00f5f4c8 | fCoverFiredProjectileExpireTime | 0x40a00000 (5.0) | 0x00d8c190 | 関数がない未実装 |
| 0x00ca8760 | 0x00f5f4d4 | fCoverWaitReloadClipPercent | 0x3ea8f5c3 (0.33) | 0x00d8c1a0 | 関数がない未実装 |
| 0x00ca87c0 | 0x00f5f4e0 | fCoverFiringReloadClipPercent | 0x3e800000 (0.25) | 0x00d8c1b0 | 関数がない未実装 |
| 0x00ca8820 | 0x00f5f4ec | fEmbeddedWeaponSwitchChance | 0x3f000000 (0.5) | 0x00d8c1c0 | 関数がない未実装 |
| 0x00ca8880 | 0x00f5f4f8 | fEmbeddedWeaponSwitchTime | 0x40a00000 (5.0) | 0x00d8c1d0 | 関数がない未実装 |
| 0x00ca88e0 | 0x00f5f504 | fMovementTargetAvoidRadiusMult | 0x3fa00000 (1.25) | 0x00d8c1e0 | 関数がない未実装 |
| 0x00ca8940 | 0x00f5f510 | fMovementTargetAvoidRadius | 0x44000000 (512.0) | 0x00d8c1f0 | 関数がない未実装 |
| 0x00ca89a0 | 0x00f5f51c | fMovementTargetAvoidCost | 0x41c80000 (25.0) | 0x00d8c200 | 関数がない未実装 |
| 0x00ca8a00 | 0x00f5f528 | fMovementNearTargetAvoidRadius | 0x42800000 (64.0) | 0x00d8c210 | 関数がない未実装 |
| 0x00ca8a60 | 0x00f5f534 | fMovementNearTargetAvoidCost | 0x41c80000 (25.0) | 0x00d8c220 | 関数がない未実装 |
| 0x00ca8ac0 | 0x00f5f540 | fCombatIronSightsDistance | 0x44000000 (512.0) | 0x00d8c230 | 関数がない未実装 |
| 0x00ca8b20 | 0x00f5f54c | fCombatIronSightsRangeMult | 0x40a00000 (5.0) | 0x00d8c240 | 関数がない未実装 |
| 0x00ca8b80 | 0x00f5f558 | fTargetMovedRepathLength | 0x42800000 (64.0) | 0x00d8c250 | 関数がない未実装 |
| 0x00ca8be0 | 0x00f5f564 | fTargetMovedCoveredMoveRepathLength | 0x43800000 (256.0) | 0x00d8c260 | 関数がない未実装 |
| 0x00ca8c40 | 0x00f5f570 | fTargetMovedRepathLengthLow | 0x45000000 (2048.0) | 0x00d8c270 | 関数がない未実装 |
| 0x00ca8ca0 | 0x00f5f57c | iBallisticProjectilePathPickSegments | 0x00000004 (i32 4) | 0x00d8c280 | 関数がない未実装 |
| 0x00ca8d00 | 0x00f5f588 | fGrenadeThrowHitFractionThreshold | 0x3f4ccccd (0.8) | 0x00d8c290 | 関数がない未実装 |
| 0x00ca8d60 | 0x00f5f594 | fNPCMaxGunWobbleAngle | 0x40a00000 (5.0) | 0x00d8c2a0 | 関数がない未実装 |
| 0x00ca8dc0 | 0x00f5f5a0 | fMeleeMovementRestrictionsUpdateTime | 0x3f800000 (1.0) | 0x00d8c2b0 | 関数がない未実装 |
| 0x00ca8e20 | 0x00f5f5ac | fAutomaticWeaponBurstFireTime | 0x3f800000 (1.0) | 0x00d8c2c0 | 関数がない未実装 |

Notes:
- f-vs-i: 24 f-prefixed rows + ONE i-prefixed row (iBallisticProjectilePathPickSegments i32 4). No negative values.
- Canon spelling preserved verbatim from .rdata (all names read byte-exact from the exe this lane).
- Rows stopped: NONE.
- Next frontier row (verified in exe this lane, NOT implemented): 0x00ca8e80 fAutomaticWeaponBurstCooldownTime, object 0x00f5f5b8, bits 0x3f800000 (1.0), thunk 0x00d8c2d0.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **302cfb84e3370a5972de31bc84341bac273ddb55** on port/s2-w05, stacked on 2d8a9aa. Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 291 insertions, 5 deletions). Implemented rows: the 25 listed in the candidate table above (0x00ca8520–0x00ca8e20 in VA order).
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: FIFTEENTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 350→375 / 14→15 blocks; lib.rs exports FIFTEENTH_BLOCK_SETTINGS. Unit tests in the established style: fifteenth_block_settings_carry_measured_names_and_value_bits (f32 reads 5.0/0.5/32.0/0.67/0.33/0.25/1.25/512.0/25.0/64.0/256.0/2048.0/0.8/1.0; i32 read iBallisticProjectilePathPickSegments = 4) and register_inserts_each_fifteenth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 375 with fifteenth-block lookup.
- No decompiler identifiers in new code/comments (whole-file grep over the new setting_collection.rs: ZERO hits).
- Transferred-file SHA-256 verified on PC before commit (setting_collection.rs 594e0037…, lib.rs d6c58273…).
- Pre-commit hardening: PC process check found NO cargo/rustc running; w05 HEAD still 2d8a9aa with only the 2 intended files modified immediately before committing.
- VM VERIFICATION (before commit, per brief): tree = CA-14's verified archive tree with the 2 new files overlaid (hash-verified), flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite `cargo test -p fo3_ui` **PASS — 71 passed, 0 failed** (68 unit tests incl. the 2 new fifteenth-block tests and the 375-count aggregate test, + 1 golden_formulas + 2 golden_real_data + 0 doc-tests; baseline at 2d8a9aa was 69/0, +2 as expected). `cargo check -p fo3_ui` PASS — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–14.
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00ca8e80 (fAutomaticWeaponBurstCooldownTime, object 0x00f5f5b8, bits 0x3f800000 f32 1.0, thunk 0x00d8c2d0 — exe-verified this lane, NOT implemented).
- Rows stopped: NONE. All 25 candidate rows implemented.
- Lane DONE 2026-12-05 ~09:0x JST.
