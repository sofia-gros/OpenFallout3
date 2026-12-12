# S2-F3BLK-CA-54 status — f3blk frontier, fifty-fourth slice (ledger-S026)

- Lane: S2-F3BLK-CA-54, implementation. Start 2026-12-05 14:09 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05.
- Base VERIFIED: PC HEAD == 1fa95135fe3e877c58d22fb0b0d47e92208b86ba (CA-53), tree clean, branch port/s2-w05. VM orig copies scp'd from PC: setting_collection.rs SHA-256 365f1b0df31f88fcbcfadf6d4086c84ed4912c20c893c8e8d8dcd64c265f46ab, lib.rs caf1d3e52f7c951b2c22a02eeaa502ee57697796f98f00cd08a3c877c9468ba7 — both equal CA-53's committed hashes.
- Scope: ledger-S026 lines 1328–1352 (25 rows), new block FIFTY_FOURTH_BLOCK_SETTINGS in crates/fo3_ui/src/setting_collection.rs, header counts 1,325→1,350, blocks 53→54, +2 tests. Expected after slice: 1,350 static entries, registered_count()==1350, fo3_ui tests 149 passed / 0 failed (147 + 2 new).
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane). Object VA from BOTH initializer push AND thunk mov ecx; never stride alone.
- Frontier re-verified: line 1328 = fPlayerDetectActorValue, object 0x00f62288, bits 0xc20c0000 (f32 -35.0), thunk 0x00d8fe30, true entry 0x00cbf310, chain VA 0x00cbf330, vtable 0x00db3a94 — matches brief exactly.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; all objects vtable 0x00db3a94; all thunks verified mov ecx, object / jmp 0x00403170 (thunk_ok=True ×25); buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0]. NO modernization-layer forwarding-thunk row (0x00ca74f0) in lines 1328–1352. NO ledger-vs-exe discrepancies: all 25 ledger DAT labels agree with exe push + thunk. Type split COUNTED FROM EXE (name first letter, mechanically): 20 f32 + 5 i32 + 0 string-pointer.
- Tree grep: all 25 names absent from the CA-53 setting_collection.rs (0 hits each).

