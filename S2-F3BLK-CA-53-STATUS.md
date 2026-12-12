# S2-F3BLK-CA-53 status — f3blk frontier, fifty-third slice (ledger-S026)

- Lane: S2-F3BLK-CA-53, implementation. Start 2026-12-05 14:06 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05.
- Base VERIFIED: PC HEAD == 58b3cb8aff2fcee599ae16dab0c4d018162d625b (CA-52), tree clean, branch port/s2-w05. VM orig copies scp'd from PC: setting_collection.rs SHA-256 0d58ecf23ebea5bfde5601088f80b8fd4b81f99bb2341a98db4a3cf19f506cd4, lib.rs e3c9b626a3f5a24fc6dd9d33231d995594302f76ca78a9b38a2b6b46bb10fc81 — both equal CA-52's committed hashes.
- Scope: ledger-S026 lines 1303–1327 (25 rows), new block FIFTY_THIRD_BLOCK_SETTINGS in crates/fo3_ui/src/setting_collection.rs, header counts 1,300→1,325, blocks 52→53, +2 tests. Expected after slice: 1,325 static entries, registered_count()==1325, fo3_ui tests 147 passed / 0 failed (145 + 2 new).
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane). Object VA from BOTH initializer push AND thunk mov ecx; never stride alone.
- Frontier re-verified: line 1303 = fZKeyMaxForceScaleHigh, object 0x00f6215c, bits 0x3f800000 (f32 1.0), thunk 0x00d8fca0, true entry 0x00cbe9b0, chain VA 0x00cbe9d0, vtable 0x00db3a94 — matches brief exactly.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; all objects vtable 0x00db3a94; all thunks verified mov ecx, object / jmp 0x00403170 (thunk_ok=True ×25); buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0]. NO modernization-layer forwarding-thunk row (0x00ca74f0) in lines 1303–1327. Type split COUNTED FROM EXE (name first letter, mechanically): 24 f32 + 0 i32 + 1 string-pointer (line 1316 sRagdollDataDefault, value bits 0x00df0a00 = .rdata pointer to "RagdollConstraint\Default.rdt").
- LEDGER-vs-EXE DISCREPANCY (for coordinator repair-pass list): ledger line 1314 labels its object DAT_00f6269c, but the exe initializer push immediate AND the thunk mov ecx both give object 0x00f621e0 (name fSayOncePerDayInfoTimer, bits 0x41400000). Implemented per the EXE (0x00f621e0); the ledger's 0x00f6269c also breaks the otherwise-uniform 0xc object stride. All other 24 rows: ledger DAT labels agree with the exe.
- Tree grep: all 25 names absent from the CA-52 setting_collection.rs (0 hits each).

