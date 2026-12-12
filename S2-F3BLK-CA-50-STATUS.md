# S2-F3BLK-CA-50 status — f3blk frontier, fiftieth slice (ledger-S026)

- Lane: S2-F3BLK-CA-50, implementation. Start 2026-12-05 13:53 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05.
- Base VERIFIED: PC HEAD == 376ae2a13b3c0e295de7f77d8f051c53e8d8bc5c (CA-49), tree clean, branch port/s2-w05.
- Scope: ledger-S026 lines 1228–1252 (25 rows), new block FIFTIETH_BLOCK_SETTINGS in crates/fo3_ui/src/setting_collection.rs, header counts 1,225→1,250, blocks 49→50, +2 tests. Expected after slice: 1,250 static entries, registered_count()==1250, fo3_ui tests 141 passed / 0 failed (139 + 2 new).
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane). Object VA from BOTH initializer push AND thunk mov ecx (all thunk_ok=True); never stride alone.
- Baseline: ledger-S026 合格 count moving under batch lanes (1,175 in VM copy at lane start; 1,175 → 1,200 as CA-48's batch lands per brief) — this lane flips NOTHING.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; all objects vtable 0x00db3a94; buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0]. NO modernization-layer forwarding-thunk row in lines 1228–1252. Type split COUNTED FROM EXE: 10 f32 + 15 i32 + 0 string-pointer. Row 1 matches the CA-49 frontier exactly (iClassCrusader, object 0x00f61dd8, bits 0x00023789, thunk 0x00d8f7f0, chain VA 0x00cbcdb0, true entry 0x00cbcd90). None of the 25 names appears in settings.rs STATIC_FLOAT_DEFAULTS (checked on PC, both fo3_ui and fo3_combat settings.rs: no hits).

## Candidate table (ledger-S026 lines 1228–1252; VA shown = chain convention = true entry + 0x20; ledger VA = true entry)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict |
|---|---|---|---|---|---|---|---|
| 1 | 1228 | 0x00cbcdb0 | 0x00f61dd8 | iClassCrusader | 0x00023789 (i32 145289) | 0x00d8f7f0 | 関数がない未実装 |
| 2 | 1229 | 0x00cbce10 | 0x00f61de4 | iClassScout | 0x0002378a (i32 145290) | 0x00d8f800 | 関数がない未実装 |
| 3 | 1230 | 0x00cbce70 | 0x00f61df0 | iClassArcher | 0x0002378b (i32 145291) | 0x00d8f810 | 関数がない未実装 |
| 4 | 1231 | 0x00cbced0 | 0x00f61dfc | iClassRogue | 0x0002378c (i32 145292) | 0x00d8f820 | 関数がない未実装 |
| 5 | 1232 | 0x00cbcf30 | 0x00f61e08 | iClassThief | 0x0002378f (i32 145295) | 0x00d8f830 | 関数がない未実装 |
| 6 | 1233 | 0x00cbcf90 | 0x00f61e14 | iClassMonk | 0x000237a9 (i32 145321) | 0x00d8f840 | 関数がない未実装 |
| 7 | 1234 | 0x00cbcff0 | 0x00f61e20 | iClassSorcerer | 0x000237ac (i32 145324) | 0x00d8f850 | 関数がない未実装 |
| 8 | 1235 | 0x00cbd050 | 0x00f61e2c | iClassBattlemage | 0x00023997 (i32 145815) | 0x00d8f860 | 関数がない未実装 |
| 9 | 1236 | 0x00cbd0b0 | 0x00f61e38 | iClassWitchhunter | 0x00023998 (i32 145816) | 0x00d8f870 | 関数がない未実装 |
| 10 | 1237 | 0x00cbd110 | 0x00f61e44 | iClassSpellsword | 0x00023c07 (i32 146439) | 0x00d8f880 | 関数がない未実装 |
| 11 | 1238 | 0x00cbd170 | 0x00f61e50 | iClassNightblade | 0x00023c08 (i32 146440) | 0x00d8f890 | 関数がない未実装 |
| 12 | 1239 | 0x00cbd1d0 | 0x00f61e5c | iClassCharactergenClass | 0x000230e6 (i32 143590) | 0x00d8f8a0 | 関数がない未実装 |
| 13 | 1240 | 0x00cbd230 | 0x00f61e68 | fEssentialDeathTime | 0x41200000 (f32 10.0) | 0x00d8f8b0 | 関数がない未実装 |
| 14 | 1241 | 0x00cbd290 | 0x00f61e74 | fEssentialHealthPercentReGain | 0x3e99999a (f32 0.3) | 0x00d8f8c0 | 関数がない未実装 |
| 15 | 1242 | 0x00cbd2f0 | 0x00f61e80 | iNumberActorsGoThroughLoadDoorInCombat | 0x00000002 (i32 2) | 0x00d8f8d0 | 関数がない未実装 |
| 16 | 1243 | 0x00cbd350 | 0x00f61e8c | fMaxArmorRating | 0x42b40000 (f32 90.0) | 0x00d8f8e0 | 関数がない未実装 |
| 17 | 1244 | 0x00cbd3b0 | 0x00f61e98 | fPlayerMaxResistance | 0x42aa0000 (f32 85.0) | 0x00d8f8f0 | 関数がない未実装 |
| 18 | 1245 | 0x00cbd410 | 0x00f61ea4 | fPlayerDropDistance | 0x42c80000 (f32 100.0) | 0x00d8f900 | 関数がない未実装 |
| 19 | 1246 | 0x00cbd470 | 0x00f61eb0 | iActivatePickLength | 0x00000096 (i32 150) | 0x00d8f910 | 関数がない未実装 |
| 20 | 1247 | 0x00cbd4d0 | 0x00f61ebc | fObjectHitWeaponReach | 0x43160000 (f32 150.0) | 0x00d8f920 | 関数がない未実装 |
| 21 | 1248 | 0x00cbd530 | 0x00f61ec8 | fObjectHitH2HReach | 0x42800000 (f32 64.0) | 0x00d8f930 | 関数がない未実装 |
| 22 | 1249 | 0x00cbd590 | 0x00f61ed4 | fObjectHitOneHandReach | 0x42a00000 (f32 80.0) | 0x00d8f940 | 関数がない未実装 |
| 23 | 1250 | 0x00cbd5f0 | 0x00f61ee0 | fObjectHitTwoHandReach | 0x42e00000 (f32 112.0) | 0x00d8f950 | 関数がない未実装 |
| 24 | 1251 | 0x00cbd650 | 0x00f61eec | fRemoveExcessDeadTime | 0x41200000 (f32 10.0) | 0x00d8f960 | 関数がない未実装 |
| 25 | 1252 | 0x00cbd6b0 | 0x00f61ef8 | iRemoveExcessDeadCount | 0x0000000f (i32 15) | 0x00d8f970 | 関数がない未実装 |

- Frontier for CA-51 (exe-verified this lane, NOT implemented): ledger line 1253, true entry 0x00cbd6f0, chain VA 0x00cbd710, iRemoveExcessDeadTotalActorCount, object 0x00f61f04, bits 0x00000014 (i32 20), thunk 0x00d8f980, thunk_ok=True, vtable 0x00db3a94.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] PC tests [x] PC transfer + commit — DONE.
- AGGREGATE VERIFICATION: CA-49 prefix exact; tail 25 == exe rows in VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits; diff vs CA-49 = 4 changed lines in setting_collection.rs (header counts, [fn(); 1225→1250], registered_count 1225→1250) + pure additions; lib.rs diff = FIFTIETH_BLOCK_SETTINGS export only. Total statics in new file = 1,250.
- PC TELEMETRY before build: RAM free 51.5%, GPU 43.77°C, A: free 108.3 GB, C: free 31.1 GB (floors ≥30 GB OK). No cargo/rustc running at transfer or commit time.
- PC TESTS (w05 worktree, CARGO_TARGET_DIR=A:\tmp\s2t-w05, CARGO_BUILD_JOBS=3, cargo C:\Users\metal\.cargo\bin\cargo.exe, windowless): **141 passed / 0 failed** (138 unit incl. 2 new fiftieth-block tests + 1 golden_formulas + 2 golden_real_data + 0 doc-tests) — matches the pre-stated expectation (139 + 2).
- PC TRANSFER + COMMIT: both files scp'd with options inline+quoted; PC-side SHA-256 == VM-side (setting_collection.rs bc243df1ba864b01afb1c3f43fe14d64df36075ef62a4ea9c30abee852f6b5fa, lib.rs 08c98bf25bf6d61c27fad921e8c57cd5a6a4e420a43270a910788090b6102ba4). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **9a40e5c32628a50cd5568d2bbcd38e4796b081f0**. No push. Tree clean after commit.
- Rows committed (ledger-S026 lines 1228–1252): iClassCrusader, iClassScout, iClassArcher, iClassRogue, iClassThief, iClassMonk, iClassSorcerer, iClassBattlemage, iClassWitchhunter, iClassSpellsword, iClassNightblade, iClassCharactergenClass, fEssentialDeathTime, fEssentialHealthPercentReGain, iNumberActorsGoThroughLoadDoorInCombat, fMaxArmorRating, fPlayerMaxResistance, fPlayerDropDistance, iActivatePickLength, fObjectHitWeaponReach, fObjectHitH2HReach, fObjectHitOneHandReach, fObjectHitTwoHandReach, fRemoveExcessDeadTime, iRemoveExcessDeadCount.
- Ledger rows flipped: NONE (per brief).
