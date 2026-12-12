# S2-F3BLK-CA-47 status — f3blk frontier, forty-seventh slice (ledger-S026)

- Lane: S2-F3BLK-CA-47, implementation. Start 2026-12-05 13:45 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05.
- Base VERIFIED: PC HEAD == 70a71c5bb0f4ec9c18923c735abe979388a857cc (CA-46), tree clean, branch port/s2-w05.
- Scope: ledger-S026 lines 1153–1177 (25 rows), new block FORTY_SEVENTH_BLOCK_SETTINGS in crates/fo3_ui/src/setting_collection.rs, header counts 1,150→1,175, blocks 46→47, +2 tests. Expected after slice: 1,175 static entries, registered_count()==1175, fo3_ui tests 135 passed / 0 failed (133 + 2 new).
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane). Object VA from BOTH initializer push AND thunk mov ecx (all thunk_ok=True); never stride alone.
- Baseline: ledger-S026 合格 count moving under batch lanes (1,100 → 1,125 → 1,150 as CA-45/CA-46 batches land) — this lane flips NOTHING.
- Generation base: step2-scratch-ca46/tree_new copied to step2-scratch-ca47/tree_new; its two target files' SHA-256 (setting_collection.rs ccaba9ec…, lib.rs bd29bb17…) match EXACTLY the hashes CA-46 recorded as committed for 70a71c5 — byte-identical to w05 HEAD.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; all objects vtable 0x00db3a94; buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0]. NO modernization-layer forwarding-thunk row in lines 1153–1177. Type split COUNTED FROM EXE: 24 f32 + 0 i32 + 1 string-pointer (sSplashParticles, bits 0x00defd04 = pointer to exe string "Effects\waterSplash.NIF"; value slot's original content IS the pointer bits, stored exactly per CA-31/32 model). Row 1 matches the CA-46 frontier exactly (fBuoyancyBottle, object 0x00f61a54, bits 0x3f400000, thunk 0x00d8f340, chain VA 0x00cbb190, true entry 0x00cbb170).

## Candidate table (ledger-S026 lines 1153–1177; VA shown = chain convention = true entry + 0x20; ledger VA = true entry)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict |
|---|---|---|---|---|---|---|---|
| 1 | 1153 | 0x00cbb190 | 0x00f61a54 | fBuoyancyBottle | 0x3f400000 (f32 0.75) | 0x00d8f340 | 関数がない未実装 |
| 2 | 1154 | 0x00cbb1f0 | 0x00f61a60 | fBuoyancyCloth | 0x3f400000 (f32 0.75) | 0x00d8f350 | 関数がない未実装 |
| 3 | 1155 | 0x00cbb250 | 0x00f61a6c | fBuoyancyDirt | 0x3e800000 (f32 0.25) | 0x00d8f360 | 関数がない未実装 |
| 4 | 1156 | 0x00cbb2b0 | 0x00f61a78 | fBuoyancyGlass | 0xbe4ccccd (f32 -0.2) | 0x00d8f370 | 関数がない未実装 |
| 5 | 1157 | 0x00cbb310 | 0x00f61a84 | fBuoyancyGrass | 0x3e800000 (f32 0.25) | 0x00d8f380 | 関数がない未実装 |
| 6 | 1158 | 0x00cbb370 | 0x00f61a90 | fBuoyancyMetal | 0xbf800000 (f32 -1.0) | 0x00d8f390 | 関数がない未実装 |
| 7 | 1159 | 0x00cbb3d0 | 0x00f61a9c | fBuoyancyOrganic | 0x3f400000 (f32 0.75) | 0x00d8f3a0 | 関数がない未実装 |
| 8 | 1160 | 0x00cbb430 | 0x00f61aa8 | fBuoyancySkin | 0x3f400000 (f32 0.75) | 0x00d8f3b0 | 関数がない未実装 |
| 9 | 1161 | 0x00cbb490 | 0x00f61ab4 | fBuoyancyWater | 0x00000000 (f32 0.0) | 0x00d8f3c0 | 関数がない未実装 |
| 10 | 1162 | 0x00cbb4f0 | 0x00f61ac0 | fBuoyancyWood | 0x3f800000 (f32 1.0) | 0x00d8f3d0 | 関数がない未実装 |
| 11 | 1163 | 0x00cbb550 | 0x00f61acc | fBuoyancyMultBody | 0x3f800000 (f32 1.0) | 0x00d8f3e0 | 関数がない未実装 |
| 12 | 1164 | 0x00cbb5b0 | 0x00f61ad8 | fBuoyancyMultExtremity | 0xbe99999a (f32 -0.3) | 0x00d8f3f0 | 関数がない未実装 |
| 13 | 1165 | 0x00cbb610 | 0x00f61ae4 | fSubmergedMaxSpeed | 0x40000000 (f32 2.0) | 0x00d8f400 | 関数がない未実装 |
| 14 | 1166 | 0x00cbb670 | 0x00f61af0 | fSubmergedLODDistance | 0x43c00000 (f32 384.0) | 0x00d8f410 | 関数がない未実装 |
| 15 | 1167 | 0x00cbb6d0 | 0x00f61afc | fSubmergedMaxWaterDistance | 0x42400000 (f32 48.0) | 0x00d8f420 | 関数がない未実装 |
| 16 | 1168 | 0x00cbb730 | 0x00f61b08 | fSubmergedLinearDampingH | 0x40000000 (f32 2.0) | 0x00d8f430 | 関数がない未実装 |
| 17 | 1169 | 0x00cbb790 | 0x00f61b14 | fSubmergedLinearDampingV | 0x40800000 (f32 4.0) | 0x00d8f440 | 関数がない未実装 |
| 18 | 1170 | 0x00cbb7f0 | 0x00f61b20 | fSubmergedAngularDamping | 0x3f400000 (f32 0.75) | 0x00d8f450 | 関数がない未実装 |
| 19 | 1171 | 0x00cbb850 | 0x00f61b2c | fSplashSoundHeavy | 0x42480000 (f32 50.0) | 0x00d8f460 | 関数がない未実装 |
| 20 | 1172 | 0x00cbb8b0 | 0x00f61b38 | fSplashSoundMedium | 0x41c80000 (f32 25.0) | 0x00d8f470 | 関数がない未実装 |
| 21 | 1173 | 0x00cbb910 | 0x00f61b44 | fSplashSoundLight | 0x40a00000 (f32 5.0) | 0x00d8f480 | 関数がない未実装 |
| 22 | 1174 | 0x00cbb970 | 0x00f61b50 | fSplashSoundTimer | 0x3e800000 (f32 0.25) | 0x00d8f490 | 関数がない未実装 |
| 23 | 1175 | 0x00cbb9d0 | 0x00f61b5c | fSplashSoundVelocityMult | 0x3d4ccccd (f32 0.05) | 0x00d8f4a0 | 関数がない未実装 |
| 24 | 1176 | 0x00cbba30 | 0x00f61b68 | fSplashSoundOutMult | 0x3f000000 (f32 0.5) | 0x00d8f4b0 | 関数がない未実装 |
| 25 | 1177 | 0x00cbba90 | 0x00f61b74 | sSplashParticles | 0x00defd04 (string ptr → "Effects\waterSplash.NIF") | 0x00d8f4c0 | 関数がない未実装 |