## Candidate table (ledger-S026 lines 1303–1327; VA shown = chain convention = true entry + 0x20; ledger VA = true entry)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|---|
| 1 | 1303 | 0x00cbe9d0 | 0x00f6215c | fZKeyMaxForceScaleHigh | 0x3f800000 (f32 1.0) | 0x00d8fca0 | 関数がない未実装 | absent |
| 2 | 1304 | 0x00cbea30 | 0x00f62168 | fZKeyMaxForceScaleLow | 0x3e4ccccd (f32 0.2) | 0x00d8fcb0 | 関数がない未実装 | absent |
| 3 | 1305 | 0x00cbea90 | 0x00f62174 | fZKeyMaxForceWeightHigh | 0x443b8000 (f32 750.0) | 0x00d8fcc0 | 関数がない未実装 | absent |
| 4 | 1306 | 0x00cbeaf0 | 0x00f62180 | fZKeyMaxForceWeightLow | 0x00000000 (f32 0.0) | 0x00d8fcd0 | 関数がない未実装 | absent |
| 5 | 1307 | 0x00cbeb50 | 0x00f6218c | fZKeyMaxContactMassRatio | 0x40800000 (f32 4.0) | 0x00d8fce0 | 関数がない未実装 | absent |
| 6 | 1308 | 0x00cbebb0 | 0x00f62198 | fZKeyMaxContactDistance | 0x41200000 (f32 10.0) | 0x00d8fcf0 | 関数がない未実装 | absent |
| 7 | 1309 | 0x00cbec10 | 0x00f621a4 | fZKeyComplexHelperMinDistance | 0x40c00000 (f32 6.0) | 0x00d8fd00 | 関数がない未実装 | absent |
| 8 | 1310 | 0x00cbec70 | 0x00f621b0 | fZKeyComplexHelperScale | 0x40000000 (f32 2.0) | 0x00d8fd10 | 関数がない未実装 | absent |
| 9 | 1311 | 0x00cbecd0 | 0x00f621bc | fZKeyComplexHelperWeightMax | 0x42c80000 (f32 100.0) | 0x00d8fd20 | 関数がない未実装 | absent |
| 10 | 1312 | 0x00cbed30 | 0x00f621c8 | fZKeyComplexHelperWeightMin | 0x00000000 (f32 0.0) | 0x00d8fd30 | 関数がない未実装 | absent |
| 11 | 1313 | 0x00cbed90 | 0x00f621d4 | fCommentOnPlayerActionsTimer | 0x41200000 (f32 10.0) | 0x00d8fd40 | 関数がない未実装 | absent |
| 12 | 1314 | 0x00cbedf0 | 0x00f621e0 (exe; ledger says 0x00f6269c — DISCREPANCY) | fSayOncePerDayInfoTimer | 0x41400000 (f32 12.0) | 0x00d8fd50 | 関数がない未実装 | absent |
| 13 | 1315 | 0x00cbee50 | 0x00f621ec | fCommentOnPlayerKnockingThings | 0x41a00000 (f32 20.0) | 0x00d8fd60 | 関数がない未実装 | absent |
| 14 | 1316 | 0x00cbeeb0 | 0x00f621f8 | sRagdollDataDefault | 0x00df0a00 (string ptr → "RagdollConstraint\Default.rdt") | 0x00d8fd70 | 関数がない未実装 | absent |
| 15 | 1317 | 0x00cbef10 | 0x00f62204 | fCameraShakeTime | 0x3fa00000 (f32 1.25) | 0x00d8fd80 | 関数がない未実装 | absent |
| 16 | 1318 | 0x00cbef70 | 0x00f62210 | fCameraShakeFadeTime | 0x3e800000 (f32 0.25) | 0x00d8fd90 | 関数がない未実装 | absent |
| 17 | 1319 | 0x00cbefd0 | 0x00f6221c | fCameraShakeMultMin | 0x00000000 (f32 0.0) | 0x00d8fda0 | 関数がない未実装 | absent |
| 18 | 1320 | 0x00cbf030 | 0x00f62228 | fCameraShakeDistMin | 0x43960000 (f32 300.0) | 0x00d8fdb0 | 関数がない未実装 | absent |
| 19 | 1321 | 0x00cbf090 | 0x00f62234 | fCameraShakeDistFadeStart | 0x44fa0000 (f32 2000.0) | 0x00d8fdc0 | 関数がない未実装 | absent |
| 20 | 1322 | 0x00cbf0f0 | 0x00f62240 | fCameraShakeDistFadeDelta | 0x451c4000 (f32 2500.0) | 0x00d8fdd0 | 関数がない未実装 | absent |
| 21 | 1323 | 0x00cbf150 | 0x00f6224c | fCameraShakeExplosionDistMult | 0x3a83126f (f32 0.001) | 0x00d8fde0 | 関数がない未実装 | absent |
| 22 | 1324 | 0x00cbf1b0 | 0x00f62258 | fLockSkillBase | 0x41200000 (f32 10.0) | 0x00d8fdf0 | 関数がない未実装 | absent |
| 23 | 1325 | 0x00cbf210 | 0x00f62264 | fVATSSmartCameraCheckStepDistance | 0x43000000 (f32 128.0) | 0x00d8fe00 | 関数がない未実装 | absent |
| 24 | 1326 | 0x00cbf270 | 0x00f62270 | fVATSSmartCameraCheckStepCount | 0x40a00000 (f32 5.0) | 0x00d8fe10 | 関数がない未実装 | absent |
| 25 | 1327 | 0x00cbf2d0 | 0x00f6227c | fVATSSmartCameraCheckHeight | 0x42c00000 (f32 96.0) | 0x00d8fe20 | 関数がない未実装 | absent |

