# S2-F3BLK-CA-46 status — f3blk frontier, forty-sixth slice (ledger-S026)

- Lane: S2-F3BLK-CA-46, implementation. Start 2026-12-05 13:43 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05.
- Base VERIFIED: PC HEAD == 382927e32ff9886e49e8fab94f97b3bfabd496f8 (CA-45), tree clean, branch port/s2-w05.
- Scope: ledger-S026 lines 1128–1152 (25 rows), new block FORTY_SIXTH_BLOCK_SETTINGS in crates/fo3_ui/src/setting_collection.rs, header counts 1,125→1,150, blocks 45→46, +2 tests. Expected after slice: 1,150 static entries, registered_count()==1150, fo3_ui tests 133 passed / 0 failed (131 + 2 new).
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane). Object VA from BOTH initializer push AND thunk mov ecx (all thunk_ok=True); never stride alone.
- Baseline: ledger-S026 = 1,100 合格 coordinator-measured; CA-45's batch may land during this work taking it to 1,125 — this lane flips NOTHING.
- Generation base: step2-scratch-ca45/tree_new copied to step2-scratch-ca46/tree_new; its two target files' SHA-256 (setting_collection.rs 772ae519…, lib.rs 71477df0…) match EXACTLY the hashes CA-45 recorded as committed for 382927e — byte-identical to w05 HEAD.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; all objects vtable 0x00db3a94; buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0]. NO modernization-layer forwarding-thunk row in lines 1128–1152, no string-pointer rows. Type split COUNTED FROM EXE: 24 f32 + 1 i32 (iPCStartSpellSkillLevel) + 0 string. Row 1 matches the CA-45/RA-CA-45 frontier exactly (fRepairSkillMax, object 0x00f61928, bits 0x41100000, thunk 0x00d8f1b0, chain VA 0x00cba830, true entry 0x00cba810).
- Tree grep notes: fRepairSkillMax (settings.rs:76), fEnchantmentPointsMult / fEnchantmentEffectPointsMult (settings.rs:68-69, barter.rs formula lookups) appear ONLY as UiSettings STATIC_FLOAT_DEFAULTS entries / formula uses — NOT Setting initializers (same precedent as fRepairSkillBase in CA-45). All 25 initializers absent from setting_collection.rs.

## Candidate table (ledger-S026 lines 1128–1152; VA shown = chain convention = true entry + 0x20; ledger VA = true entry)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict |
|---|---|---|---|---|---|---|---|
| 1 | 1128 | 0x00cba830 | 0x00f61928 | fRepairSkillMax | 0x41100000 (f32 9.0) | 0x00d8f1b0 | 関数がない未実装 |
| 2 | 1129 | 0x00cba890 | 0x00f61934 | fItemRepairCostMult | 0x3f800000 (f32 1.0) | 0x00d8f1c0 | 関数がない未実装 |
| 3 | 1130 | 0x00cba8f0 | 0x00f61940 | fRechargeGoldMult | 0x40000000 (f32 2.0) | 0x00d8f1d0 | 関数がない未実装 |
| 4 | 1131 | 0x00cba950 | 0x00f6194c | fPotionMortPestleMult | 0x3e800000 (f32 0.25) | 0x00d8f1e0 | 関数がない未実装 |
| 5 | 1132 | 0x00cba9b0 | 0x00f61958 | fPotionT1MagMult | 0x40200000 (f32 2.5) | 0x00d8f1f0 | 関数がない未実装 |
| 6 | 1133 | 0x00cbaa10 | 0x00f61964 | fPotionT1RetMagMult | 0x3ba3d70a (f32 0.005) | 0x00d8f200 | 関数がない未実装 |
| 7 | 1134 | 0x00cbaa70 | 0x00f61970 | fPotionT1RetDurMult | 0x3b449ba6 (f32 0.003) | 0x00d8f210 | 関数がない未実装 |
| 8 | 1135 | 0x00cbaad0 | 0x00f6197c | fPotionT1CalMagMult | 0x3b656042 (f32 0.0035) | 0x00d8f220 | 関数がない未実装 |
| 9 | 1136 | 0x00cbab30 | 0x00f61988 | fPotionT1CalDurMult | 0x3b23d70a (f32 0.0025) | 0x00d8f230 | 関数がない未実装 |
| 10 | 1137 | 0x00cbab90 | 0x00f61994 | fPotionT1AleMagMult | 0xbc23d70a (f32 -0.01) | 0x00d8f240 | 関数がない未実装 |
| 11 | 1138 | 0x00cbabf0 | 0x00f619a0 | fPotionT1AleDurMult | 0xbc23d70a (f32 -0.01) | 0x00d8f250 | 関数がない未実装 |
| 12 | 1139 | 0x00cbac50 | 0x00f619ac | fPotionT2RetDurMult | 0x3b656042 (f32 0.0035) | 0x00d8f260 | 関数がない未実装 |
| 13 | 1140 | 0x00cbacb0 | 0x00f619b8 | fPotionT2CalDurMult | 0x3b23d70a (f32 0.0025) | 0x00d8f270 | 関数がない未実装 |
| 14 | 1141 | 0x00cbad10 | 0x00f619c4 | fPotionT2AleDurMult | 0xbca3d70a (f32 -0.02) | 0x00d8f280 | 関数がない未実装 |
| 15 | 1142 | 0x00cbad70 | 0x00f619d0 | fPotionT3RetMagMult | 0x3ba3d70a (f32 0.005) | 0x00d8f290 | 関数がない未実装 |
| 16 | 1143 | 0x00cbadd0 | 0x00f619dc | fPotionT3CalMagMult | 0x3b449ba6 (f32 0.003) | 0x00d8f2a0 | 関数がない未実装 |
| 17 | 1144 | 0x00cbae30 | 0x00f619e8 | fPotionT3AleMagMult | 0xbc23d70a (f32 -0.01) | 0x00d8f2b0 | 関数がない未実装 |
| 18 | 1145 | 0x00cbae90 | 0x00f619f4 | fPotionGoldValueMult | 0x3f800000 (f32 1.0) | 0x00d8f2c0 | 関数がない未実装 |
| 19 | 1146 | 0x00cbaef0 | 0x00f61a00 | fDetectionNightEyeBonus | 0x40400000 (f32 3.0) | 0x00d8f2d0 | 関数がない未実装 |
| 20 | 1147 | 0x00cbaf50 | 0x00f61a0c | fTorchEvaluationTimer | 0x40a00000 (f32 5.0) | 0x00d8f2e0 | 関数がない未実装 |
| 21 | 1148 | 0x00cbafb0 | 0x00f61a18 | fEnchantmentPointsMult | 0x3ecccccd (f32 0.4) | 0x00d8f2f0 | 関数がない未実装 |
| 22 | 1149 | 0x00cbb010 | 0x00f61a24 | fEnchantmentEffectPointsMult | 0x3ecccccd (f32 0.4) | 0x00d8f300 | 関数がない未実装 |
| 23 | 1150 | 0x00cbb070 | 0x00f61a30 | iPCStartSpellSkillLevel | 0x0000001e (i32 30) | 0x00d8f310 | 関数がない未実装 |
| 24 | 1151 | 0x00cbb0d0 | 0x00f61a3c | fBuoyancyStone | 0xbf400000 (f32 -0.75) | 0x00d8f320 | 関数がない未実装 |
| 25 | 1152 | 0x00cbb130 | 0x00f61a48 | fBuoyancySodaCan | 0x3f400000 (f32 0.75) | 0x00d8f330 | 関数がない未実装 |

