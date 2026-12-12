# S2-W3-F3BLK-CA-42 status — f3blk frontier, forty-second slice (ledger-S026)

- Lane start: 2026-12-05 13:19 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-41 commit 97c173c4d773ae4e981c7f51c877674dd7969272 (expected HEAD).
- Scope: next 25 initializer rows in VA order starting at exe frontier chain VA 0x00cb82b0 (true entry 0x00cb8290) fCrimeGoldSteal, target crates/fo3_ui/src/setting_collection.rs (new block FORTY_SECOND_BLOCK_SETTINGS), header counts 1,025→1,050, blocks 41→42, +2 tests. Ledger-S026 lines 1028–1052.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane).
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 125 passed / 0 failed (CA-41 baseline 123/0 + 2 new tests).
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] VM tests [x] PC transfer + commit — DONE.
- AGGREGATE VERIFICATION (before testing): first 1,025 entries EXACT prefix of the CA-41 array (static-decl scan 977→1002, prefix exact, 1002 distinct in that scan; initializer list declared 1050); tail = the 25 new block-42 rows matching exe (name+bits) in exe VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits (299 added lines).
- VM VERIFICATION: flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir step2-scratch-ca42/target: FULL fo3_ui suite PASS — **125 passed, 0 failed** (122 unit incl. 2 new forty-second-block tests and 1050-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; CA-41 baseline 123/0, +2 as expected — expectation stated BEFORE running).
- PC TRANSFER + COMMIT: PC process check immediately before transfer/commit found a cargo `test -p fo3_esm` from another lane (not w05's fo3_ui work; w05 tree stayed clean apart from this slice). Both files scp'd with options inline+quoted; PC-side SHA-256 verified equal to VM-side (setting_collection.rs 5cc75fc502716875b3cca04ff75786c90a1ed550bf3b65296bd2f3b8fa70bad8, lib.rs 9d68d9443681fd067e5192a483d704a171fe5b48bf5ade965d382a9ada35eba0). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **6e81fb85f3b425a94ac1d37b54fb1d32077b854a**. No push.
- Rows committed (ledger-S026 lines 1028–1052): fCrimeGoldSteal, iCrimeGoldPickpocket, iCrimeGoldTresspass, iCrimeGoldStealHorse, iCrimeGoldMinValue, fCrimeDispAttack, fCrimeDispMurder, fCrimeDispSteal, fCrimeDispPickpocket, fCrimeDispTresspass, fCrimeDispPersonal, iCrimeDaysInPrisonMod, fMaximumWind, fStatsHealthStartMult, fStatsHealthLevelMult, fPCBaseMagickaMult, fNPCBaseMagickaMult, fPCBaseHealthMult, iTrainingSkills, fTorchLightLevelMorning, fTorchLightLevelNight, fTorchLightLevelInterior, fTrainingCostMult, fPersAdmireAggr, fPersAdmireConf.
- Next frontier row (for CA-43): chain VA 0x00cb8c10 (true entry 0x00cb8bf0, = ledger line 1053 VA) fPersAdmireEner, object 0x00f615a4, bits 0xc0000000 (f32 -2.0), thunk 0x00d8ed00 — exe-verified this lane AND cross-checked against ledger line 1053 (VA matches), NOT implemented.
- Ledger rows flipped: NONE (per brief).
- Base VERIFIED: PC HEAD == 97c173c4d773ae4e981c7f51c877674dd7969272, branch port/s2-w05, tree clean (via ssh-pc.sh at lane start).
- VA CONVENTION OBSERVATION (this span): ledger FUN VAs = TRUE entries; chain working VA = true entry + 0x20 — HOLDS uniformly on all 25 rows (ledger 1028–1052, exeVA == ledgerVA, offset 0) and the frontier row. Strides uniform this span: initializer VA stride 0x60, object stride 0xc, thunk stride 0x10 — NO interleaved non-Setting helper functions found; row identity still pinned by object VA from BOTH initializer push and thunk mov ecx (all thunk_ok=True), never by stride alone.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; all objects vtable 0x00db3a94; buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (+4 = Register 0x00402ef0). No modernization-layer forwarding-thunk row, no string-pointer rows, no row stopped. Exe misspellings preserved byte-exact: "Tresspass" in iCrimeGoldTresspass / fCrimeDispTresspass.
- Type per row from exe: 18 f32 rows + 7 i32 rows (all i-prefixed names are i32).
- 0x53-gate: every name starts 'f' (0x66) or 'i' (0x69) — gate branch never taken for all 25 rows.
- Generation base: step2-scratch-ca41/tree_new, whose two target files' SHA-256 (setting_collection.rs 72f6bd14…, lib.rs 0a4ac633…) match EXACTLY the hashes CA-41 recorded as committed for 97c173c — byte-identical to w05 HEAD.

## Pre-code candidate table (ledger-S026 lines 1028–1052, all verdicts read this lane) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True; VA shown = chain convention = true entry + 0x20; ledger VA = true entry) + per-row tree grep (all "absent" in crates/fo3_ui/src of the CA-41 tree)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|---|
| 1 | 1028 | 0x00cb82b0 | 0x00f61478 | fCrimeGoldSteal | 0x3f000000 (f32 0.5) | 0x00d8eb70 | 関数がない未実装 | absent |
| 2 | 1029 | 0x00cb8310 | 0x00f61484 | iCrimeGoldPickpocket | 0x00000019 (i32 25) | 0x00d8eb80 | 関数がない未実装 | absent |
| 3 | 1030 | 0x00cb8370 | 0x00f61490 | iCrimeGoldTresspass | 0x00000005 (i32 5) | 0x00d8eb90 | 関数がない未実装 | absent |
| 4 | 1031 | 0x00cb83d0 | 0x00f6149c | iCrimeGoldStealHorse | 0x00000019 (i32 25) | 0x00d8eba0 | 関数がない未実装 | absent |
| 5 | 1032 | 0x00cb8430 | 0x00f614a8 | iCrimeGoldMinValue | 0x0000000a (i32 10) | 0x00d8ebb0 | 関数がない未実装 | absent |
| 6 | 1033 | 0x00cb8490 | 0x00f614b4 | fCrimeDispAttack | 0xc1200000 (f32 -10.0) | 0x00d8ebc0 | 関数がない未実装 | absent |
| 7 | 1034 | 0x00cb84f0 | 0x00f614c0 | fCrimeDispMurder | 0xc2480000 (f32 -50.0) | 0x00d8ebd0 | 関数がない未実装 | absent |
| 8 | 1035 | 0x00cb8550 | 0x00f614cc | fCrimeDispSteal | 0xbf000000 (f32 -0.5) | 0x00d8ebe0 | 関数がない未実装 | absent |
| 9 | 1036 | 0x00cb85b0 | 0x00f614d8 | fCrimeDispPickpocket | 0xc1c80000 (f32 -25.0) | 0x00d8ebf0 | 関数がない未実装 | absent |
| 10 | 1037 | 0x00cb8610 | 0x00f614e4 | fCrimeDispTresspass | 0xc1a00000 (f32 -20.0) | 0x00d8ec00 | 関数がない未実装 | absent |
| 11 | 1038 | 0x00cb8670 | 0x00f614f0 | fCrimeDispPersonal | 0x40000000 (f32 2.0) | 0x00d8ec10 | 関数がない未実装 | absent |
| 12 | 1039 | 0x00cb86d0 | 0x00f614fc | iCrimeDaysInPrisonMod | 0x00000064 (i32 100) | 0x00d8ec20 | 関数がない未実装 | absent |
| 13 | 1040 | 0x00cb8730 | 0x00f61508 | fMaximumWind | 0x43800000 (f32 256.0) | 0x00d8ec30 | 関数がない未実装 | absent |
| 14 | 1041 | 0x00cb8790 | 0x00f61514 | fStatsHealthStartMult | 0x3f000000 (f32 0.5) | 0x00d8ec40 | 関数がない未実装 | absent |
| 15 | 1042 | 0x00cb87f0 | 0x00f61520 | fStatsHealthLevelMult | 0x3dcccccd (f32 0.10000000149011612) | 0x00d8ec50 | 関数がない未実装 | absent |
| 16 | 1043 | 0x00cb8850 | 0x00f6152c | fPCBaseMagickaMult | 0x3f000000 (f32 0.5) | 0x00d8ec60 | 関数がない未実装 | absent |
| 17 | 1044 | 0x00cb88b0 | 0x00f61538 | fNPCBaseMagickaMult | 0x3e4ccccd (f32 0.20000000298023224) | 0x00d8ec70 | 関数がない未実装 | absent |
| 18 | 1045 | 0x00cb8910 | 0x00f61544 | fPCBaseHealthMult | 0x40000000 (f32 2.0) | 0x00d8ec80 | 関数がない未実装 | absent |
| 19 | 1046 | 0x00cb8970 | 0x00f61550 | iTrainingSkills | 0x00000005 (i32 5) | 0x00d8ec90 | 関数がない未実装 | absent |
| 20 | 1047 | 0x00cb89d0 | 0x00f6155c | fTorchLightLevelMorning | 0x3f19999a (f32 0.6000000238418579) | 0x00d8eca0 | 関数がない未実装 | absent |
| 21 | 1048 | 0x00cb8a30 | 0x00f61568 | fTorchLightLevelNight | 0x3f99999a (f32 1.2000000476837158) | 0x00d8ecb0 | 関数がない未実装 | absent |
| 22 | 1049 | 0x00cb8a90 | 0x00f61574 | fTorchLightLevelInterior | 0x42200000 (f32 40.0) | 0x00d8ecc0 | 関数がない未実装 | absent |
| 23 | 1050 | 0x00cb8af0 | 0x00f61580 | fTrainingCostMult | 0x3f800000 (f32 1.0) | 0x00d8ecd0 | 関数がない未実装 | absent |
| 24 | 1051 | 0x00cb8b50 | 0x00f6158c | fPersAdmireAggr | 0xc0a00000 (f32 -5.0) | 0x00d8ece0 | 関数がない未実装 | absent |
| 25 | 1052 | 0x00cb8bb0 | 0x00f61598 | fPersAdmireConf | 0x3f800000 (f32 1.0) | 0x00d8ecf0 | 関数がない未実装 | absent |
