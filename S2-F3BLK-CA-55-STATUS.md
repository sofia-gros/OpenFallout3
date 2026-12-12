# S2-F3BLK-CA-55 status — f3blk frontier, FINAL slice (ledger-S026 tail)

- Lane: S2-F3BLK-CA-55, implementation. Start 2026-12-05 14:12 JST. Worktree: PC A:\Project\openfo3-s2-w05, branch port/s2-w05.
- Base VERIFIED: PC HEAD == 6c9f9c570abc5acc474dab557e5f30393abb51af (CA-54), tree clean, branch port/s2-w05.
- Scope: ledger-S026 lines 1353–1362 (FINAL 10 rows), new block FIFTY_FIFTH_BLOCK_SETTINGS in crates/fo3_ui/src/setting_collection.rs, header counts 1,350→1,360, blocks 54→55, +2 tests. Expected after slice: 1,360 static entries, registered_count()==1360, fo3_ui tests 151 passed / 0 failed (149 + 2 new).
- EVIDENCE BASIS: REAL-EXE VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe (MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane). Object VA from BOTH initializer push AND thunk mov ecx; never stride alone.
- Chain-end rule: after line 1362 the exe chain continues at 0x00cc0030 (fSpeechChallengeFailureBase) — NOT in ledger-S026, NOT implemented here.
- Stages: [x] status written [x] base verify [ ] exe audit + candidate table [ ] generate [ ] aggregate verify [ ] PC tests [ ] PC transfer + commit.

## Candidate table (ledger-S026 lines 1353–1362; VA shown = ledger/true entry; all exe-verified this lane)

| # | ledger line | VA (true entry) | object | name (exe byte-exact) | value bits | thunk | ledger verdict | tree grep |
|---|---|---|---|---|---|---|---|---|
| 1 | 1353 | 0x00cbfc70 | 0x00f623b4 | fDiffMultXPVE | 0x3f000000 (f32 0.5) | 0x00d8ffc0 | 関数がない未実装 | absent |
| 2 | 1354 | 0x00cbfcd0 | 0x00f623c0 | fDiffMultXPE | 0x3f400000 (f32 0.75) | 0x00d8ffd0 | 関数がない未実装 | absent |
| 3 | 1355 | 0x00cbfd30 | 0x00f623cc | fDiffMultXPN | 0x3f800000 (f32 1.0) | 0x00d8ffe0 | 関数がない未実装 | absent |
| 4 | 1356 | 0x00cbfd90 | 0x00f623d8 | fDiffMultXPH | 0x3fc00000 (f32 1.5) | 0x00d8fff0 | 関数がない未実装 | absent |
| 5 | 1357 | 0x00cbfdf0 | 0x00f623e4 | fDiffMultXPVH | 0x40000000 (f32 2.0) | 0x00d90000 | 関数がない未実装 | absent |
| 6 | 1358 | 0x00cbfe50 | 0x00f623f0 | fSpeechAutoSuccessThreshold | 0x3f4ccccd (f32 0.8) | 0x00d90010 | 関数がない未実装 | absent |
| 7 | 1359 | 0x00cbfeb0 | 0x00f623fc | fSpeechChallengeMultiplier | 0x3f800000 (f32 1.0) | 0x00d90020 | 関数がない未実装 | absent |
| 8 | 1360 | 0x00cbff10 | 0x00f62408 | fSpeechChallengeDispositionMultiplier | 0x40000000 (f32 2.0) | 0x00d90030 | 関数がない未実装 | absent |
| 9 | 1361 | 0x00cbff70 | 0x00f62414 | fSpeechChallengeSpeechBase | 0x42480000 (f32 50.0) | 0x00d90040 | 関数がない未実装 | absent |
| 10 | 1362 | 0x00cbffd0 | 0x00f62420 | fSpeechChallengeDispositionBase | 0x42480000 (f32 50.0) | 0x00d90050 | 関数がない未実装 | absent |