## Candidate table (ledger-S026 lines 1328–1352; VA shown = chain convention = true entry + 0x20; ledger VA = true entry)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|---|
| 1 | 1328 | 0x00cbf330 | 0x00f62288 | fPlayerDetectActorValue | 0xc20c0000 (f32 -35.0) | 0x00d8fe30 | 関数がない未実装 | absent |
| 2 | 1329 | 0x00cbf390 | 0x00f62294 | fMoveOneCrippledLegSpeedMult | 0x3f59999a (f32 0.85) | 0x00d8fe40 | 関数がない未実装 | absent |
| 3 | 1330 | 0x00cbf3f0 | 0x00f622a0 | fMoveTwoCrippledLegsSpeedMult | 0x3f400000 (f32 0.75) | 0x00d8fe50 | 関数がない未実装 | absent |
| 4 | 1331 | 0x00cbf450 | 0x00f622ac | fSkillUseExp | 0x3f800000 (f32 1.0) | 0x00d8fe60 | 関数がない未実装 | absent |
| 5 | 1332 | 0x00cbf4b0 | 0x00f622b8 | fSkillUseFactor | 0x3f800000 (f32 1.0) | 0x00d8fe70 | 関数がない未実装 | absent |
| 6 | 1333 | 0x00cbf510 | 0x00f622c4 | fImpactShaderMaxDistance | 0x459c4000 (f32 5000.0) | 0x00d8fe80 | 関数がない未実装 | absent |
| 7 | 1334 | 0x00cbf570 | 0x00f622d0 | fImpactShaderMinMagnitude | 0x3dcccccd (f32 0.1) | 0x00d8fe90 | 関数がない未実装 | absent |
| 8 | 1335 | 0x00cbf5d0 | 0x00f622dc | fImpactShaderMaxMagnitude | 0x40a00000 (f32 5.0) | 0x00d8fea0 | 関数がない未実装 | absent |
| 9 | 1336 | 0x00cbf630 | 0x00f622e8 | fHealingRateSleepingBase | 0x40000000 (f32 2.0) | 0x00d8feb0 | 関数がない未実装 | absent |
| 10 | 1337 | 0x00cbf690 | 0x00f622f4 | fHealingRateSleepingMult | 0x40000000 (f32 2.0) | 0x00d8fec0 | 関数がない未実装 | absent |
| 11 | 1338 | 0x00cbf6f0 | 0x00f62300 | iMaxCharacterLevel | 0x00000014 (i32 20) | 0x00d8fed0 | 関数がない未実装 | absent |
| 12 | 1339 | 0x00cbf750 | 0x00f6230c | iXPBase | 0x000000c8 (i32 200) | 0x00d8fee0 | 関数がない未実装 | absent |
| 13 | 1340 | 0x00cbf7b0 | 0x00f62318 | iXPBumpBase | 0x00000064 (i32 100) | 0x00d8fef0 | 関数がない未実装 | absent |
| 14 | 1341 | 0x00cbf810 | 0x00f62324 | iLevelUpSkillPointsBase | 0x00000007 (i32 7) | 0x00d8ff00 | 関数がない未実装 | absent |
| 15 | 1342 | 0x00cbf870 | 0x00f62330 | iLevelUpSkillPointsInterval | 0x00000002 (i32 2) | 0x00d8ff10 | 関数がない未実装 | absent |
| 16 | 1343 | 0x00cbf8d0 | 0x00f6233c | fDiffMultHPToPCVE | 0x3f000000 (f32 0.5) | 0x00d8ff20 | 関数がない未実装 | absent |
| 17 | 1344 | 0x00cbf930 | 0x00f62348 | fDiffMultHPToPCE | 0x3f400000 (f32 0.75) | 0x00d8ff30 | 関数がない未実装 | absent |
| 18 | 1345 | 0x00cbf990 | 0x00f62354 | fDiffMultHPToPCN | 0x3f800000 (f32 1.0) | 0x00d8ff40 | 関数がない未実装 | absent |
| 19 | 1346 | 0x00cbf9f0 | 0x00f62360 | fDiffMultHPToPCH | 0x3fc00000 (f32 1.5) | 0x00d8ff50 | 関数がない未実装 | absent |
| 20 | 1347 | 0x00cbfa50 | 0x00f6236c | fDiffMultHPToPCVH | 0x40000000 (f32 2.0) | 0x00d8ff60 | 関数がない未実装 | absent |
| 21 | 1348 | 0x00cbfab0 | 0x00f62378 | fDiffMultHPByPCVE | 0x40000000 (f32 2.0) | 0x00d8ff70 | 関数がない未実装 | absent |
| 22 | 1349 | 0x00cbfb10 | 0x00f62384 | fDiffMultHPByPCE | 0x3fc00000 (f32 1.5) | 0x00d8ff80 | 関数がない未実装 | absent |
| 23 | 1350 | 0x00cbfb70 | 0x00f62390 | fDiffMultHPByPCN | 0x3f800000 (f32 1.0) | 0x00d8ff90 | 関数がない未実装 | absent |
| 24 | 1351 | 0x00cbfbd0 | 0x00f6239c | fDiffMultHPByPCH | 0x3f400000 (f32 0.75) | 0x00d8ffa0 | 関数がない未実装 | absent |
| 25 | 1352 | 0x00cbfc30 | 0x00f623a8 | fDiffMultHPByPCVH | 0x3f000000 (f32 0.5) | 0x00d8ffb0 | 関数がない未実装 | absent |

