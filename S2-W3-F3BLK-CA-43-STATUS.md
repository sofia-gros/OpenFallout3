# S2-W3-F3BLK-CA-43 status — f3blk frontier, forty-third slice (ledger-S026)

- Lane start: 2026-12-05 13:27 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05, base CA-42 commit 6e81fb85f3b425a94ac1d37b54fb1d32077b854a (expected HEAD).
- Scope: next 25 initializer rows in VA order starting at exe frontier chain VA 0x00cb8c10 (true entry 0x00cb8bf0) fPersAdmireEner, target crates/fo3_ui/src/setting_collection.rs (new block FORTY_THIRD_BLOCK_SETTINGS), header counts 1,050→1,075, blocks 42→43, +2 tests. Ledger-S026 lines 1053–1077.
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane).
- EXPECTED test result (stated BEFORE running): full fo3_ui suite 127 passed / 0 failed (CA-42 baseline 125/0 + 2 new tests).
- Base VERIFIED: PC HEAD == 6e81fb85f3b425a94ac1d37b54fb1d32077b854a, branch port/s2-w05, tree clean (via ssh-pc.sh at lane start).
- Generation base: step2-scratch-ca42/tree_new, whose two target files' SHA-256 (setting_collection.rs 5cc75fc5…, lib.rs 9d68d944…) match EXACTLY the hashes CA-42 recorded as committed for 6e81fb8 — byte-identical to w05 HEAD.
- NOTE: ledger line 1056 (VA 0x00cb8d10) carries out-of-stride object/thunk labels (DAT_00f61528 / FUN_00d8ead0) in its prose; per brief the EXE governs — this lane's audit extracts object VA and thunk VA from the disassembly AT each ledger VA (initializer push + thunk mov ecx), never from ledger labels or stride.
- Stages: [x] base verify [ ] exe audit + candidate table [ ] generate [ ] aggregate verify [ ] VM tests [ ] PC transfer + commit.
- Ledger rows flipped: NONE (per brief).

## Pre-code candidate table (ledger-S026 lines 1053–1077, all verdicts read this lane) + per-row exe evidence (audit.py, this lane; object VA from BOTH initializer push AND thunk mov ecx — all thunk_ok=True; VA shown = chain convention = true entry + 0x20; ledger VA = true entry) + per-row tree grep (all "absent" in crates/fo3_ui/src of the CA-42 tree)

