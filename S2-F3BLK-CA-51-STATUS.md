# S2-F3BLK-CA-51 status — f3blk frontier, fifty-first slice (ledger-S026)

- Lane: S2-F3BLK-CA-51, implementation. Start 2026-12-05 14:01 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05.
- Base VERIFIED: PC HEAD == 9a40e5c32628a50cd5568d2bbcd38e4796b081f0 (CA-50), tree clean, branch port/s2-w05. VM orig copies SHA-256 match CA-50 record (setting_collection.rs bc243df1ba864b01afb1c3f43fe14d64df36075ef62a4ea9c30abee852f6b5fa, lib.rs 08c98bf25bf6d61c27fad921e8c57cd5a6a4e420a43270a910788090b6102ba4).
- Scope: ledger-S026 lines 1253–1277 (25 rows), new block FIFTY_FIRST_BLOCK_SETTINGS in crates/fo3_ui/src/setting_collection.rs, header counts 1,250→1,275, blocks 50→51, +2 tests. Expected after slice: 1,275 static entries, registered_count()==1275, fo3_ui tests 143 passed / 0 failed (141 + 2 new).
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane). Object VA from BOTH initializer push AND thunk mov ecx (all thunk_ok=True); never stride alone.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; all objects vtable 0x00db3a94; buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0]. NO modernization-layer forwarding-thunk row in lines 1253–1277. Type split COUNTED FROM EXE (name first letter, mechanically): 18 f32 + 6 i32 + 1 string-pointer. Row 1 matches the CA-50 frontier exactly (iRemoveExcessDeadTotalActorCount, object 0x00f61f04, bits 0x00000014, thunk 0x00d8f980, chain VA 0x00cbd710, true entry 0x00cbd6f0). String row: sExplosionSplashParticles, bits 0x00df04dc are the .rdata pointer; pointed string = "Effects\ExplosionSplash.NIF". Tree grep: all 25 names absent from the CA-50 setting_collection.rs (0 hits each).

## Candidate table (ledger-S026 lines 1253–1277; VA shown = chain convention = true entry + 0x20; ledger VA = true entry)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|---|
| 1 | 1253 | 0x00cbd710 | 0x00f61f04 | iRemoveExcessDeadTotalActorCount | 0x00000014 (i32 20) | 0x00d8f980 | 関数がない未実装 | absent |
| 2 | 1254 | 0x00cbd770 | 0x00f61f10 | fRemoveExcessComplexDeadTime | 0x40200000 (f32 2.5) | 0x00d8f990 | 関数がない未実装 | absent |
| 3 | 1255 | 0x00cbd7d0 | 0x00f61f1c | iRemoveExcessDeadComplexCount | 0x00000003 (i32 3) | 0x00d8f9a0 | 関数がない未実装 | absent |
| 4 | 1256 | 0x00cbd830 | 0x00f61f28 | iRemoveExcessDeadComplexTotalActorCount | 0x00000014 (i32 20) | 0x00d8f9b0 | 関数がない未実装 | absent |
| 5 | 1257 | 0x00cbd890 | 0x00f61f34 | fActorAnimZAdjust | 0x3fe66666 (f32 1.8) | 0x00d8f9c0 | 関数がない未実装 | absent |
| 6 | 1258 | 0x00cbd8f0 | 0x00f61f40 | fDeathSoundMaxDistance | 0x447a0000 (f32 1000.0) | 0x00d8f9d0 | 関数がない未実装 | absent |
| 7 | 1259 | 0x00cbd950 | 0x00f61f4c | iMerchantRespawnDay1 | 0x00000000 (i32 0) | 0x00d8f9e0 | 関数がない未実装 | absent |
| 8 | 1260 | 0x00cbd9b0 | 0x00f61f58 | iMerchantRespawnDay2 | 0x00000003 (i32 3) | 0x00d8f9f0 | 関数がない未実装 | absent |
| 9 | 1261 | 0x00cbda10 | 0x00f61f64 | fExplosionForceKnockdownMinimum | 0x3e19999a (f32 0.15) | 0x00d8fa00 | 関数がない未実装 | absent |
| 10 | 1262 | 0x00cbda70 | 0x00f61f70 | fExplosionForceClutterUpBias | 0x3f000000 (f32 0.5) | 0x00d8fa10 | 関数がない未実装 | absent |
| 11 | 1263 | 0x00cbdad0 | 0x00f61f7c | fExplosionForceMultLinear | 0x3f800000 (f32 1.0) | 0x00d8fa20 | 関数がない未実装 | absent |
| 12 | 1264 | 0x00cbdb30 | 0x00f61f88 | fExplosionForceMultAngular | 0x3f800000 (f32 1.0) | 0x00d8fa30 | 関数がない未実装 | absent |
| 13 | 1265 | 0x00cbdb90 | 0x00f61f94 | fExplosionLOSBuffer | 0x40400000 (f32 3.0) | 0x00d8fa40 | 関数がない未実装 | absent |
| 14 | 1266 | 0x00cbdbf0 | 0x00f61fa0 | fExplosionImageSpaceSwapPower | 0x3f19999a (f32 0.6) | 0x00d8fa50 | 関数がない未実装 | absent |
| 15 | 1267 | 0x00cbdc50 | 0x00f61fac | sExplosionSplashParticles | 0x00df04dc (string ptr) | 0x00d8fa60 | 関数がない未実装 | absent |
| 16 | 1268 | 0x00cbdcb0 | 0x00f61fb8 | fExplosionSplashRadius | 0x3f800000 (f32 1.0) | 0x00d8fa70 | 関数がない未実装 | absent |
| 17 | 1269 | 0x00cbdd10 | 0x00f61fc4 | fExplosionMaxImpulse | 0x45fa0000 (f32 8000.0) | 0x00d8fa80 | 関数がない未実装 | absent |
| 18 | 1270 | 0x00cbdd70 | 0x00f61fd0 | fExplosionLOSBufferDistance | 0x41c00000 (f32 24.0) | 0x00d8fa90 | 関数がない未実装 | absent |
| 19 | 1271 | 0x00cbddd0 | 0x00f61fdc | fExplosionWaterRadiusRatio | 0x3f400000 (f32 0.75) | 0x00d8faa0 | 関数がない未実装 | absent |
| 20 | 1272 | 0x00cbde30 | 0x00f61fe8 | fExplosionSourceRefMult | 0x3f800000 (f32 1.0) | 0x00d8fab0 | 関数がない未実装 | absent |
| 21 | 1273 | 0x00cbde90 | 0x00f61ff4 | iNumExplosionDecalCDPoint | 0x000000fa (i32 250) | 0x00d8fac0 | 関数がない未実装 | absent |
| 22 | 1274 | 0x00cbdef0 | 0x00f62000 | fGameplayImpulseScale | 0x43160000 (f32 150.0) | 0x00d8fad0 | 関数がない未実装 | absent |
| 23 | 1275 | 0x00cbdf50 | 0x00f6200c | fGameplayImpulseMultTrap | 0x3e19999a (f32 0.15) | 0x00d8fae0 | 関数がない未実装 | absent |
| 24 | 1276 | 0x00cbdfb0 | 0x00f62018 | fGameplayImpulseMultBiped | 0x3e4ccccd (f32 0.2) | 0x00d8faf0 | 関数がない未実装 | absent |
| 25 | 1277 | 0x00cbe010 | 0x00f62024 | fGameplayImpulseMultProp | 0x3dcccccd (f32 0.1) | 0x00d8fb00 | 関数がない未実装 | absent |

