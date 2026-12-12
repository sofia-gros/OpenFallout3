# S2-RA-F3BLK-CA-43 status — independent re-audit of CA-43 (ledger-S026 lines 1053–1077)

- Lane: 2026-12-05 13:30–13:4x JST. READ-ONLY audit: no ledger edits, no code edits, no flips. Scratch: step2-scratch-ra-ca43/.
- Target: commit 766fb0cc1b590cad5a7349549219e40544206ba9 on PC A:\Project\openfo3-s2-w05 (branch port/s2-w05), stacked on CA-42 6e81fb8 — PC git log/diffstat CONFIRMED (2 files, 300 insertions, 5 deletions; parent = 6e81fb8).
- Exe: VM copy Fallout3.exe MD5 cca1519163124089e768cfe336c416a5 VERIFIED this lane.

## VERDICT: PASS — all 25 rows (ledger-S026 lines 1053–1077)

Independent method: object VA and thunk VA extracted from the exe initializer bytes AT each ledger true-entry VA (push obj / ff d2 / push thunk), NOT from ledger prose and NOT stride-computed; thunk cross-checked by its own `mov ecx, obj`.

| # | line | entry (true) | chain VA | object | thunk | name (exe byte-exact) | bits | verdict |
|---|---|---|---|---|---|---|---|---|
| 1 | 1053 | 0x00cb8bf0 | 0x00cb8c10 | 0x00f615a4 | 0x00d8ed00 | fPersAdmireEner | 0xc0000000 | PASS |
| 2 | 1054 | 0x00cb8c50 | 0x00cb8c70 | 0x00f615b0 | 0x00d8ed10 | fPersAdmireResp | 0x40000000 | PASS |
| 3 | 1055 | 0x00cb8cb0 | 0x00cb8cd0 | 0x00f615bc | 0x00d8ed20 | fPersAdmireStre | 0x3f800000 | PASS |
| 4 | 1056 | 0x00cb8d10 | 0x00cb8d30 | 0x00f615c8 | 0x00d8ed30 | fPersAdmireIntel | 0xbf800000 | PASS |
| 5 | 1057 | 0x00cb8d70 | 0x00cb8d90 | 0x00f615d4 | 0x00d8ed40 | fPersAdmireWillp | 0xc0000000 | PASS |
| 6 | 1058 | 0x00cb8dd0 | 0x00cb8df0 | 0x00f615e0 | 0x00d8ed50 | fPersAdmirePers | 0xbf800000 | PASS |
| 7 | 1059 | 0x00cb8e30 | 0x00cb8e50 | 0x00f615ec | 0x00d8ed60 | fPersJokeAggr | 0x40a00000 | PASS |
| 8 | 1060 | 0x00cb8e90 | 0x00cb8eb0 | 0x00f615f8 | 0x00d8ed70 | fPersJokeConf | 0xbf800000 | PASS |
| 9 | 1061 | 0x00cb8ef0 | 0x00cb8f10 | 0x00f61604 | 0x00d8ed80 | fPersJokeEner | 0x40000000 | PASS |
| 10 | 1062 | 0x00cb8f50 | 0x00cb8f70 | 0x00f61610 | 0x00d8ed90 | fPersJokeResp | 0xc0000000 | PASS |
| 11 | 1063 | 0x00cb8fb0 | 0x00cb8fd0 | 0x00f6161c | 0x00d8eda0 | fPersJokeStre | 0x3f800000 | PASS |
| 12 | 1064 | 0x00cb9010 | 0x00cb9030 | 0x00f61628 | 0x00d8edb0 | fPersJokeIntel | 0xc0000000 | PASS |
| 13 | 1065 | 0x00cb9070 | 0x00cb9090 | 0x00f61634 | 0x00d8edc0 | fPersJokeWillp | 0x40000000 | PASS |
| 14 | 1066 | 0x00cb90d0 | 0x00cb90f0 | 0x00f61640 | 0x00d8edd0 | fPersJokePers | 0x3f800000 | PASS |
| 15 | 1067 | 0x00cb9130 | 0x00cb9150 | 0x00f6164c | 0x00d8ede0 | fPersBullyAggr | 0xc1200000 | PASS |
| 16 | 1068 | 0x00cb9190 | 0x00cb91b0 | 0x00f61658 | 0x00d8edf0 | fPersBullyConf | 0x40000000 | PASS |
| 17 | 1069 | 0x00cb91f0 | 0x00cb9210 | 0x00f61664 | 0x00d8ee00 | fPersBullyEner | 0x3f800000 | PASS |
| 18 | 1070 | 0x00cb9250 | 0x00cb9270 | 0x00f61670 | 0x00d8ee10 | fPersBullyResp | 0xbf800000 | PASS |
| 19 | 1071 | 0x00cb92b0 | 0x00cb92d0 | 0x00f6167c | 0x00d8ee20 | fPersBullyStre | 0x40000000 | PASS |
| 20 | 1072 | 0x00cb9310 | 0x00cb9330 | 0x00f61688 | 0x00d8ee30 | fPersBullyIntel | 0xbf800000 | PASS |
| 21 | 1073 | 0x00cb9370 | 0x00cb9390 | 0x00f61694 | 0x00d8ee40 | fPersBullyWillp | 0x3f800000 | PASS |
| 22 | 1074 | 0x00cb93d0 | 0x00cb93f0 | 0x00f616a0 | 0x00d8ee50 | fPersBullyPers | 0xc0000000 | PASS |
| 23 | 1075 | 0x00cb9430 | 0x00cb9450 | 0x00f616ac | 0x00d8ee60 | fPersBoastAggr | 0x41200000 | PASS |
| 24 | 1076 | 0x00cb9490 | 0x00cb94b0 | 0x00f616b8 | 0x00d8ee70 | fPersBoastConf | 0xc0000000 | PASS |
| 25 | 1077 | 0x00cb94f0 | 0x00cb9510 | 0x00f616c4 | 0x00d8ee80 | fPersBoastEner | 0xbf800000 | PASS |