- AGGREGATE VERIFICATION: CA-53 prefix exact (single-line statics 1,277 == 1,277 prefix; total GameSetting::new occurrences 1,326→1,351, i.e. 1,325→1,350 statics + 1 non-static use; 48 statics are multi-line formatted and counted in both totals); tail 25 == exe rows in VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits; diff vs CA-53 = 4 changed lines in setting_collection.rs (header counts, [fn(); 1325→1350], registered_count 1325→1350) + pure additions; lib.rs diff = FIFTY_FOURTH_BLOCK_SETTINGS export only.
- New files SHA-256 (VM): setting_collection.rs e26254576c660201db68dba8bb9630dda7d5f5516ab05fc0dda4e9ff8f62a636, lib.rs cc0eb93b9d4418a60ee37ef77a228ea0fce41167fa7040e3fc571049d2f44337.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] PC tests [x] PC transfer + commit — DONE.
- PC TELEMETRY before build: RAM free 49.5%, GPU 43.91 C, A: free 108 GB, C: free 31.1 GB (floors ≥30 GB OK). Process check: a cargo/rustc WAS running, but against A:\Project\openfo3-int6 (fo3_viewer release build, another lane's milestone work) — NOT against the w05 worktree or A:\tmp\s2t-w05. Immediately before committing, the w05-scoped check printed NO_W05_CARGO_RUNNING.
- PC TESTS (w05 worktree, CARGO_TARGET_DIR=A:\tmp\s2t-w05, CARGO_BUILD_JOBS=3, cargo C:\Users\metal\.cargo\bin\cargo.exe, windowless via staged run-ca54.ps1): cargo check OK (CHECK_EXIT=0); **149 passed / 0 failed** (146 unit incl. 2 new fifty-fourth-block tests + 1 golden_formulas + 2 golden_real_data + 0 doc-tests) — matches the pre-stated expectation (147 + 2).
- PC TRANSFER + COMMIT: both files scp'd with options inline+quoted; PC-side SHA-256 == VM-side (setting_collection.rs e26254576c660201db68dba8bb9630dda7d5f5516ab05fc0dda4e9ff8f62a636, lib.rs cc0eb93b9d4418a60ee37ef77a228ea0fce41167fa7040e3fc571049d2f44337). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **6c9f9c570abc5acc474dab557e5f30393abb51af**. No push. Tree clean after commit.
- Rows committed (ledger-S026 lines 1328–1352): fPlayerDetectActorValue, fMoveOneCrippledLegSpeedMult, fMoveTwoCrippledLegsSpeedMult, fSkillUseExp, fSkillUseFactor, fImpactShaderMaxDistance, fImpactShaderMinMagnitude, fImpactShaderMaxMagnitude, fHealingRateSleepingBase, fHealingRateSleepingMult, iMaxCharacterLevel, iXPBase, iXPBumpBase, iLevelUpSkillPointsBase, iLevelUpSkillPointsInterval, fDiffMultHPToPCVE, fDiffMultHPToPCE, fDiffMultHPToPCN, fDiffMultHPToPCH, fDiffMultHPToPCVH, fDiffMultHPByPCVE, fDiffMultHPByPCE, fDiffMultHPByPCN, fDiffMultHPByPCH, fDiffMultHPByPCVH.
- Ledger rows flipped: NONE (per brief).

## CA-55 TAIL (enumerated this lane, exe-verified; NOT implemented)

The brief expected 9 rows (lines 1353–1361); the ledger actually has **10** remaining data rows, file lines **1353–1362** (file = header + 1,361 data rows = 1,362 lines; line 1362 IS a data row, an ordinary Setting initializer — there is NO file-scope row and NO non-initializer row at the chain end of S026). All 10 are verdict 関数がない未実装, all share the same 28-instruction signature, thunk_ok=True, vtable 0x00db3a94, all f32:

| ledger line | VA (true entry) | object | name | bits | thunk |
|---|---|---|---|---|---|
| 1353 | 0x00cbfc70 | 0x00f623b4 | fDiffMultXPVE | 0x3f000000 (0.5) | 0x00d8ffc0 |
| 1354 | 0x00cbfcd0 | 0x00f623c0 | fDiffMultXPE | 0x3f400000 (0.75) | 0x00d8ffd0 |
| 1355 | 0x00cbfd30 | 0x00f623cc | fDiffMultXPN | 0x3f800000 (1.0) | 0x00d8ffe0 |
| 1356 | 0x00cbfd90 | 0x00f623d8 | fDiffMultXPH | 0x3fc00000 (1.5) | 0x00d8fff0 |
| 1357 | 0x00cbfdf0 | 0x00f623e4 | fDiffMultXPVH | 0x40000000 (2.0) | 0x00d90000 |
| 1358 | 0x00cbfe50 | 0x00f623f0 | fSpeechAutoSuccessThreshold | 0x3f4ccccd (0.8) | 0x00d90010 |
| 1359 | 0x00cbfeb0 | 0x00f623fc | fSpeechChallengeMultiplier | 0x3f800000 (1.0) | 0x00d90020 |
| 1360 | 0x00cbff10 | 0x00f62408 | fSpeechChallengeDispositionMultiplier | 0x40000000 (2.0) | 0x00d90030 |
| 1361 | 0x00cbff70 | 0x00f62414 | fSpeechChallengeSpeechBase | 0x42480000 (50.0) | 0x00d90040 |
| 1362 | 0x00cbffd0 | 0x00f62420 | fSpeechChallengeDispositionBase | 0x42480000 (50.0) | 0x00d90050 |

Chain-end shape: after line 1362 the exe initializer sequence continues at true entry 0x00cc0030 (fSpeechChallengeFailureBase, object 0x00f6242c, bits 0x41200000 f32 10.0, thunk 0x00d90060, thunk_ok=True) — that row is NOT in ledger-S026 (presumably the first row of the next chunk). So CA-55 is a 10-row tail, not 25 and not 9.
