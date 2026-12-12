# S2-W3-F3BLK-CA-7 status — f3blk_00ca0000 frontier, seventh slice (ledger-S026)

- Lane start: 2026-12-05 07:35 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, HEAD verified 800cc9dfcfc96cd9c4da1b0563b9c5b428c338e0 (CA-6's commit), tree clean.
- Prior slices: CA-6 read (CA-1..5 via its references). Slices 1–6 implemented 150 rows (0x00ca0030–0x00ca3810). Canon machinery reused UNCHANGED: 12-byte Setting (vtable 0x00db3a94, value-bits union, name pointer), ensure singleton (401 buckets), Register via vtable +4, pointer-identity keying, verbatim duplicate log, atexit destructor thunks.
- EVIDENCE BASIS: REAL-EXE VAs — binary arbitrates. VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (capstone + .data/.rdata; script/output in step2-scratch-f3blk-ca-7/exe_check7.py / exe_check7_out.txt).

## Pre-code candidate list WITH verdicts (Improvement #10) — recorded BEFORE coding

Next 25 rows in address order after CA-6's last row (0x00ca3810), from audit/chunks/ledger-S026.tsv. ALL 25 verdicts are 未実装 (関数がない未実装); none 合格, none 現代化層 (only 現代化層 row 0x00ca74f0 far outside range). Binary check: all 25 initializers identical 28-instruction shape (ensure call 0x00403080; Register via vtable+4 edx; atexit 0x00c00d1f) — 25/25; all 25 thunks = mov ecx,<obj>; jmp 0x00403170 — 25/25; all 25 objects vtable 0x00db3a94 — 25/25. No row stopped.

| VA | object | name | value bits | verdict |
|---|---|---|---|---|
| 0x00ca3870 | 0x00f5ea0c | fVanityModeAutoYSpeed | 0x40000000 (2.0) | 未実装 |
| 0x00ca38d0 | 0x00f5ea18 | fVanityModeAutoYDegrees | 0x41b00000 (22.0) | 未実装 |
| 0x00ca3930 | 0x00f5ea24 | sFirstPersonSkeleton | 0x00de9180 (string ptr) | 未実装 |
| 0x00ca3990 | 0x00f5ea30 | fFirstPersonZoomMinMult | 0x3e800000 (0.25) | 未実装 |
| 0x00ca39f0 | 0x00f5ea3c | fFirstPersonZoomMaxMult | 0x40a00000 (5.0) | 未実装 |
| 0x00ca3a50 | 0x00f5ea48 | fFirstPersonHandFollowMult | 0x3f59999a (0.85) | 未実装 |
| 0x00ca3ab0 | 0x00f5ea54 | fFirstPersonHandChaseSeconds | 0x40000000 (2.0) | 未実装 |
| 0x00ca3b10 | 0x00f5ea60 | fFirstPersonHandChaseSecondsAttack | 0x3d4ccccd (0.05) | 未実装 |
| 0x00ca3b70 | 0x00f5ea6c | fFirstPersonCameraMult | 0x3f800000 (1.0) | 未実装 |
| 0x00ca3bd0 | 0x00f5ea78 | fChase3rdPersonVanityXYMult | 0x3f000000 (0.5) | 未実装 |
| 0x00ca3c30 | 0x00f5ea84 | fChase3rdPersonZUnitsPerSecond | 0x43960000 (300.0) | 未実装 |
| 0x00ca3c90 | 0x00f5ea90 | iInventoryMenuIdleDelay | 0x0000000a (i32 10) | 未実装 |
| 0x00ca3cf0 | 0x00f5ea9c | fCharacterDefaultTurningSpeed | 0x42b40000 (90.0) | 未実装 |
| 0x00ca3d50 | 0x00f5eaa8 | fPCTurnAnimDeltaThreshold | 0x3e19999a (0.15) | 未実装 |
| 0x00ca3db0 | 0x00f5eab4 | fPCTurnAnimMinTime | 0x3dcccccd (0.1) | 未実装 |
| 0x00ca3e10 | 0x00f5eac0 | fActorTurnAnimMinTime | 0x3e99999a (0.3) | 未実装 |
| 0x00ca3e70 | 0x00f5eacc | iActorTurnDegree | 0x00000064 (i32 100) | 未実装 |
| 0x00ca3ed0 | 0x00f5ead8 | iActorKeepTurnDegree | 0x0000000a (i32 10) | 未実装 |
| 0x00ca3f30 | 0x00f5eae4 | iActorTorsoMaxRotation | 0x0000002d (i32 45) | 未実装 |
| 0x00ca3f90 | 0x00f5eaf0 | fOverShoulderStartBlendDist | 0x00000000 (0.0) | 未実装 |
| 0x00ca3ff0 | 0x00f5eafc | fOverShoulderPosX | 0x42200000 (40.0) | 未実装 |
| 0x00ca4050 | 0x00f5eb08 | fOverShoulderPosZ | 0xc1200000 (-10.0) | 未実装 |
| 0x00ca40b0 | 0x00f5eb14 | fOverShoulderRotMult | 0x3f19999a (0.6) | 未実装 |
| 0x00ca4110 | 0x00f5eb20 | fOverShoulderOffsetPointZoomingX | 0x00000000 (0.0) | 未実装 |
| 0x00ca4170 | 0x00f5eb2c | fOverShoulderOffsetPointZoomingY | 0x461c4000 (10000.0) | 未実装 |

Notes:
- sFirstPersonSkeleton (0x00ca3930): s-prefixed; value slot 0x00de9180 is a pointer into .rdata holding the string `Characters\\_1stPerson\\Skeleton.NIF` (verified from the exe). The port stores the value-slot bits verbatim, as with every other row. Name's first byte is lowercase 's', so the destructor 'S' cleanup gate is not taken (same as i/f rows).
- 0x00ca40b0: the ledger's canon trace labels its object "RegistrySetting", but the REAL binary shows vtable 0x00db3a94, the identical 28-instruction initializer shape and the identical destructor thunk — binary arbitrates: same Setting-initializer pattern, included.
- f-vs-i-vs-s: 4 i-prefixed rows (i32), 1 s-prefixed row (string pointer bits), other 20 f-prefixed with f32-sensible bits.
- Exclusions: 0x00ca74f0 (現代化層, outside range); rows ≥ 0x00ca41d0 beyond slice. Rows stopped: NONE.

## Implementation

- Extended crates/fo3_ui/src/setting_collection.rs in the established style: SEVENTH_BLOCK_SETTINGS (25 statics + array + 25 initializer functions), header counts updated 150→175 / 6→7 blocks; lib.rs exports SEVENTH_BLOCK_SETTINGS. Unit tests in the established style: seventh_block_settings_carry_measured_names_and_value_bits (incl. i32 reads 10/100/45, skeleton pointer bits 0x00de9180, f32 reads) and register_inserts_each_seventh_block_setting_once_and_lookup_finds_it; aggregate initializer test extended to 175 with seventh-block lookup.
- No decompiler identifiers in new code/comments (the 15 pre-existing lib.rs hits are unchanged from base).
- COMMIT (PC, local only, no push): **792522dfde5c0841d848a44ab70871b4c8b772f8** on port/s2-w05, stacked on 800cc9d. Files changed: crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs (2 files, 288 insertions, 5 deletions). Transferred-file SHA-256 verified on PC before commit (setting_collection.rs 9d7f5e45…, lib.rs 4b876ca3…).
- VM VERIFICATION of 792522d (fresh git archive, tar SHA-256 92bbf5d1bf1f067e88f966b9489c28f4e6a0d46b71a33217313ef9e7e8110c8a verified after transfer; flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1): `cargo check -p fo3_ui` **PASS** — fo3_ui zero warnings; warning baseline = the same 2 pre-existing fo3_esm warnings as slices 1–6. Scoped `cargo test -p fo3_ui setting_collection`: **19 passed, 0 failed** (33 filtered out; slice 6 had 17, +2 new tests).
- Ledger rows flipped: NONE (per brief). Next frontier row: 0x00ca41d0 (fOverShoulderOffsetPointZoomingZ).
- Rows stopped: NONE. All 25 candidate rows implemented.
