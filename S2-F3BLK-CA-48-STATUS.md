# S2-F3BLK-CA-48 status — f3blk frontier, forty-eighth slice (ledger-S026)

- Lane: S2-F3BLK-CA-48, implementation. Start 2026-12-05 13:48 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05.
- Base VERIFIED: PC HEAD == 3b3ce99995d80cd7698a02025876be5c1f341346 (CA-47), tree clean, branch port/s2-w05.
- Scope: ledger-S026 lines 1178–1202 (25 rows), new block FORTY_EIGHTH_BLOCK_SETTINGS in crates/fo3_ui/src/setting_collection.rs, header counts 1,175→1,200, blocks 47→48, +2 tests. Expected after slice: 1,200 static entries, registered_count()==1200, fo3_ui tests 137 passed / 0 failed (135 + 2 new).
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane). Object VA from BOTH initializer push AND thunk mov ecx (all thunk_ok=True); never stride alone.
- Baseline: ledger-S026 合格 count moving under batch lanes (1,125 → 1,150 as CA-46's batch lands) — this lane flips NOTHING.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; all objects vtable 0x00db3a94; buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0]. NO modernization-layer forwarding-thunk row in lines 1178–1202. Type split COUNTED FROM EXE: 21 f32 + 4 i32 + 0 string-pointer. Row 1 matches the CA-47 frontier exactly (fSplashScale1, object 0x00f61b80, bits 0x3f800000, thunk 0x00d8f4d0, chain VA 0x00cbbaf0, true entry 0x00cbbad0).

## Candidate table (ledger-S026 lines 1178–1202; VA shown = chain convention = true entry + 0x20; ledger VA = true entry)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict |
|---|---|---|---|---|---|---|---|
| 1 | 1178 | 0x00cbbaf0 | 0x00f61b80 | fSplashScale1 | 0x3f800000 (f32 1.0) | 0x00d8f4d0 | 関数がない未実装 |
| 2 | 1179 | 0x00cbbb50 | 0x00f61b8c | fSplashScale2 | 0x3f400000 (f32 0.75) | 0x00d8f4e0 | 関数がない未実装 |
| 3 | 1180 | 0x00cbbbb0 | 0x00f61b98 | fSplashScale3 | 0x3ecccccd (f32 0.4) | 0x00d8f4f0 | 関数がない未実装 |
| 4 | 1181 | 0x00cbbc10 | 0x00f61ba4 | fGrabMaxWeightWalking | 0x42c80000 (f32 100.0) | 0x00d8f500 | 関数がない未実装 |
| 5 | 1182 | 0x00cbbc70 | 0x00f61bb0 | fGrabMaxWeightRunning | 0x42480000 (f32 50.0) | 0x00d8f510 | 関数がない未実装 |
| 6 | 1183 | 0x00cbbcd0 | 0x00f61bbc | fHostileActorInteriorDistance | 0x44fa0000 (f32 2000.0) | 0x00d8f520 | 関数がない未実装 |
| 7 | 1184 | 0x00cbbd30 | 0x00f61bc8 | fHostileActorExteriorDistance | 0x453b8000 (f32 3000.0) | 0x00d8f530 | 関数がない未実装 |
| 8 | 1185 | 0x00cbbd90 | 0x00f61bd4 | fDifficultyMinValue | 0xc0000000 (f32 -2.0) | 0x00d8f540 | 関数がない未実装 |
| 9 | 1186 | 0x00cbbdf0 | 0x00f61be0 | fDifficultyMaxValue | 0x40000000 (f32 2.0) | 0x00d8f550 | 関数がない未実装 |
| 10 | 1187 | 0x00cbbe50 | 0x00f61bec | fDifficultyDefaultValue | 0x00000000 (f32 0.0) | 0x00d8f560 | 関数がない未実装 |
| 11 | 1188 | 0x00cbbeb0 | 0x00f61bf8 | fDifficultyDamageMultiplier | 0x41200000 (f32 10.0) | 0x00d8f570 | 関数がない未実装 |
| 12 | 1189 | 0x00cbbf10 | 0x00f61c04 | fClothingJewelryBase | 0x40a00000 (f32 5.0) | 0x00d8f580 | 関数がない未実装 |
| 13 | 1190 | 0x00cbbf70 | 0x00f61c10 | fClothingJewelryScale | 0x3d4ccccd (f32 0.05) | 0x00d8f590 | 関数がない未実装 |
| 14 | 1191 | 0x00cbbfd0 | 0x00f61c1c | fClothingBase | 0x00000000 (f32 0.0) | 0x00d8f5a0 | 関数がない未実装 |
| 15 | 1192 | 0x00cbc030 | 0x00f61c28 | fClothingClassScale | 0x40000000 (f32 2.0) | 0x00d8f5b0 | 関数がない未実装 |
| 16 | 1193 | 0x00cbc090 | 0x00f61c34 | fClothingArmorScale | 0x3e800000 (f32 0.25) | 0x00d8f5c0 | 関数がない未実装 |
| 17 | 1194 | 0x00cbc0f0 | 0x00f61c40 | fClothingArmorBase | 0x00000000 (f32 0.0) | 0x00d8f5d0 | 関数がない未実装 |
| 18 | 1195 | 0x00cbc150 | 0x00f61c4c | iMapMarkerRevealDistance | 0x000003e8 (i32 1000) | 0x00d8f5e0 | 関数がない未実装 |
| 19 | 1196 | 0x00cbc1b0 | 0x00f61c58 | iMapMarkerVisibleDistance | 0x00004e20 (i32 20000) | 0x00d8f5f0 | 関数がない未実装 |
| 20 | 1197 | 0x00cbc210 | 0x00f61c64 | fLowLevelNPCBaseHealthMult | 0x3e800000 (f32 0.25) | 0x00d8f600 | 関数がない未実装 |
| 21 | 1198 | 0x00cbc270 | 0x00f61c70 | iLowLevelNPCMaxLevel | 0x00000003 (i32 3) | 0x00d8f610 | 関数がない未実装 |
| 22 | 1199 | 0x00cbc2d0 | 0x00f61c7c | iNPCBasePerLevelHealthMult | 0x00000004 (i32 4) | 0x00d8f620 | 関数がない未実装 |
| 23 | 1200 | 0x00cbc330 | 0x00f61c88 | fNPCAttributeHealthMult | 0x3f000000 (f32 0.5) | 0x00d8f630 | 関数がない未実装 |
| 24 | 1201 | 0x00cbc390 | 0x00f61c94 | fPlayerHealthHeartbeatSlow | 0x3e4ccccd (f32 0.2) | 0x00d8f640 | 関数がない未実装 |
| 25 | 1202 | 0x00cbc3f0 | 0x00f61ca0 | fPlayerHealthHeartbeatFast | 0x3dcccccd (f32 0.1) | 0x00d8f650 | 関数がない未実装 |

- Frontier for CA-49 (exe-verified this lane, NOT implemented): ledger line 1203, true entry 0x00cbc430, chain VA 0x00cbc450, fPainDelay, object 0x00f61cac, bits 0x3fc00000 (f32 1.5), thunk 0x00d8f660, thunk_ok=True, vtable 0x00db3a94.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] PC tests [x] PC transfer + commit — DONE.
- AGGREGATE VERIFICATION: 1,200 GameSetting statics, 1,200 distinct names; CA-47 prefix exact; tail 25 == exe rows in VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits; diff vs CA-47 = 4 changed lines (header counts, [fn(); 1175→1200], registered_count 1175→1200) + pure additions; lib.rs diff = FORTY_EIGHTH_BLOCK_SETTINGS export only.
- PC TELEMETRY before build: RAM free 51.7%, GPU 44.66°C, A: free 108.7 GB, C: free 31.1 GB (floors ≥30 GB OK). No cargo/rustc process was running at transfer or commit time.
- PC TESTS (w05 worktree, CARGO_TARGET_DIR=A:\tmp\s2t-w05, CARGO_BUILD_JOBS=3, cargo C:\Users\metal\.cargo\bin\cargo.exe, windowless): **137 passed / 0 failed** (134 unit incl. 2 new forty-eighth-block tests + 1 golden_formulas + 2 golden_real_data + 0 doc-tests) — matches the pre-stated expectation (135 + 2).
- PC TRANSFER + COMMIT: both files scp'd with options inline+quoted; PC-side SHA-256 == VM-side (setting_collection.rs b9f602f1e9c2852737e1773635a3f1e9d4104bde7098d077ba3266f812810e52, lib.rs 85a1fd5e7433f15edd2b30232c4b446e43e2fcde371c56dee4e87035990a7272). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **785349e6d6e785075e28117beba43afa3d00a581**. No push. Tree clean after commit.
- Rows committed (ledger-S026 lines 1178–1202): fSplashScale1, fSplashScale2, fSplashScale3, fGrabMaxWeightWalking, fGrabMaxWeightRunning, fHostileActorInteriorDistance, fHostileActorExteriorDistance, fDifficultyMinValue, fDifficultyMaxValue, fDifficultyDefaultValue, fDifficultyDamageMultiplier, fClothingJewelryBase, fClothingJewelryScale, fClothingBase, fClothingClassScale, fClothingArmorScale, fClothingArmorBase, iMapMarkerRevealDistance, iMapMarkerVisibleDistance, fLowLevelNPCBaseHealthMult, iLowLevelNPCMaxLevel, iNPCBasePerLevelHealthMult, fNPCAttributeHealthMult, fPlayerHealthHeartbeatSlow, fPlayerHealthHeartbeatFast.
- Ledger rows flipped: NONE (per brief).
