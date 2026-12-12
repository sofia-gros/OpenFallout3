# S2-F3BLK-CA-49 status — f3blk frontier, forty-ninth slice (ledger-S026)

- Lane: S2-F3BLK-CA-49, implementation. Start 2026-12-05 13:50 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05.
- Base VERIFIED: PC HEAD == 785349e6d6e785075e28117beba43afa3d00a581 (CA-48), tree clean, branch port/s2-w05.
- Scope: ledger-S026 lines 1203–1227 (25 rows), new block FORTY_NINTH_BLOCK_SETTINGS in crates/fo3_ui/src/setting_collection.rs, header counts 1,200→1,225, blocks 48→49, +2 tests. Expected after slice: 1,225 static entries, registered_count()==1225, fo3_ui tests 139 passed / 0 failed (137 + 2 new).
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane). Object VA from BOTH initializer push AND thunk mov ecx (all thunk_ok=True); never stride alone.
- Baseline: ledger-S026 合格 count moving under batch lanes (1,150 → 1,175 as CA-47's batch lands) — this lane flips NOTHING.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; all objects vtable 0x00db3a94; buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0]. NO modernization-layer forwarding-thunk row in lines 1203–1227. Type split COUNTED FROM EXE: 15 f32 + 10 i32 + 0 string-pointer. Row 1 matches the CA-48 frontier exactly (fPainDelay, object 0x00f61cac, bits 0x3fc00000, thunk 0x00d8f660, chain VA 0x00cbc450, true entry 0x00cbc430). None of the 25 names appears in settings.rs STATIC_FLOAT_DEFAULTS (checked on PC, both fo3_ui and fo3_combat settings.rs: no hits).

## Candidate table (ledger-S026 lines 1203–1227; VA shown = chain convention = true entry + 0x20; ledger VA = true entry)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict |
|---|---|---|---|---|---|---|---|
| 1 | 1203 | 0x00cbc450 | 0x00f61cac | fPainDelay | 0x3fc00000 (f32 1.5) | 0x00d8f660 | 関数がない未実装 |
| 2 | 1204 | 0x00cbc4b0 | 0x00f61cb8 | fRumblePainTime | 0x3f000000 (f32 0.5) | 0x00d8f670 | 関数がない未実装 |
| 3 | 1205 | 0x00cbc510 | 0x00f61cc4 | fRumblePainStrength | 0x3f400000 (f32 0.75) | 0x00d8f680 | 関数がない未実装 |
| 4 | 1206 | 0x00cbc570 | 0x00f61cd0 | fRumbleStruckTime | 0x3e99999a (f32 0.3) | 0x00d8f690 | 関数がない未実装 |
| 5 | 1207 | 0x00cbc5d0 | 0x00f61cdc | fRumbleStruckStrength | 0x3f400000 (f32 0.75) | 0x00d8f6a0 | 関数がない未実装 |
| 6 | 1208 | 0x00cbc630 | 0x00f61ce8 | fRumbleBlockTime | 0x3e99999a (f32 0.3) | 0x00d8f6b0 | 関数がない未実装 |
| 7 | 1209 | 0x00cbc690 | 0x00f61cf4 | fRumbleBlockStrength | 0x3f000000 (f32 0.5) | 0x00d8f6c0 | 関数がない未実装 |
| 8 | 1210 | 0x00cbc6f0 | 0x00f61d00 | fRumbleHitBlockedTime | 0x3e99999a (f32 0.3) | 0x00d8f6d0 | 関数がない未実装 |
| 9 | 1211 | 0x00cbc750 | 0x00f61d0c | fRumbleHitBlockedStrength | 0x3f800000 (f32 1.0) | 0x00d8f6e0 | 関数がない未実装 |
| 10 | 1212 | 0x00cbc7b0 | 0x00f61d18 | fRumbleHitTime | 0x3e99999a (f32 0.3) | 0x00d8f6f0 | 関数がない未実装 |
| 11 | 1213 | 0x00cbc810 | 0x00f61d24 | fRumbleHitStrength | 0x3f000000 (f32 0.5) | 0x00d8f700 | 関数がない未実装 |
| 12 | 1214 | 0x00cbc870 | 0x00f61d30 | fRumbleShakeRadiusMult | 0x3f800000 (f32 1.0) | 0x00d8f710 | 関数がない未実装 |
| 13 | 1215 | 0x00cbc8d0 | 0x00f61d3c | fRumbleShakeTimeMult | 0x3f800000 (f32 1.0) | 0x00d8f720 | 関数がない未実装 |
| 14 | 1216 | 0x00cbc930 | 0x00f61d48 | iClassAcrobat | 0x000237a8 (i32 145320) | 0x00d8f730 | 関数がない未実装 |
| 15 | 1217 | 0x00cbc990 | 0x00f61d54 | iClassAgent | 0x00023792 (i32 145298) | 0x00d8f740 | 関数がない未実装 |
| 16 | 1218 | 0x00cbc9f0 | 0x00f61d60 | iClassAssassin | 0x00023793 (i32 145299) | 0x00d8f750 | 関数がない未実装 |
| 17 | 1219 | 0x00cbca50 | 0x00f61d6c | iClassPilgrim | 0x00000832 (i32 2098) | 0x00d8f760 | 関数がない未実装 |
| 18 | 1220 | 0x00cbcab0 | 0x00f61d78 | iClassKnight | 0x00000836 (i32 2102) | 0x00d8f770 | 関数がない未実装 |
| 19 | 1221 | 0x00cbcb10 | 0x00f61d84 | iClassHealer | 0x00000910 (i32 2320) | 0x00d8f780 | 関数がない未実装 |
| 20 | 1222 | 0x00cbcb70 | 0x00f61d90 | iClassMage | 0x000105d6 (i32 67030) | 0x00d8f790 | 関数がない未実装 |
| 21 | 1223 | 0x00cbcbd0 | 0x00f61d9c | iClassBard | 0x0001c824 (i32 116772) | 0x00d8f7a0 | 関数がない未実装 |
| 22 | 1224 | 0x00cbcc30 | 0x00f61da8 | iPlayerCustomClass | 0x00022843 (i32 141379) | 0x00d8f7b0 | 関数がない未実装 |
| 23 | 1225 | 0x00cbcc90 | 0x00f61db4 | iClassPriest | 0x00023785 (i32 145285) | 0x00d8f7c0 | 関数がない未実装 |
| 24 | 1226 | 0x00cbccf0 | 0x00f61dc0 | iClassWarrior | 0x00023787 (i32 145287) | 0x00d8f7d0 | 関数がない未実装 |
| 25 | 1227 | 0x00cbcd50 | 0x00f61dcc | iClassBarbarian | 0x00023788 (i32 145288) | 0x00d8f7e0 | 関数がない未実装 |

- Frontier for CA-50 (exe-verified this lane, NOT implemented): ledger line 1228, true entry 0x00cbcd90, chain VA 0x00cbcdb0, iClassCrusader, object 0x00f61dd8, bits 0x00023789 (i32 145289), thunk 0x00d8f7f0, thunk_ok=True, vtable 0x00db3a94.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] PC tests [x] PC transfer + commit — DONE.
- AGGREGATE VERIFICATION: CA-48 prefix exact; tail 25 == exe rows in VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits; diff vs CA-48 = 4 changed lines in setting_collection.rs (header counts, [fn(); 1200→1225], registered_count 1200→1225) + pure additions; lib.rs diff = FORTY_NINTH_BLOCK_SETTINGS export only.
- PC TELEMETRY before build: RAM free 50.3%, GPU 43.96°C, A: free 108.4 GB, C: free 31.1 GB (floors ≥30 GB OK). A cargo/rustc pair seen at first check had finished before transfer; none running at commit time.
- PC TESTS (w05 worktree, CARGO_TARGET_DIR=A:\tmp\s2t-w05, CARGO_BUILD_JOBS=3, cargo C:\Users\metal\.cargo\bin\cargo.exe, windowless): **139 passed / 0 failed** (136 unit incl. 2 new forty-ninth-block tests + 1 golden_formulas + 2 golden_real_data + 0 doc-tests) — matches the pre-stated expectation (137 + 2).
- PC TRANSFER + COMMIT: both files scp'd with options inline+quoted; PC-side SHA-256 == VM-side (setting_collection.rs 651a20972aae7ea2e99261bad41126051ffb09bfef6cd73880404b5a2dc71d3e, lib.rs 9193e87b45497e853e45d295fb5d0c5edf4b7294b18bcf92f778a7c897317295). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **376ae2a13b3c0e295de7f77d8f051c53e8d8bc5c**. No push. Tree clean after commit.
- Rows committed (ledger-S026 lines 1203–1227): fPainDelay, fRumblePainTime, fRumblePainStrength, fRumbleStruckTime, fRumbleStruckStrength, fRumbleBlockTime, fRumbleBlockStrength, fRumbleHitBlockedTime, fRumbleHitBlockedStrength, fRumbleHitTime, fRumbleHitStrength, fRumbleShakeRadiusMult, fRumbleShakeTimeMult, iClassAcrobat, iClassAgent, iClassAssassin, iClassPilgrim, iClassKnight, iClassHealer, iClassMage, iClassBard, iPlayerCustomClass, iClassPriest, iClassWarrior, iClassBarbarian.
- Ledger rows flipped: NONE (per brief).