- Frontier for CA-47 (exe-verified this lane, NOT implemented): ledger line 1153, true entry 0x00cbb170, chain VA 0x00cbb190, fBuoyancyBottle, object 0x00f61a54, bits 0x3f400000 (f32 0.75), thunk 0x00d8f340, thunk_ok=True, vtable 0x00db3a94.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] PC tests [x] PC transfer + commit — DONE.
- AGGREGATE VERIFICATION: broad static scan = 1,150 GameSetting statics, 1,150 distinct names; CA-45 prefix exact (verify.py narrow-scan 1077→1102, prefix exact, tail 25 == exe rows in VA order); added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits; diff vs CA-45 = 4 changed lines (header counts, [fn(); 1125→1150], registered_count 1125→1150) + pure additions; lib.rs diff = FORTY_SIXTH_BLOCK_SETTINGS export only.
- PC TELEMETRY before build: RAM free 50.7%, GPU 44.61°C, A: free 109 GB, C: free 31.1 GB (floors ≥30 GB OK). Another lane's cargo (fo3_esm, PID 30296, started 13:41) was running — not against w05's fo3_ui; cold-start stagger >1 min respected; still running at commit time (same situation as CA-45, which committed).
- PC TESTS (w05 worktree, CARGO_TARGET_DIR=A:\tmp\s2t-w05, CARGO_BUILD_JOBS=3, cargo C:\Users\metal\.cargo\bin\cargo.exe, windowless): **133 passed / 0 failed** (130 unit incl. 2 new forty-sixth-block tests + 1 golden_formulas + 2 golden_real_data + 0 doc-tests) — matches the pre-stated expectation (131 + 2).
- PC TRANSFER + COMMIT: both files scp'd with options inline+quoted; PC-side SHA-256 == VM-side (setting_collection.rs ccaba9ec6a8ac46a8b5c3eda32b79a9186dd090ba2cf1be8b4c3eb075dd8c9c0, lib.rs bd29bb17a7b11b382532df4c6695dd362e030a4b3798668ef768eb0e306446f1). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **70a71c5bb0f4ec9c18923c735abe979388a857cc**. No push. Tree clean after commit.
- Rows committed (ledger-S026 lines 1128–1152): fRepairSkillMax, fItemRepairCostMult, fRechargeGoldMult, fPotionMortPestleMult, fPotionT1MagMult, fPotionT1RetMagMult, fPotionT1RetDurMult, fPotionT1CalMagMult, fPotionT1CalDurMult, fPotionT1AleMagMult, fPotionT1AleDurMult, fPotionT2RetDurMult, fPotionT2CalDurMult, fPotionT2AleDurMult, fPotionT3RetMagMult, fPotionT3CalMagMult, fPotionT3AleMagMult, fPotionGoldValueMult, fDetectionNightEyeBonus, fTorchEvaluationTimer, fEnchantmentPointsMult, fEnchantmentEffectPointsMult, iPCStartSpellSkillLevel, fBuoyancyStone, fBuoyancySodaCan.
- Ledger rows flipped: NONE (per brief).
