# S2-F3BLK-CA-52 status — f3blk frontier, fifty-second slice (ledger-S026)

- Lane: S2-F3BLK-CA-52, implementation. Start 2026-12-05 14:04 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05.
- Base VERIFIED: PC HEAD == 9b3c3e31ce92c201c4f18338661746d2a1b59046 (CA-51), tree clean, branch port/s2-w05. VM orig copies scp'd from PC: setting_collection.rs SHA-256 3bff8e206cccc79825e9653d73983caece9d41bc0be0b9491c4d0a784d364e07, lib.rs 8cacc935c11bc26d8bf5c96a0dd8fce76cbd29c27a503b154a645b4489aabf9f — both equal CA-51's committed hashes.
- Scope: ledger-S026 lines 1278–1302 (25 rows), new block FIFTY_SECOND_BLOCK_SETTINGS in crates/fo3_ui/src/setting_collection.rs, header counts 1,275→1,300, blocks 51→52, +2 tests. Expected after slice: 1,300 static entries, registered_count()==1300, fo3_ui tests 145 passed / 0 failed (143 + 2 new).
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane). Object VA from BOTH initializer push AND thunk mov ecx; never stride alone.
- Frontier re-verification (from brief, to re-verify in exe audit): line 1278 = fGameplayImpulseMultClutter, object 0x00f62030, bits 0x3f800000 (f32 1.0), thunk 0x00d8fb10, true entry 0x00cbe050, chain VA 0x00cbe070, vtable 0x00db3a94.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; all objects vtable 0x00db3a94; buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0]. NO modernization-layer forwarding-thunk row in lines 1278–1302 (all thunks verified mov ecx, object / jmp 0x00403170). Type split COUNTED FROM EXE (name first letter, mechanically): 19 f32 + 6 i32 + 0 string-pointer. Row 1 matches the CA-51 frontier exactly (fGameplayImpulseMultClutter, object 0x00f62030, bits 0x3f800000, thunk 0x00d8fb10, chain VA 0x00cbe070, true entry 0x00cbe050). Tree grep: all 25 names absent from the CA-51 setting_collection.rs (0 hits each). No ledger-vs-exe label discrepancies found.

## Candidate table (ledger-S026 lines 1278–1302; VA shown = chain convention = true entry + 0x20; ledger VA = true entry)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|---|
| 1 | 1278 | 0x00cbe070 | 0x00f62030 | fGameplayImpulseMultClutter | 0x3f800000 (f32 1.0) | 0x00d8fb10 | 関数がない未実装 | absent |
| 2 | 1279 | 0x00cbe0d0 | 0x00f6203c | fGameplayImpulseMinMass | 0x40a00000 (f32 5.0) | 0x00d8fb20 | 関数がない未実装 | absent |
| 3 | 1280 | 0x00cbe130 | 0x00f62048 | fGameplayImpulseMultDebrisLarge | 0x3f800000 (f32 1.0) | 0x00d8fb30 | 関数がない未実装 | absent |
| 4 | 1281 | 0x00cbe190 | 0x00f62054 | fExplosionShudderPowerMin | 0x3f000000 (f32 0.5) | 0x00d8fb40 | 関数がない未実装 | absent |
| 5 | 1282 | 0x00cbe1f0 | 0x00f62060 | fExplosionShudderDurationX | 0x43fa0000 (f32 500.0) | 0x00d8fb50 | 関数がない未実装 | absent |
| 6 | 1283 | 0x00cbe250 | 0x00f6206c | fExplosionShudderDurationY | 0x443b8000 (f32 750.0) | 0x00d8fb60 | 関数がない未実装 | absent |
| 7 | 1284 | 0x00cbe2b0 | 0x00f62078 | fExplosionShudderIntensityX | 0x3d4ccccd (f32 0.05) | 0x00d8fb70 | 関数がない未実装 | absent |
| 8 | 1285 | 0x00cbe310 | 0x00f62084 | fExplosionShudderIntensityY | 0x3dcccccd (f32 0.1) | 0x00d8fb80 | 関数がない未実装 | absent |
| 9 | 1286 | 0x00cbe370 | 0x00f62090 | fExplosionShudderFrequencyX | 0x3e99999a (f32 0.3) | 0x00d8fb90 | 関数がない未実装 | absent |
| 10 | 1287 | 0x00cbe3d0 | 0x00f6209c | fExplosionShudderFrequencyY | 0x3f800000 (f32 1.0) | 0x00d8fba0 | 関数がない未実装 | absent |
| 11 | 1288 | 0x00cbe430 | 0x00f620a8 | fRadiationReevaluationRate | 0x40000000 (f32 2.0) | 0x00d8fbb0 | 関数がない未実装 | absent |
| 12 | 1289 | 0x00cbe490 | 0x00f620b4 | fRadiationAccumulationRate | 0x3c23d70a (f32 0.01) | 0x00d8fbc0 | 関数がない未実装 | absent |
| 13 | 1290 | 0x00cbe4f0 | 0x00f620c0 | fRadiationDecayRate | 0x3f800000 (f32 1.0) | 0x00d8fbd0 | 関数がない未実装 | absent |
| 14 | 1291 | 0x00cbe550 | 0x00f620cc | fSwimRadiationDamageMult | 0x3f000000 (f32 0.5) | 0x00d8fbe0 | 関数がない未実装 | absent |
| 15 | 1292 | 0x00cbe5b0 | 0x00f620d8 | fWadeRadiationDamageMult | 0x3dcccccd (f32 0.1) | 0x00d8fbf0 | 関数がない未実装 | absent |
| 16 | 1293 | 0x00cbe610 | 0x00f620e4 | iXPRewardKillOpponent | 0x00000014 (i32 20) | 0x00d8fc00 | 関数がない未実装 | absent |
| 17 | 1294 | 0x00cbe670 | 0x00f620f0 | iXPRewardPickLock | 0x0000000a (i32 10) | 0x00d8fc10 | 関数がない未実装 | absent |
| 18 | 1295 | 0x00cbe6d0 | 0x00f620fc | iXPRewardHackComputer | 0x0000000a (i32 10) | 0x00d8fc20 | 関数がない未実装 | absent |
| 19 | 1296 | 0x00cbe730 | 0x00f62108 | iXPRewardDiscoverMapMarker | 0x0000000a (i32 10) | 0x00d8fc30 | 関数がない未実装 | absent |
| 20 | 1297 | 0x00cbe790 | 0x00f62114 | iXPRewardDiscoverSecretArea | 0x0000000a (i32 10) | 0x00d8fc40 | 関数がない未実装 | absent |
| 21 | 1298 | 0x00cbe7f0 | 0x00f62120 | iDialogueDispositionFriendValue | 0x00000032 (i32 50) | 0x00d8fc50 | 関数がない未実装 | absent |
| 22 | 1299 | 0x00cbe850 | 0x00f6212c | fZKeySpringDamping | 0x3f000000 (f32 0.5) | 0x00d8fc60 | 関数がない未実装 | absent |
| 23 | 1300 | 0x00cbe8b0 | 0x00f62138 | fZKeySpringElasticity | 0x3e4ccccd (f32 0.2) | 0x00d8fc70 | 関数がない未実装 | absent |
| 24 | 1301 | 0x00cbe910 | 0x00f62144 | fZKeyObjectDamping | 0x3f400000 (f32 0.75) | 0x00d8fc80 | 関数がない未実装 | absent |
| 25 | 1302 | 0x00cbe970 | 0x00f62150 | fZKeyMaxForce | 0x443b8000 (f32 750.0) | 0x00d8fc90 | 関数がない未実装 | absent |