- Frontier for CA-48 (exe-verified this lane, NOT implemented): ledger line 1178, true entry 0x00cbbad0, chain VA 0x00cbbaf0, fSplashScale1, object 0x00f61b80, bits 0x3f800000 (f32 1.0), thunk 0x00d8f4d0, thunk_ok=True, vtable 0x00db3a94.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] PC tests [x] PC transfer + commit — DONE.
- AGGREGATE VERIFICATION: broad static scan = 1,175 GameSetting statics, 1,175 distinct names; CA-46 prefix exact (broad scan and verify.py narrow-scan both prefix-exact, tail 25 == exe rows in VA order); added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits; diff vs CA-46 = 4 changed lines (header counts, [fn(); 1150→1175], registered_count 1150→1175) + pure additions; lib.rs diff = FORTY_SEVENTH_BLOCK_SETTINGS export only. String row: SPLASH_PARTICLES = GameSetting::new(0x00de_fd04, "sSplashParticles") with value_bits assertion (CA-31/32 model).
- PC TELEMETRY before build: RAM free 51.6%, GPU 44.27°C, A: free 108.7 GB, C: free 31.1 GB (floors ≥30 GB OK). Another lane's cargo (fo3_esm, PID 30296, started 13:41) was running — not against w05's fo3_ui; cold-start stagger >1 min respected; still running at commit time (same situation as CA-45/CA-46, which committed).
- PC TESTS (w05 worktree, CARGO_TARGET_DIR=A:\tmp\s2t-w05, CARGO_BUILD_JOBS=3, cargo C:\Users\metal\.cargo\bin\cargo.exe, windowless): **135 passed / 0 failed** (132 unit incl. 2 new forty-seventh-block tests + 1 golden_formulas + 2 golden_real_data + 0 doc-tests) — matches the pre-stated expectation (133 + 2).
- PC TRANSFER + COMMIT: both files scp'd with options inline+quoted; PC-side SHA-256 == VM-side (setting_collection.rs b7e03da02a92f1efb9cbb1efe4bfd02c5cfe5dd1c557da5f3a1328393a7b0518, lib.rs cda204a7a4ca906ad29b5e7e5a6d9b2ed285f601156f651713cdbd2a44ac0416). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **3b3ce99995d80cd7698a02025876be5c1f341346**. No push. Tree clean after commit.
- Rows committed (ledger-S026 lines 1153–1177): fBuoyancyBottle, fBuoyancyCloth, fBuoyancyDirt, fBuoyancyGlass, fBuoyancyGrass, fBuoyancyMetal, fBuoyancyOrganic, fBuoyancySkin, fBuoyancyWater, fBuoyancyWood, fBuoyancyMultBody, fBuoyancyMultExtremity, fSubmergedMaxSpeed, fSubmergedLODDistance, fSubmergedMaxWaterDistance, fSubmergedLinearDampingH, fSubmergedLinearDampingV, fSubmergedAngularDamping, fSplashSoundHeavy, fSplashSoundMedium, fSplashSoundLight, fSplashSoundTimer, fSplashSoundVelocityMult, fSplashSoundOutMult, sSplashParticles.
- Ledger rows flipped: NONE (per brief).