- Frontier for CA-54 (exe-verified this lane, NOT implemented): ledger line 1328, true entry 0x00cbf310, chain VA 0x00cbf330, fPlayerDetectActorValue, object 0x00f62288, bits 0xc20c0000 (f32 -35.0), thunk 0x00d8fe30, thunk_ok=True, vtable 0x00db3a94.
- AGGREGATE VERIFICATION: CA-52 prefix exact (single-line statics 1,252 == 1,252 prefix; total GameSetting::new occurrences 1,301→1,326, i.e. 1,300→1,325 statics + 1 non-static use; 48 statics are multi-line formatted and counted in both totals); tail 25 == exe rows in VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits; diff vs CA-52 = 4 changed lines in setting_collection.rs (header counts, [fn(); 1300→1325], registered_count 1300→1325) + pure additions; lib.rs diff = FIFTY_THIRD_BLOCK_SETTINGS export only.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] PC tests [x] PC transfer + commit — DONE.
- PC TELEMETRY before build: RAM free 51.4%, GPU 44.22 C, A: free 108.2 GB, C: free 31.1 GB (floors ≥30 GB OK). No cargo/rustc running at transfer time (NO_CARGO_RUNNING). NOTE: the process check in the commit command itself printed CARGO_RUNNING (a transient process, most plausibly the tail of this lane's own just-finished test run winding down); a recheck immediately after the commit showed NO cargo/rustc processes at all, and the committed content is exactly the hash-verified files (see below) — no competing w05 build was in flight (this lane's own run had already returned TEST_EXIT=0).
- PC TESTS (w05 worktree, CARGO_TARGET_DIR=A:\tmp\s2t-w05, CARGO_BUILD_JOBS=3, cargo C:\Users\metal\.cargo\bin\cargo.exe, windowless via staged run-ca53.ps1): cargo check OK (CHECK_EXIT=0); **147 passed / 0 failed** (144 unit incl. 2 new fifty-third-block tests + 1 golden_formulas + 2 golden_real_data + 0 doc-tests) — matches the pre-stated expectation (145 + 2).
- PC TRANSFER + COMMIT: both files scp'd with options inline+quoted; PC-side SHA-256 == VM-side (setting_collection.rs 365f1b0df31f88fcbcfadf6d4086c84ed4912c20c893c8e8d8dcd64c265f46ab, lib.rs caf1d3e52f7c951b2c22a02eeaa502ee57697796f98f00cd08a3c877c9468ba7). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **1fa95135fe3e877c58d22fb0b0d47e92208b86ba**. No push. Tree clean after commit.
- Rows committed (ledger-S026 lines 1303–1327): fZKeyMaxForceScaleHigh, fZKeyMaxForceScaleLow, fZKeyMaxForceWeightHigh, fZKeyMaxForceWeightLow, fZKeyMaxContactMassRatio, fZKeyMaxContactDistance, fZKeyComplexHelperMinDistance, fZKeyComplexHelperScale, fZKeyComplexHelperWeightMax, fZKeyComplexHelperWeightMin, fCommentOnPlayerActionsTimer, fSayOncePerDayInfoTimer, fCommentOnPlayerKnockingThings, sRagdollDataDefault, fCameraShakeTime, fCameraShakeFadeTime, fCameraShakeMultMin, fCameraShakeDistMin, fCameraShakeDistFadeStart, fCameraShakeDistFadeDelta, fCameraShakeExplosionDistMult, fLockSkillBase, fVATSSmartCameraCheckStepDistance, fVATSSmartCameraCheckStepCount, fVATSSmartCameraCheckHeight.
- Ledger rows flipped: NONE (per brief).