- Exe audit summary: all 10 initializers share ONE identical 28-instruction normalized signature; calls = [0x00403080, edx, 0x00c00d1f]; all objects vtable 0x00db3a94; all thunks verified mov ecx, object / jmp 0x00403170 (thunk_ok=True ×10); buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0]. NO ledger-vs-exe discrepancies. Type split COUNTED FROM EXE: 10 f32 + 0 i32 + 0 string-pointer. Frontier re-verified: next initializer at 0x00cc0030 = fSpeechChallengeFailureBase (object 0x00f6242c, bits 0x41200000, thunk 0x00d90060) — NOT in ledger-S026, NOT implemented.
- Tree grep: all 10 names absent from the CA-54 setting_collection.rs (0 hits each). Orig copies scp'd from PC: setting_collection.rs SHA-256 e26254576c660201db68dba8bb9630dda7d5f5516ab05fc0dda4e9ff8f62a636, lib.rs cc0eb93b9d4418a60ee37ef77a228ea0fce41167fa7040e3fc571049d2f44337 — both equal CA-54's committed hashes.
- AGGREGATE VERIFICATION: CA-54 prefix exact (single-line statics 1,302 == 1,302 prefix; total GameSetting::new occurrences 1,351→1,361, i.e. 1,350→1,360 statics + 1 non-static use; 48 statics are multi-line formatted and counted in both totals); tail 10 == exe rows in VA order; added-lines grep for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits; diff vs CA-54 = 4 changed lines in setting_collection.rs (header counts, [fn(); 1350→1360], registered_count 1350→1360) + pure additions; lib.rs diff = FIFTY_FIFTH_BLOCK_SETTINGS export only.
- New files SHA-256 (VM): setting_collection.rs 6aac1c88d18f0f4343aa00a845c29b60692b9d8a5742288179829fc499dbd254, lib.rs 91e5a931d32f3b6409075870ce0c01cb0f764186c28f607cf5952decf6847306.
- Stages: [x] base verify [x] exe audit + candidate table [x] generate [x] aggregate verify [x] PC tests [x] PC transfer + commit — DONE.
- PC TELEMETRY before build: RAM free 51.2%, GPU 44.27 C, A: free 108 GB, C: free 31.1 GB (floors ≥30 GB OK). Process check: NO cargo/rustc running at all. Immediately before committing, the w05-scoped check printed NO_W05_CARGO_RUNNING.
- PC TESTS (w05 worktree, CARGO_TARGET_DIR=A:\tmp\s2t-w05, CARGO_BUILD_JOBS=3, cargo C:\Users\metal\.cargo\bin\cargo.exe, windowless via staged run-ca55.ps1): cargo check OK (CHECK_EXIT=0); **151 passed / 0 failed** (148 unit incl. 2 new fifty-fifth-block tests + 1 golden_formulas + 2 golden_real_data + 0 doc-tests) — matches the pre-stated expectation (149 + 2).
- PC TRANSFER + COMMIT: both files scp'd with options inline+quoted; PC-side SHA-256 == VM-side (setting_collection.rs 6aac1c88d18f0f4343aa00a845c29b60692b9d8a5742288179829fc499dbd254, lib.rs 91e5a931d32f3b6409075870ce0c01cb0f764186c28f607cf5952decf6847306). PC git diff = exactly this slice (2 files, 150 insertions, 5 deletions). COMMITTED locally on port/s2-w05: **3b02e936e0eb6cb413c1876571c3069ab35f5e0e**. No push. Tree clean after commit.
- Rows committed (ledger-S026 lines 1353–1362): fDiffMultXPVE (obj 0x00f623b4, bits 0x3f000000, thunk 0x00d8ffc0, f32), fDiffMultXPE (0x00f623c0, 0x3f400000, 0x00d8ffd0, f32), fDiffMultXPN (0x00f623cc, 0x3f800000, 0x00d8ffe0, f32), fDiffMultXPH (0x00f623d8, 0x3fc00000, 0x00d8fff0, f32), fDiffMultXPVH (0x00f623e4, 0x40000000, 0x00d90000, f32), fSpeechAutoSuccessThreshold (0x00f623f0, 0x3f4ccccd, 0x00d90010, f32), fSpeechChallengeMultiplier (0x00f623fc, 0x3f800000, 0x00d90020, f32), fSpeechChallengeDispositionMultiplier (0x00f62408, 0x40000000, 0x00d90030, f32), fSpeechChallengeSpeechBase (0x00f62414, 0x42480000, 0x00d90040, f32), fSpeechChallengeDispositionBase (0x00f62420, 0x42480000, 0x00d90050, f32).
- Ledger rows flipped: NONE (per brief).
- CHAIN CLOSURE: with this commit the S026 Setting-initializer chain is fully implemented in-tree (1,360 statics, registered_count()==1360). Ledger-S026 remaining non-合格 rows by verdict class: 現代化層 1 (line 309, 0x00ca74f0 forwarding thunk, excluded by design) and 関数がない未実装 60 (lines 1303–1362 — all implemented in-tree by CA-53/CA-54/CA-55, awaiting the coordinator's ledger flip pass). Initializer-family rows still unimplemented in-tree: EMPTY (0).

## Chain closure (ledger-S026, pre-slice ledger state)

- Ledger file: 1,362 lines = header + 1,361 data rows. Verdict counts (field 5, counted this lane): 合格 1,300 / 現代化層 1 / 関数がない未実装 60.
- The 60 未実装 rows are exactly ledger lines 1303–1362 (one contiguous VA range 0x00cbe9b0–0x00cbffd0) = CA-53 (1303–1327) + CA-54 (1328–1352) + CA-55 (1353–1362), all implemented in-tree; ledger flips are the coordinator's repair pass, not this lane's.
- The 1 現代化層 row is line 309 (0x00ca74f0, the excluded forwarding thunk) — excluded by design.
- After this slice: initializer-family rows still unimplemented in-tree = EMPTY (0). Remaining non-合格 ledger rows by class: 現代化層 1 (line 309, by design), 関数がない未実装 60 (lines 1303–1362, all implemented in-tree by CA-53/54/55, awaiting ledger flip).