| # | ledger line | VA (chain) | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|---|
| 1 | 1053 | 0x00cb8c10 | 0x00f615a4 | fPersAdmireEner | 0xc0000000 (f32 -2.0) | 0x00d8ed00 | 関数がない未実装 | absent |
| 2 | 1054 | 0x00cb8c70 | 0x00f615b0 | fPersAdmireResp | 0x40000000 (f32 2.0) | 0x00d8ed10 | 関数がない未実装 | absent |
| 3 | 1055 | 0x00cb8cd0 | 0x00f615bc | fPersAdmireStre | 0x3f800000 (f32 1.0) | 0x00d8ed20 | 関数がない未実装 | absent |
| 4 | 1056 | 0x00cb8d30 | 0x00f615c8 | fPersAdmireIntel | 0xbf800000 (f32 -1.0) | 0x00d8ed30 | 関数がない未実装 | absent |
| 5 | 1057 | 0x00cb8d90 | 0x00f615d4 | fPersAdmireWillp | 0xc0000000 (f32 -2.0) | 0x00d8ed40 | 関数がない未実装 | absent |
| 6 | 1058 | 0x00cb8df0 | 0x00f615e0 | fPersAdmirePers | 0xbf800000 (f32 -1.0) | 0x00d8ed50 | 関数がない未実装 | absent |
| 7 | 1059 | 0x00cb8e50 | 0x00f615ec | fPersJokeAggr | 0x40a00000 (f32 5.0) | 0x00d8ed60 | 関数がない未実装 | absent |
| 8 | 1060 | 0x00cb8eb0 | 0x00f615f8 | fPersJokeConf | 0xbf800000 (f32 -1.0) | 0x00d8ed70 | 関数がない未実装 | absent |
| 9 | 1061 | 0x00cb8f10 | 0x00f61604 | fPersJokeEner | 0x40000000 (f32 2.0) | 0x00d8ed80 | 関数がない未実装 | absent |
| 10 | 1062 | 0x00cb8f70 | 0x00f61610 | fPersJokeResp | 0xc0000000 (f32 -2.0) | 0x00d8ed90 | 関数がない未実装 | absent |
| 11 | 1063 | 0x00cb8fd0 | 0x00f6161c | fPersJokeStre | 0x3f800000 (f32 1.0) | 0x00d8eda0 | 関数がない未実装 | absent |
| 12 | 1064 | 0x00cb9030 | 0x00f61628 | fPersJokeIntel | 0xc0000000 (f32 -2.0) | 0x00d8edb0 | 関数がない未実装 | absent |
| 13 | 1065 | 0x00cb9090 | 0x00f61634 | fPersJokeWillp | 0x40000000 (f32 2.0) | 0x00d8edc0 | 関数がない未実装 | absent |
| 14 | 1066 | 0x00cb90f0 | 0x00f61640 | fPersJokePers | 0x3f800000 (f32 1.0) | 0x00d8edd0 | 関数がない未実装 | absent |
| 15 | 1067 | 0x00cb9150 | 0x00f6164c | fPersBullyAggr | 0xc1200000 (f32 -10.0) | 0x00d8ede0 | 関数がない未実装 | absent |
| 16 | 1068 | 0x00cb91b0 | 0x00f61658 | fPersBullyConf | 0x40000000 (f32 2.0) | 0x00d8edf0 | 関数がない未実装 | absent |
| 17 | 1069 | 0x00cb9210 | 0x00f61664 | fPersBullyEner | 0x3f800000 (f32 1.0) | 0x00d8ee00 | 関数がない未実装 | absent |
| 18 | 1070 | 0x00cb9270 | 0x00f61670 | fPersBullyResp | 0xbf800000 (f32 -1.0) | 0x00d8ee10 | 関数がない未実装 | absent |
| 19 | 1071 | 0x00cb92d0 | 0x00f6167c | fPersBullyStre | 0x40000000 (f32 2.0) | 0x00d8ee20 | 関数がない未実装 | absent |
| 20 | 1072 | 0x00cb9330 | 0x00f61688 | fPersBullyIntel | 0xbf800000 (f32 -1.0) | 0x00d8ee30 | 関数がない未実装 | absent |
| 21 | 1073 | 0x00cb9390 | 0x00f61694 | fPersBullyWillp | 0x3f800000 (f32 1.0) | 0x00d8ee40 | 関数がない未実装 | absent |
| 22 | 1074 | 0x00cb93f0 | 0x00f616a0 | fPersBullyPers | 0xc0000000 (f32 -2.0) | 0x00d8ee50 | 関数がない未実装 | absent |
| 23 | 1075 | 0x00cb9450 | 0x00f616ac | fPersBoastAggr | 0x41200000 (f32 10.0) | 0x00d8ee60 | 関数がない未実装 | absent |
| 24 | 1076 | 0x00cb94b0 | 0x00f616b8 | fPersBoastConf | 0xc0000000 (f32 -2.0) | 0x00d8ee70 | 関数がない未実装 | absent |
| 25 | 1077 | 0x00cb9510 | 0x00f616c4 | fPersBoastEner | 0xbf800000 (f32 -1.0) | 0x00d8ee80 | 関数がない未実装 | absent |