- Frontier for CA-53 (exe-verified this lane, NOT implemented): ledger line 1303, true entry 0x00cbe9b0, chain VA 0x00cbe9d0, fZKeyMaxForceScaleHigh, object 0x00f6215c, bits 0x3f800000 (f32 1.0), thunk 0x00d8fca0, thunk_ok=True, vtable 0x00db3a94.
- AGGREGATE VERIFICATION: CA-51 prefix exact (single-line statics 1,227 == 1,227 prefix; total GameSetting::new occurrences 1,276→1,301, i.e. 1,275→1,300 statics + 1 non-static use; 48 statics are multi-line formatted and counted in both totals); tail 25 == exe rows in VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits; diff vs CA-51 = 4 changed lines in setting_collection.rs (header counts, [fn(); 1275→1300], registered_count 1275→1300) + pure additions; lib.rs diff = FIFTY_SECOND_BLOCK_SETTINGS export only.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] PC tests [x] PC transfer + commit — DONE.
- PC TELEMETRY before build: RAM free 51.3%, GPU 43.91 C, A: free 108.2 GB, C: free 31.1 GB (floors ≥30 GB OK). No cargo/rustc running at transfer or commit time (verified immediately before commit: NO_CARGO_RUNNING).
- PC TESTS (w05 worktree, CARGO_TARGET_DIR=A:\tmp\s2t-w05, CARGO_BUILD_JOBS=3, cargo C:\Users\metal\.cargo\bin\cargo.exe, windowless via staged run-ca52.ps1): cargo check OK (CHECK_EXIT=0); **145 passed / 0 failed** (142 unit incl. 2 new fifty-second-block tests + 1 golden_formulas + 2 golden_real_data + 0 doc-tests) — matches the pre-stated expectation (143 + 2).
- PC TRANSFER + COMMIT: both files scp'd with options inline+quoted; PC-side SHA-256 == VM-side (setting_collection.rs 0d58ecf23ebea5bfde5601088f80b8fd4b81f99bb2341a98db4a3cf19f506cd4, lib.rs e3c9b626a3f5a24fc6dd9d33231d995594302f76ca78a9b38a2b6b46bb10fc81). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **58b3cb8aff2fcee599ae16dab0c4d018162d625b**. No push. Tree clean after commit.
- Rows committed (ledger-S026 lines 1278–1302): fGameplayImpulseMultClutter, fGameplayImpulseMinMass, fGameplayImpulseMultDebrisLarge, fExplosionShudderPowerMin, fExplosionShudderDurationX, fExplosionShudderDurationY, fExplosionShudderIntensityX, fExplosionShudderIntensityY, fExplosionShudderFrequencyX, fExplosionShudderFrequencyY, fRadiationReevaluationRate, fRadiationAccumulationRate, fRadiationDecayRate, fSwimRadiationDamageMult, fWadeRadiationDamageMult, iXPRewardKillOpponent, iXPRewardPickLock, iXPRewardHackComputer, iXPRewardDiscoverMapMarker, iXPRewardDiscoverSecretArea, iDialogueDispositionFriendValue, fZKeySpringDamping, fZKeySpringElasticity, fZKeyObjectDamping, fZKeyMaxForce.
- Ledger rows flipped: NONE (per brief).
