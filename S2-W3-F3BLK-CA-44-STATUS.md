# S2-W3-F3BLK-CA-44 status — f3blk frontier, forty-fourth slice (ledger-S026)

- Lane start: 2026-12-05 13:31 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-43 commit 766fb0cc1b590cad5a7349549219e40544206ba9 (expected HEAD).
- Scope: next 25 initializer rows in VA order starting at exe frontier chain VA 0x00cb9570 (true entry 0x00cb9550) fPersBoastResp, target crates/fo3_ui/src/setting_collection.rs (new block FORTY_FOURTH_BLOCK_SETTINGS), header counts 1,075→1,100, blocks 43→44, +2 tests. Ledger-S026 lines 1078–1102.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane).
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 129 passed / 0 failed (CA-43 baseline 127/0 + 2 new tests).
- Base VERIFIED: PC HEAD == 766fb0cc1b590cad5a7349549219e40544206ba9, branch port/s2-w05, tree clean (via ssh-pc.sh at lane start).
- Generation base: step2-scratch-ca43/tree_new copied to step2-scratch-ca44/tree_new; its two target files' SHA-256 (setting_collection.rs 14963e9b…, lib.rs 080c079d…) match EXACTLY the hashes CA-43 recorded as committed for 766fb0c — byte-identical to w05 HEAD.
- NOTE: CA-43 caught a ledger prose label error at line 1056 (out-of-stride object/thunk labels); per brief the EXE governs — this lane's audit extracts object VA and thunk VA from the disassembly AT each ledger VA (initializer push + thunk mov ecx), never from ledger labels or stride.
- AGGREGATE VERIFICATION (before testing): first 1,075 entries EXACT prefix of the CA-43 array (static-decl scan 1027→1052, prefix exact, 1052 distinct); tail = the 25 new block-44 rows matching exe (name+bits) in exe VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits; file diff vs CA-43 = 4 changed lines (header counts, [fn(); 1075→1100], registered_count 1075→1100) + pure additions; lib.rs diff = FORTY_FOURTH_BLOCK_SETTINGS export only.
- VM VERIFICATION: flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir step2-scratch-ca44/target: FULL fo3_ui suite PASS — **129 passed, 0 failed** (126 unit incl. 2 new forty-fourth-block tests and 1100-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; CA-43 baseline 127/0, +2 as expected — expectation stated BEFORE running).
- PC TRANSFER + COMMIT: PC process check immediately before transfer/commit found a cargo `test -p fo3_esm` from another lane (PID 30364, not w05's fo3_ui work; w05 tree stayed clean apart from this slice). Both files scp'd with options inline+quoted; PC-side SHA-256 verified equal to VM-side (setting_collection.rs 8e92e147ff6016bbba86979aa38876831c6ccc957cae0c6b5c8f1fd6e17be2f5, lib.rs bef65a67601d9f2d4befd9e34e1e9bce590a87422b2af9d760009d87cbe483ab). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **60fc8223f9cb6f21586870f3ba63ae0b3642d3e4**. No push.
- Rows committed (ledger-S026 lines 1078–1102): fPersBoastResp, fPersBoastStre, fPersBoastIntel, fPersBoastWillp, fPersBoastPers, iPersuasionPower1, iPersuasionPower2, iPersuasionPower3, iPersuasionAngleMin, iPersuasionAngleMax, iPersuasionBribeGold, iPersuasionDemandGold, iPersuasionOuter, iPersuasionMiddle, iPersuasionInner, iPersuasionDemandDisposition, fDetectionTimerSetting, iDeathDropWeaponChance, fSpeechCraftBase, fSpeechCraftMult, fBribeBase, fBribeMult, fDemandBase, fDemandMult, fPersuasionShape.
- Next frontier row (for CA-45): chain VA 0x00cb9ed0 (true entry 0x00cb9eb0, = ledger line 1103 VA) fPersuasionMinDispostion, object 0x00f617fc, bits 0x40a00000 (f32 5.0), thunk 0x00d8f020 — exe-verified this lane AND cross-checked against ledger line 1103 (VA matches), NOT implemented. NOTE: the name carries the exe's own misspelling "Dispostion" (byte-exact from .rdata) — CA-45 must keep it as-is.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] VM tests [x] PC transfer + commit — DONE.
- Ledger rows flipped: NONE (per brief).

## Pre-code candidate table (ledger-S026 lines 1078–1102, all verdicts read this lane) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True; VA shown = chain convention = true entry + 0x20; ledger VA = true entry) + per-row tree grep (all "absent" in crates/fo3_ui/src of the CA-43 tree)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|---|
| 1 | 1078 | 0x00cb9570 | 0x00f616d0 | fPersBoastResp | 0x3f800000 (f32 1.0) | 0x00d8ee90 | 関数がない未実装 | absent |
| 2 | 1079 | 0x00cb95d0 | 0x00f616dc | fPersBoastStre | 0x3f800000 (f32 1.0) | 0x00d8eea0 | 関数がない未実装 | absent |
| 3 | 1080 | 0x00cb9630 | 0x00f616e8 | fPersBoastIntel | 0x40000000 (f32 2.0) | 0x00d8eeb0 | 関数がない未実装 | absent |
| 4 | 1081 | 0x00cb9690 | 0x00f616f4 | fPersBoastWillp | 0xbf800000 (f32 -1.0) | 0x00d8eec0 | 関数がない未実装 | absent |
| 5 | 1082 | 0x00cb96f0 | 0x00f61700 | fPersBoastPers | 0xc0000000 (f32 -2.0) | 0x00d8eed0 | 関数がない未実装 | absent |
| 6 | 1083 | 0x00cb9750 | 0x00f6170c | iPersuasionPower1 | 0x00000005 (i32 5) | 0x00d8eee0 | 関数がない未実装 | absent |
| 7 | 1084 | 0x00cb97b0 | 0x00f61718 | iPersuasionPower2 | 0x00000014 (i32 20) | 0x00d8eef0 | 関数がない未実装 | absent |
| 8 | 1085 | 0x00cb9810 | 0x00f61724 | iPersuasionPower3 | 0x00000028 (i32 40) | 0x00d8ef00 | 関数がない未実装 | absent |
| 9 | 1086 | 0x00cb9870 | 0x00f61730 | iPersuasionAngleMin | 0x0000000a (i32 10) | 0x00d8ef10 | 関数がない未実装 | absent |
| 10 | 1087 | 0x00cb98d0 | 0x00f6173c | iPersuasionAngleMax | 0x0000005a (i32 90) | 0x00d8ef20 | 関数がない未実装 | absent |
| 11 | 1088 | 0x00cb9930 | 0x00f61748 | iPersuasionBribeGold | 0x0000000a (i32 10) | 0x00d8ef30 | 関数がない未実装 | absent |
| 12 | 1089 | 0x00cb9990 | 0x00f61754 | iPersuasionDemandGold | 0x0000000a (i32 10) | 0x00d8ef40 | 関数がない未実装 | absent |
| 13 | 1090 | 0x00cb99f0 | 0x00f61760 | iPersuasionOuter | 0x00000032 (i32 50) | 0x00d8ef50 | 関数がない未実装 | absent |
| 14 | 1091 | 0x00cb9a50 | 0x00f6176c | iPersuasionMiddle | 0x00000019 (i32 25) | 0x00d8ef60 | 関数がない未実装 | absent |
| 15 | 1092 | 0x00cb9ab0 | 0x00f61778 | iPersuasionInner | 0x0000000f (i32 15) | 0x00d8ef70 | 関数がない未実装 | absent |
| 16 | 1093 | 0x00cb9b10 | 0x00f61784 | iPersuasionDemandDisposition | 0xfffffffe (i32 -2) | 0x00d8ef80 | 関数がない未実装 | absent |
| 17 | 1094 | 0x00cb9b70 | 0x00f61790 | fDetectionTimerSetting | 0x3e99999a (f32 0.3) | 0x00d8ef90 | 関数がない未実装 | absent |
| 18 | 1095 | 0x00cb9bd0 | 0x00f6179c | iDeathDropWeaponChance | 0x00000000 (i32 0) | 0x00d8efa0 | 関数がない未実装 | absent |
| 19 | 1096 | 0x00cb9c30 | 0x00f617a8 | fSpeechCraftBase | 0x42c80000 (f32 100.0) | 0x00d8efb0 | 関数がない未実装 | absent |
| 20 | 1097 | 0x00cb9c90 | 0x00f617b4 | fSpeechCraftMult | 0x3f800000 (f32 1.0) | 0x00d8efc0 | 関数がない未実装 | absent |
| 21 | 1098 | 0x00cb9cf0 | 0x00f617c0 | fBribeBase | 0x41200000 (f32 10.0) | 0x00d8efd0 | 関数がない未実装 | absent |
| 22 | 1099 | 0x00cb9d50 | 0x00f617cc | fBribeMult | 0x3e99999a (f32 0.3) | 0x00d8efe0 | 関数がない未実装 | absent |
| 23 | 1100 | 0x00cb9db0 | 0x00f617d8 | fDemandBase | 0x41200000 (f32 10.0) | 0x00d8eff0 | 関数がない未実装 | absent |
| 24 | 1101 | 0x00cb9e10 | 0x00f617e4 | fDemandMult | 0x3e99999a (f32 0.3) | 0x00d8f000 | 関数がない未実装 | absent |
| 25 | 1102 | 0x00cb9e70 | 0x00f617f0 | fPersuasionShape | 0x41200000 (f32 10.0) | 0x00d8f010 | 関数がない未実装 | absent |

- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; all objects vtable 0x00db3a94; buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (+4 = Register 0x00402ef0). No modernization-layer forwarding-thunk row, no string-pointer rows, no row stopped. Row 1 matches CA-43's recorded frontier exactly (fPersBoastResp, object 0x00f616d0, bits 0x3f800000, thunk 0x00d8ee90).
- Type split COUNTED FROM THE EXE by this lane: 13 f32 rows + 12 i32 rows + 0 string rows (first name byte 0x66='f' → f32, 0x69='i' → i32; no 0x53-gate string rows).
- VA CONVENTION: ledger FUN VAs = TRUE entries; chain working VA = true entry + 0x20 — HOLDS on all 25 rows (exeVA == ledgerVA). Strides uniform: initializer 0x60, object 0xc, thunk 0x10; identity pinned by object VA from both push and mov ecx, never stride alone. No ledger prose label error found in this slice (all exe-extracted object/thunk VAs are uniform-stride consistent).