- Frontier for CA-52 (exe-verified this lane, NOT implemented): ledger line 1278, true entry 0x00cbe050, chain VA 0x00cbe070, fGameplayImpulseMultClutter, object 0x00f62030, bits 0x3f800000 (f32 1.0), thunk 0x00d8fb10, thunk_ok=True, vtable 0x00db3a94.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] PC tests [x] PC transfer + commit — DONE.
- AGGREGATE VERIFICATION: CA-50 prefix exact; tail 25 == exe rows in VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits; diff vs CA-50 = 4 changed lines in setting_collection.rs (header counts, [fn(); 1250→1275], registered_count 1250→1275) + pure additions; lib.rs diff = FIFTY_FIRST_BLOCK_SETTINGS export only. GameSetting::new occurrences 1251→1276 (+25; the +1 base is a non-static use). Total statics in new file = 1,275.
- PC TELEMETRY before build: RAM free 51.5%, GPU 43.91 C, A: free 108.3 GB, C: free 31.1 GB (floors ≥30 GB OK). No cargo/rustc running at transfer or commit time.
- PC TESTS (w05 worktree, CARGO_TARGET_DIR=A:\tmp\s2t-w05, CARGO_BUILD_JOBS=3, cargo C:\Users\metal\.cargo\bin\cargo.exe, windowless via staged run-ca51.ps1): cargo check OK; **143 passed / 0 failed** (140 unit incl. 2 new fifty-first-block tests + 1 golden_formulas + 2 golden_real_data + 0 doc-tests) — matches the pre-stated expectation (141 + 2).
- PC TRANSFER + COMMIT: both files scp'd with options inline+quoted; PC-side SHA-256 == VM-side (setting_collection.rs 3bff8e206cccc79825e9653d73983caece9d41bc0be0b9491c4d0a784d364e07, lib.rs 8cacc935c11bc26d8bf5c96a0dd8fce76cbd29c27a503b154a645b4489aabf9f). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **9b3c3e31ce92c201c4f18338661746d2a1b59046**. No push. Tree clean after commit.
- Rows committed (ledger-S026 lines 1253–1277): iRemoveExcessDeadTotalActorCount, fRemoveExcessComplexDeadTime, iRemoveExcessDeadComplexCount, iRemoveExcessDeadComplexTotalActorCount, fActorAnimZAdjust, fDeathSoundMaxDistance, iMerchantRespawnDay1, iMerchantRespawnDay2, fExplosionForceKnockdownMinimum, fExplosionForceClutterUpBias, fExplosionForceMultLinear, fExplosionForceMultAngular, fExplosionLOSBuffer, fExplosionImageSpaceSwapPower, sExplosionSplashParticles, fExplosionSplashRadius, fExplosionMaxImpulse, fExplosionLOSBufferDistance, fExplosionWaterRadiusRatio, fExplosionSourceRefMult, iNumExplosionDecalCDPoint, fGameplayImpulseScale, fGameplayImpulseMultTrap, fGameplayImpulseMultBiped, fGameplayImpulseMultProp.
- Ledger rows flipped: NONE (per brief).