## Checks
- All 25 initializers: ONE identical normalized 28-instruction signature; every object vtable = 0x00db3a94; every thunk_ok (mov ecx=obj; jmp 0x00403170). VA convention holds: ledger VA = true entry, chain VA = entry+0x20, on all 25.
- LEDGER LABEL ERROR — CONFIRMED (exe governs): line 1056 prose names DAT_00f61528 / FUN_00d8ead0, but the exe initializer at 0x00cb8d10 pushes object 0x00f615c8 with thunk 0x00d8ed30, and thunk 0x00d8ed30 moves ecx=0x00f615c8 (fPersAdmireIntel, bits 0xbf800000). This is the ONLY ledger-prose mismatch in the slice (other 24 rows' prose obj/thunk match the exe). The lane implemented per the exe — correct.
- Shared seams re-verified: buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0], Register (+4) = 0x00402ef0.
- 0x53-gate RE-VERIFIED for this slice: destructor 0x00403170 gate instruction at 0x004031ce is `cmp byte ptr [esi], 0x53` ('S'); ALL 25 names begin with 'f' (0x66) — gate branch never taken for this slice's name set. NON-BLOCKING per chain precedent (S001 現代化層 equivalence).
- Type split counted from exe: 25 f32 / 0 i32 / 0 string.
- Committed tree: PC `git show 766fb0c` content is byte-identical (modulo CRLF→LF from ssh transport) to the lane's tree_new files whose SHA-256 match the lane's PC-verified committed hashes (setting_collection.rs 14963e9b…, lib.rs 080c079d…); CA-42 parent file likewise matches PC commit 6e81fb8.
- Aggregate: first 1,050 initializer entries are an EXACT prefix of the CA-42 array (init-fn list exact + resolved (name,bits) sequence equal, 1,050 pairs); the 25-entry tail == exe (name+bits) in exe VA order; FORTY_THIRD_BLOCK_SETTINGS == tail; declared [fn(); 1075], resolved 1,075, distinct 1,075, unresolved 0; header 1,075 and registered_count 1075 present; counts 1,050→1,075 confirmed.
- Diff hygiene: file diff vs CA-42 = 4 changed lines (2 header count lines, [fn(); 1050→1075], registered_count 1050→1075) + pure additions; lib.rs diff = FORTY_THIRD_BLOCK_SETTINGS export only. Naming grep on added lines for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns: ZERO hits.
- Lane's VM test claim (127 passed / 0 failed) not re-run by this read-only audit; all element-level facts it rests on are independently confirmed above.
- Stages: [x] early status [x] exe audit [x] committed-tree verification [x] verdict — DONE.
