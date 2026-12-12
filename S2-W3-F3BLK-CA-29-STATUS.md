# S2-W3-F3BLK-CA-29 status — f3blk_00ca0000 frontier, twenty-ninth slice (ledger-S026)

- Lane start: 2026-12-05 10:56 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-28 commit 2696c7b940561deee831155536fe7b7413c43788 (to verify: PC HEAD == 2696c7b, tree clean). Prior slices 1-28 implemented 700 rows.
- Scope: next 25 initializer rows in VA order starting at exe-verified frontier 0x00cb0860, target crates/fo3_ui/src/setting_collection.rs (new block TWENTY_NINTH_BLOCK_SETTINGS), header counts 700→725, blocks 28→29, +2 tests.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief, re-verified this lane). Scripts/output: step2-scratch-ca29/.
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 99 passed / 0 failed (CA-28 baseline 97/0 + 2 new tests).
- Stage: PC HEAD verification + candidate enumeration + exe audit in progress (pre-code).

- PC HEAD verified == 2696c7b940561deee831155536fe7b7413c43788, branch port/s2-w05, tree clean (git status --porcelain empty). Base tar SHA-256 d77675d6b1282d08022848efe357a0a3c89f7eade4dfe98f4ffdd7d8c3afc728 (PC certutil == VM sha256sum; == RA-CA-28's recorded hash for 2696c7b), 10,475,520 B; extraction via tarfile next/extractfile with length checks (377 files); raw setting_collection.rs 31e386b2… / lib.rs 669a555e… = CA-28 recorded post-commit hashes.

## Pre-code candidate table (ledger-S026 lines 703–727, all verdicts read this lane)

| # | VA | ledger verdict | tree grep (setting_collection.rs @ 2696c7b) |
|---|---|---|---|
| 1 | 0x00cb0860 | 関数がない未実装 | absent |
| 2 | 0x00cb08c0 | 関数がない未実装 | absent |
| 3 | 0x00cb0920 | 関数がない未実装 | absent |
| 4 | 0x00cb0980 | 関数がない未実装 | absent |
| 5 | 0x00cb09e0 | 関数がない未実装 | absent |
| 6 | 0x00cb0a40 | 関数がない未実装 | absent |
| 7 | 0x00cb0aa0 | 関数がない未実装 | absent |
| 8 | 0x00cb0b00 | 関数がない未実装 | absent |
| 9 | 0x00cb0b60 | 関数がない未実装 | absent |
| 10 | 0x00cb0bc0 | 関数がない未実装 | absent |
| 11 | 0x00cb0c20 | 関数がない未実装 | absent |
| 12 | 0x00cb0c80 | 関数がない未実装 | absent |
| 13 | 0x00cb0ce0 | 関数がない未実装 | absent |
| 14 | 0x00cb0d40 | 関数がない未実装 | absent |
| 15 | 0x00cb0da0 | 関数がない未実装 | absent |
| 16 | 0x00cb0e00 | 関数がない未実装 | absent |
| 17 | 0x00cb0e60 | 関数がない未実装 | absent |
| 18 | 0x00cb0ec0 | 関数がない未実装 | absent |
| 19 | 0x00cb0f20 | 関数がない未実装 | absent |
| 20 | 0x00cb0f80 | 関数がない未実装 | absent |
| 21 | 0x00cb0fe0 | 関数がない未実装 | absent |
| 22 | 0x00cb1040 | 関数がない未実装 | absent |
| 23 | 0x00cb10a0 | 関数がない未実装 | absent |
| 24 | 0x00cb1100 | 関数がない未実装 | absent |
| 25 | 0x00cb1160 | 関数がない未実装 | absent |

- Next frontier candidate (ledger line 728, NOT in slice): 0x00cb11c0, 関数がない未実装.

## Per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True)

| # | VA | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|
| 1 | 0x00cb0860 | 0x00f604f4 | fGunDecalCameraDistance | 0x45000000 (f32 2048) | 0x00d8d720 | 関数がない未実装 | absent |
| 2 | 0x00cb08c0 | 0x00f60500 | fGunParticleCameraDistance | 0x44800000 (f32 1024) | 0x00d8d730 | 関数がない未実装 | absent |
| 3 | 0x00cb0920 | 0x00f6050c | fGunReferenceSkill | 0x00000000 (f32 0) | 0x00d8d740 | 関数がない未実装 | absent |
| 4 | 0x00cb0980 | 0x00f60518 | fDebrisFadeTime | 0x3f800000 (f32 1) | 0x00d8d750 | 関数がない未実装 | absent |
| 5 | 0x00cb09e0 | 0x00f60524 | iDebrisMaxCount | 0x00000019 (i32 25) | 0x00d8d760 | 関数がない未実装 | absent |
| 6 | 0x00cb0a40 | 0x00f60530 | fNonAttackGunWobbleMult | 0x3e800000 (f32 0.25) | 0x00d8d770 | 関数がない未実装 | absent |
| 7 | 0x00cb0aa0 | 0x00f6053c | fGunWobbleMultScope | 0x3e4ccccd (f32 0.2) | 0x00d8d780 | 関数がない未実装 | absent |
| 8 | 0x00cb0b00 | 0x00f60548 | fGunWobbleChaseDriftTime | 0x3f400000 (f32 0.75) | 0x00d8d790 | 関数がない未実装 | absent |
| 9 | 0x00cb0b60 | 0x00f60554 | fGrenadeAgeMax | 0x42b40000 (f32 90) | 0x00d8d7a0 | 関数がない未実装 | absent |
| 10 | 0x00cb0bc0 | 0x00f60560 | fMineAgeMax | 0x00000000 (f32 0) | 0x00d8d7b0 | 関数がない未実装 | absent |
| 11 | 0x00cb0c20 | 0x00f6056c | fArrowSpeedMult | 0x44bb8000 (f32 1500) | 0x00d8d7c0 | 関数がない未実装 | absent |
| 12 | 0x00cb0c80 | 0x00f60578 | fArrowAgeMax | 0x42b40000 (f32 90) | 0x00d8d7d0 | 関数がない未実装 | absent |
| 13 | 0x00cb0ce0 | 0x00f60584 | fArrowBounceRotateSpeed | 0x40f00000 (f32 7.5) | 0x00d8d7e0 | 関数がない未実装 | absent |
| 14 | 0x00cb0d40 | 0x00f60590 | fArrowBounceLinearSpeed | 0x3dcccccd (f32 0.1) | 0x00d8d7f0 | 関数がない未実装 | absent |
| 15 | 0x00cb0da0 | 0x00f6059c | fArrowBounceBlockPercentage | 0x3f733333 (f32 0.95) | 0x00d8d800 | 関数がない未実装 | absent |
| 16 | 0x00cb0e00 | 0x00f605a8 | fArrowGravityBase | 0x3e99999a (f32 0.3) | 0x00d8d810 | 関数がない未実装 | absent |
| 17 | 0x00cb0e60 | 0x00f605b4 | fArrowGravityMult | 0x3b03126f (f32 0.002) | 0x00d8d820 | 関数がない未実装 | absent |
| 18 | 0x00cb0ec0 | 0x00f605c0 | fArrowGravityMin | 0x3d4ccccd (f32 0.05) | 0x00d8d830 | 関数がない未実装 | absent |
| 19 | 0x00cb0f20 | 0x00f605cc | fArrowBowTimerBase | 0x3e800000 (f32 0.25) | 0x00d8d840 | 関数がない未実装 | absent |
| 20 | 0x00cb0f80 | 0x00f605d8 | fArrowBowTimerMult | 0x3ecccccd (f32 0.4) | 0x00d8d850 | 関数がない未実装 | absent |
| 21 | 0x00cb0fe0 | 0x00f605e4 | fArrowWeakSpeed | 0x3c23d70a (f32 0.01) | 0x00d8d860 | 関数がない未実装 | absent |
| 22 | 0x00cb1040 | 0x00f605f0 | fArrowWeakGravity | 0x3fe00000 (f32 1.75) | 0x00d8d870 | 関数がない未実装 | absent |
| 23 | 0x00cb10a0 | 0x00f605fc | fIronSightsFOVTimeChange | 0x3e800000 (f32 0.25) | 0x00d8d880 | 関数がない未実装 | absent |
| 24 | 0x00cb1100 | 0x00f60608 | fVATSTargetFOVMultNear | 0x42380000 (f32 46) | 0x00d8d890 | 関数がない未実装 | absent |
| 25 | 0x00cb1160 | 0x00f60614 | fVATSTargetFOVMultFar | 0x41f00000 (f32 30) | 0x00d8d8a0 | 関数がない未実装 | absent |

- Exe audit summary: all 25 initializers + frontier share ONE identical 28-instruction normalized signature — 26/26; all thunks = mov ecx,<obj>; jmp 0x00403170 with obj matching initializer push — 26/26; all objects vtable 0x00db3a94 — 26/26. Buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (slot +4 = Register). Object VAs read from each initializer's push AND its thunk, never stride-computed. No modernization-layer forwarding thunk in this span. No row stopped. Type per row from exe: 24 f32 rows + ONE i32 row (#5 iDebrisMaxCount, bits 0x00000019 = 25, name starts 'i' 0x69; all other names start 'f' 0x66). 0x53-gate: every name starts 'f' (0x66) or 'i' (0x69) — gate branch never taken for all 25 rows. Header row verified against real exe: 0x00cb0860 fGunDecalCameraDistance, object 0x00f604f4, bits 0x45000000 (f32 2048.0), thunk 0x00d8d720 — EXACT match to brief.
- Next frontier row (verified in exe, NOT implemented): 0x00cb11c0 fVATSTargetFOVMultFarDist, object 0x00f60620, bits 0x44dac000 (f32 1755.0), thunk 0x00d8d8b0.
- Stage: generation next. VM test expectation stated above: 99 passed / 0 failed.

- VM VERIFICATION (before transfer): flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir: FULL fo3_ui suite PASS — **99 passed, 0 failed** (96 unit incl. 2 new twenty-ninth-block tests and 725-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; baseline CA-28 was 97/0, +2 as expected — expectation stated above BEFORE running). NOTE: first generation attempt failed the aggregate test (1 failed) because the patched generate.py kept CA-28's anchor-replacement prefix (gun_spread_cond_base) in the aggregate array, dropping initialize_setting_gun_shell_camera_distance from the array; root-caused from the test output, generate.py fixed, tree regenerated from the pristine base, suite re-run green. No code was committed from the failed generation.
- Stage: transfer to PC + commit done.

## Implementation

- COMMIT (recorded immediately per Improvement #19): **9bdfd5eae4337fdb098d6a5ce20de2a29bf2ebc8** on port/s2-w05, stacked on 2696c7b (CA-28). Local only, NO push. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 300 insertions, 5 deletions — identical shape to CA-28). Post-commit tree verified clean, HEAD = 9bdfd5e.
- Extended crates/fo3_ui/src/setting_collection.rs in the established style: TWENTY_NINTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 700→725 / 28→29 blocks; lib.rs exports TWENTY_NINTH_BLOCK_SETTINGS. New-block code/comments carry NO decompiler identifiers and NO canon addresses (added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and 0x00xxxxxx patterns: ZERO hits; only hex literals are value-bit patterns). Unit tests in established style: twenty_ninth_block_settings_carry_measured_names_and_value_bits (24 f32 reads + 1 i32 read for iDebrisMaxCount=25) and register_inserts_each_twenty_ninth_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 725 with twenty-ninth-block lookup.
- Implemented rows (25, VA order 0x00cb0860–0x00cb1160): fGunDecalCameraDistance, fGunParticleCameraDistance, fGunReferenceSkill, fDebrisFadeTime, iDebrisMaxCount, fNonAttackGunWobbleMult, fGunWobbleMultScope, fGunWobbleChaseDriftTime, fGrenadeAgeMax, fMineAgeMax, fArrowSpeedMult, fArrowAgeMax, fArrowBounceRotateSpeed, fArrowBounceLinearSpeed, fArrowBounceBlockPercentage, fArrowGravityBase, fArrowGravityMult, fArrowGravityMin, fArrowBowTimerBase, fArrowBowTimerMult, fArrowWeakSpeed, fArrowWeakGravity, fIronSightsFOVTimeChange, fVATSTargetFOVMultNear, fVATSTargetFOVMultFar.
- Transferred-file SHA-256 verified on PC before commit (raw CRLF bytes: setting_collection.rs 7c0b801c…, lib.rs c9fc117c… — both matched VM-side hashes, re-verified in-place in the worktree after copy).
- Pre-commit PC process check (Window 19): cargo.exe/rustc.exe of another lane were present at first check; rustc processes finished before transfer (re-checked: no rustc running, remaining cargo.exe idle with no rustc children, not building this worktree) — no conflict.
- Ledger rows flipped: NONE (per brief). Rows stopped: NONE. All 25 candidate rows implemented.
- Next frontier row: 0x00cb11c0 (fVATSTargetFOVMultFarDist, object 0x00f60620, bits 0x44dac000 f32 1755.0, thunk 0x00d8d8b0 — exe-verified this lane, NOT implemented).
- Lane DONE 2026-12-05 ~11:15 JST.