- Exe audit summary: all 25 initializers share ONE identical 28-instruction normalized signature; all objects vtable 0x00db3a94; buckets dword @0x00f4d614 = 401 re-read; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (+4 = Register 0x00402ef0). No modernization-layer forwarding-thunk row, no string-pointer rows, no row stopped.
- Type split COUNTED FROM THE EXE by this lane: 25 f32 rows + 0 i32 rows + 0 string rows (every exe name starts with 'f', 0x66 — the 0x53-gate branch is never taken).
- LEDGER LABEL ERROR (exe governs): ledger line 1056 prose names object DAT_00f61528 / thunk FUN_00d8ead0, but the exe initializer at 0x00cb8d10 pushes object 0x00f615c8 and thunk 0x00d8ed30, and the thunk at 0x00d8ed30 moves ecx=0x00f615c8 — the row is a normal uniform-stride Setting row (fPersAdmireIntel); implemented per the exe.
- VA CONVENTION: ledger FUN VAs = TRUE entries; chain working VA = true entry + 0x20 — HOLDS on all 25 rows (exeVA == ledgerVA). Strides uniform: initializer 0x60, object 0xc, thunk 0x10; identity pinned by object VA from both push and mov ecx, never stride alone.
- AGGREGATE VERIFICATION (before testing): first 1,050 entries EXACT prefix of the CA-42 array (static-decl scan 1002→1027, prefix exact, 1027 distinct); tail = the 25 new block-43 rows matching exe (name+bits) in exe VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits; file diff vs CA-42 = 4 changed lines (header counts, [fn(); 1050→1075], registered_count 1050→1075) + pure additions; lib.rs diff = FORTY_THIRD_BLOCK_SETTINGS export only.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [ ] VM tests [ ] PC transfer + commit.
- Next frontier row (for CA-44, exe-verified this lane, NOT implemented): chain VA 0x00cb9570 (true entry 0x00cb9550, = ledger line 1078 VA — cross-checked) fPersBoastResp, object 0x00f616d0, bits 0x3f800000 (f32 1.0), thunk 0x00d8ee90.
- VM VERIFICATION: flock -w 1800, CARGO_BUILD_JOBS=2, toolchain 1.99.1, private target dir step2-scratch-ca43/target: FULL fo3_ui suite PASS — **127 passed, 0 failed** (124 unit incl. 2 new forty-third-block tests and 1075-count aggregate, +1 golden_formulas +2 golden_real_data +0 doc-tests; CA-42 baseline 125/0, +2 as expected — expectation stated BEFORE running).
- PC TRANSFER + COMMIT: PC process check immediately before transfer/commit found a cargo `test -p fo3_esm` from another lane (PID 29896, not w05's fo3_ui work; w05 tree stayed clean apart from this slice). Both files scp'd with options inline+quoted; PC-side SHA-256 verified equal to VM-side (setting_collection.rs 14963e9b36c11593f841126288fd2ecc66f4d876f21e042742430585d5879192, lib.rs 080c079d827a382c8230d220945c5ccdccaf964537536d862f5997624496b937). PC git diff = exactly this slice (2 files, 300 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **766fb0cc1b590cad5a7349549219e40544206ba9**. No push.
- Rows committed (ledger-S026 lines 1053–1077): fPersAdmireEner, fPersAdmireResp, fPersAdmireStre, fPersAdmireIntel, fPersAdmireWillp, fPersAdmirePers, fPersJokeAggr, fPersJokeConf, fPersJokeEner, fPersJokeResp, fPersJokeStre, fPersJokeIntel, fPersJokeWillp, fPersJokePers, fPersBullyAggr, fPersBullyConf, fPersBullyEner, fPersBullyResp, fPersBullyStre, fPersBullyIntel, fPersBullyWillp, fPersBullyPers, fPersBoastAggr, fPersBoastConf, fPersBoastEner.
- Next frontier row (for CA-44): chain VA 0x00cb9570 (true entry 0x00cb9550, = ledger line 1078 VA) fPersBoastResp, object 0x00f616d0, bits 0x3f800000 (f32 1.0), thunk 0x00d8ee90 — exe-verified this lane AND cross-checked against ledger line 1078 (VA matches), NOT implemented.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] VM tests [x] PC transfer + commit — DONE.
