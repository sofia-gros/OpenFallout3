# S2-W3-F3BLK-CA-41 status — f3blk frontier, forty-first slice (ledger-S026)

- Lane start: 2026-12-05 13:10 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-40 commit 0ad48697fbaa0012b08f67a3f2fd5630918fd8d1 (expected HEAD).
- Scope: next 25 initializer rows in VA order starting at exe frontier chain VA 0x00cb7950 (true entry 0x00cb7930) fBarterHaggleCurve, target crates/fo3_ui/src/setting_collection.rs (new block FORTY_FIRST_BLOCK_SETTINGS), header counts 1,000→1,025, blocks 40→41, +2 tests. Expected ledger-S026 lines 1003–1027.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane).
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 123 passed / 0 failed (CA-40 baseline 121/0 + 2 new tests).
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] VM tests [x] PC transfer + commit — DONE.
- Base VERIFIED: PC HEAD == 0ad48697fbaa0012b08f67a3f2fd5630918fd8d1, branch port/s2-w05, tree clean (via ssh-pc.sh at lane start).
- VA CONVENTION OBSERVATION (this span): ledger FUN VAs = TRUE entries; chain working VA = true entry + 0x20 — HOLDS uniformly on all 25 rows (ledger 1003–1027, exeVA == ledgerVA, offset 0) and the frontier row. Strides uniform this span: initializer VA stride 0x60, object stride 0xc, thunk stride 0x10 — NO interleaved non-Setting helper functions found; row identity still pinned by object VA from BOTH initializer push and thunk mov ecx (all thunk_ok=True), never by stride alone.
- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; all objects vtable 0x00db3a94; buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (+4 = Register 0x00402ef0). No modernization-layer forwarding-thunk row, no string-pointer rows, no row stopped.
- Type per row from exe: 10 f32 rows + 15 i32 rows (all i-prefixed names are i32; #3 iBarterDispositionPenalty=-1, #4 iPerkExtraBarterGoldMaster=200).
- 0x53-gate: every name starts 'f' (0x66) or 'i' (0x69) — gate branch never taken for all 25 rows.
- Generation base: step2-scratch-ca40/tree_new, whose two target files' SHA-256 (setting_collection.rs 54cd4bdf…, lib.rs fe3824b3…) match EXACTLY the hashes CA-40 recorded as committed for 0ad4869 — byte-identical to w05 HEAD.
- AGGREGATE VERIFICATION (before testing): first 1,000 entries EXACT prefix of the CA-40 array (static-decl scan 952→977, prefix exact, 977 distinct in that scan; initializer list declared 1025, 1025 distinct); tail = the 25 new block-41 rows matching exe (name+bits) in exe VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits.
- VM VERIFICATION: flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir step2-scratch-ca41/target: FULL fo3_ui suite PASS — **123 passed, 0 failed** (120 unit incl. 2 new forty-first-block tests and 1025-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; CA-40 baseline 121/0, +2 as expected — expectation stated BEFORE running).
- PC TRANSFER + COMMIT: PC process check immediately before transfer found a cargo `test -p fo3_esm` from another lane (not w05's fo3_ui work; w05 tree stayed clean throughout). Both files scp'd with options inline+quoted; PC-side SHA-256 verified equal to VM-side (setting_collection.rs 72f6bd148a2e64970103ec09a7686e19cf778f8ee8d84347f59a026c694054ea, lib.rs 0a4ac633e7440a35e9681899efbc73839c1683b2293fb384019c62950005eeb7). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **97c173c4d773ae4e981c7f51c877674dd7969272**. No push.
- Next frontier row: chain VA 0x00cb82b0 (true entry 0x00cb8290, = ledger line 1028 VA) fCrimeGoldSteal, object 0x00f61478, bits 0x3f000000 (f32 0.5), thunk 0x00d8eb70 — exe-verified this lane AND cross-checked against ledger line 1028 (VA matches), NOT implemented.
- Ledger rows flipped: NONE (per brief).

## Pre-code candidate table (ledger-S026 lines 1003–1027, all verdicts read this lane) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True; VA shown = chain convention = true entry + 0x20; ledger VA = true entry)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict |
|---|---|---|---|---|---|---|---|
| 1 | 1003 | 0x00cb7950 | 0x00f6134c | fBarterHaggleCurve | 0x3f800000 (f32 1.0) | 0x00d8e9e0 | 関数がない未実装 |
| 2 | 1004 | 0x00cb79b0 | 0x00f61358 | fBarterDispositionMod | 0x3c23d70a (f32 0.009999999776482582) | 0x00d8e9f0 | 関数がない未実装 |
| 3 | 1005 | 0x00cb7a10 | 0x00f61364 | iBarterDispositionPenalty | 0xffffffff (i32 -1) | 0x00d8ea00 | 関数がない未実装 |
| 4 | 1006 | 0x00cb7a70 | 0x00f61370 | iPerkExtraBarterGoldMaster | 0x000000c8 (i32 200) | 0x00d8ea10 | 関数がない未実装 |
| 5 | 1007 | 0x00cb7ad0 | 0x00f6137c | fPerkAthleticsNoviceFatigueMult | 0x3f800000 (f32 1.0) | 0x00d8ea20 | 関数がない未実装 |
| 6 | 1008 | 0x00cb7b30 | 0x00f61388 | fPerkAthleticsApprenticeFatigueMult | 0x3f400000 (f32 0.75) | 0x00d8ea30 | 関数がない未実装 |
| 7 | 1009 | 0x00cb7b90 | 0x00f61394 | fPerkAthleticsJourneymanFatigueMult | 0x3f000000 (f32 0.5) | 0x00d8ea40 | 関数がない未実装 |
| 8 | 1010 | 0x00cb7bf0 | 0x00f613a0 | fPerkAthleticsExpertFatigueMult | 0x3e800000 (f32 0.25) | 0x00d8ea50 | 関数がない未実装 |
| 9 | 1011 | 0x00cb7c50 | 0x00f613ac | fPerkAthleticsMasterFatigueMult | 0x00000000 (f32 0.0) | 0x00d8ea60 | 関数がない未実装 |
| 10 | 1012 | 0x00cb7cb0 | 0x00f613b8 | iLevelUpSkillCount | 0x0000000a (i32 10) | 0x00d8ea70 | 関数がない未実装 |
| 11 | 1013 | 0x00cb7d10 | 0x00f613c4 | iLevelUp01Mult | 0x00000002 (i32 2) | 0x00d8ea80 | 関数がない未実装 |
| 12 | 1014 | 0x00cb7d70 | 0x00f613d0 | iLevelUp02Mult | 0x00000002 (i32 2) | 0x00d8ea90 | 関数がない未実装 |
| 13 | 1015 | 0x00cb7dd0 | 0x00f613dc | iLevelUp03Mult | 0x00000002 (i32 2) | 0x00d8eaa0 | 関数がない未実装 |
| 14 | 1016 | 0x00cb7e30 | 0x00f613e8 | iLevelUp04Mult | 0x00000002 (i32 2) | 0x00d8eab0 | 関数がない未実装 |
| 15 | 1017 | 0x00cb7e90 | 0x00f613f4 | iLevelUp05Mult | 0x00000003 (i32 3) | 0x00d8eac0 | 関数がない未実装 |
| 16 | 1018 | 0x00cb7ef0 | 0x00f61400 | iLevelUp06Mult | 0x00000003 (i32 3) | 0x00d8ead0 | 関数がない未実装 |
| 17 | 1019 | 0x00cb7f50 | 0x00f6140c | iLevelUp07Mult | 0x00000003 (i32 3) | 0x00d8eae0 | 関数がない未実装 |
| 18 | 1020 | 0x00cb7fb0 | 0x00f61418 | iLevelUp08Mult | 0x00000004 (i32 4) | 0x00d8eaf0 | 関数がない未実装 |
| 19 | 1021 | 0x00cb8010 | 0x00f61424 | iLevelUp09Mult | 0x00000004 (i32 4) | 0x00d8eb00 | 関数がない未実装 |
| 20 | 1022 | 0x00cb8070 | 0x00f61430 | iLevelUp10Mult | 0x00000005 (i32 5) | 0x00d8eb10 | 関数がない未実装 |
| 21 | 1023 | 0x00cb80d0 | 0x00f6143c | fSkillUseSpecMult | 0x3f400000 (f32 0.75) | 0x00d8eb20 | 関数がない未実装 |
| 22 | 1024 | 0x00cb8130 | 0x00f61448 | fSkillUseMajorMult | 0x3f400000 (f32 0.75) | 0x00d8eb30 | 関数がない未実装 |
| 23 | 1025 | 0x00cb8190 | 0x00f61454 | fSkillUseMinorMult | 0x3fa00000 (f32 1.25) | 0x00d8eb40 | 関数がない未実装 |
| 24 | 1026 | 0x00cb81f0 | 0x00f61460 | iCrimeGoldAttack | 0x00000028 (i32 40) | 0x00d8eb50 | 関数がない未実装 |
| 25 | 1027 | 0x00cb8250 | 0x00f6146c | iCrimeGoldMurder | 0x000003e8 (i32 1000) | 0x00d8eb60 | 関数がない未実装 |
