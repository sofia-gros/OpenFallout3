# S2-RA-F3BLK-CA-44 status — independent element re-audit of F3BLK-CA slice 44 (read-only)

- Lane start: 2026-12-05 13:33 JST. Scope: commit 60fc8223f9cb6f21586870f3ba63ae0b3642d3e4 on PC worktree A:\Project\openfo3-s2-w05 (branch port/s2-w05), stacked on CA-43 766fb0c. 25 Setting initializers, ledger-S026 lines 1078–1102. NO ledger edits, NO code edits, NO flips.
- Implementation record read FIRST: S2-W3-F3BLK-CA-44-STATUS.md (lane claims: 13 f32 / 12 i32 / 0 string; counts 1,075→1,100; 129/0 tests; all objects vtable 0x00db3a94; buckets @0x00f4d614 = 401; Register +4 = 0x00402ef0).
- Exe MD5 VERIFIED: cca1519163124089e768cfe336c416a5 (VM copy playercam-work/Fallout3.exe).
- Stages: [ ] exe audit (independent extraction) [ ] gate-claim re-verify [ ] tree/commit verify (prefix 1,075 + 25 new in exe VA order, counts, naming grep) [ ] verdict.

## FINAL VERDICT: PASS — all 25 rows (ledger-S026 lines 1078–1102), commit 60fc8223 CONFIRMED

Independent exe extraction (audit_ra44.py, this lane; scratch step2-scratch-ra-ca44/): every row's object VA taken from BOTH the initializer push AND the thunk `mov ecx` (thunk_ok=True for all 25; thunk = `mov ecx, <obj>` + `jmp 0x403170`); name read byte-exact from exe .rdata; value bits read from the object itself. All 25 initializers share ONE identical normalized 28-instruction signature. All objects vtable 0x00db3a94. Ledger FUN VA == exe true entry on all 25 (chain VA = entry + 0x20 holds).

| # | line | name | bits | verdict |
|---|---|---|---|---|
| 1 | 1078 | fPersBoastResp | 0x3f800000 | PASS |
| 2 | 1079 | fPersBoastStre | 0x3f800000 | PASS |
| 3 | 1080 | fPersBoastIntel | 0x40000000 | PASS |
| 4 | 1081 | fPersBoastWillp | 0xbf800000 | PASS |
| 5 | 1082 | fPersBoastPers | 0xc0000000 | PASS |
| 6 | 1083 | iPersuasionPower1 | 0x00000005 | PASS |
| 7 | 1084 | iPersuasionPower2 | 0x00000014 | PASS |
| 8 | 1085 | iPersuasionPower3 | 0x00000028 | PASS |
| 9 | 1086 | iPersuasionAngleMin | 0x0000000a | PASS |
| 10 | 1087 | iPersuasionAngleMax | 0x0000005a | PASS |
| 11 | 1088 | iPersuasionBribeGold | 0x0000000a | PASS |
| 12 | 1089 | iPersuasionDemandGold | 0x0000000a | PASS |
| 13 | 1090 | iPersuasionOuter | 0x00000032 | PASS |
| 14 | 1091 | iPersuasionMiddle | 0x00000019 | PASS |
| 15 | 1092 | iPersuasionInner | 0x0000000f | PASS |
| 16 | 1093 | iPersuasionDemandDisposition | 0xfffffffe | PASS |
| 17 | 1094 | fDetectionTimerSetting | 0x3e99999a | PASS |
| 18 | 1095 | iDeathDropWeaponChance | 0x00000000 | PASS |
| 19 | 1096 | fSpeechCraftBase | 0x42c80000 | PASS |
| 20 | 1097 | fSpeechCraftMult | 0x3f800000 | PASS |
| 21 | 1098 | fBribeBase | 0x41200000 | PASS (see note 1) |
| 22 | 1099 | fBribeMult | 0x3e99999a | PASS |
| 23 | 1100 | fDemandBase | 0x41200000 | PASS |
| 24 | 1101 | fDemandMult | 0x3e99999a | PASS |
| 25 | 1102 | fPersuasionShape | 0x41200000 | PASS |

- TYPE SPLIT counted independently from the exe: 13 f32 / 12 i32 / 0 string-pointer — matches the lane's claim exactly.
- SHARED SEAMS re-verified: buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0], Register (+4) = 0x00402ef0. Equivalence-judged NON-BLOCKING per chain precedent.
- GATE CLAIM RE-VERIFIED for this slice: destructor 0x00403170 gate instruction at 0x004031ce is `cmp byte ptr [esi], 0x53`. This slice's name first bytes are only 0x66 ('f') and 0x69 ('i') — NO name starts with 0x53 ('S'), so no row in this slice takes the gate cleanup branch. Claim holds for this name set.
- AGGREGATE (aggregate_ra44.py on the PC-committed files, fetched read-only via scp; SHA-256 setting_collection.rs 8e92e147… / lib.rs bef65a67… — identical to the hashes the lane recorded at commit time): declared [fn(); 1100], 1100 parsed/resolved, 1100 distinct; first 1,075 init-fns are an EXACT prefix of the CA-43 committed array (init-fn list identical AND resolved (name,bits) sequence equal on all 1,075 pairs); the 25-entry tail == my independent exe extraction (name+bits) in exe VA order; FORTY_FOURTH_BLOCK_SETTINGS == tail; registered_count 1100 and header "1,100" present; committed tail type split 13 f / 12 i / 0 s. Counts 1,075→1,100 CONFIRMED.
- DIFF vs CA-43 commit: setting_collection.rs changed lines are only the count lines (header 1,075→1,100, [fn(); 1075→1100], registered_count assert 1075→1100) + pure additions; lib.rs diff = FORTY_FOURTH_BLOCK_SETTINGS export only. PC `git diff --stat 766fb0c 60fc8223` = 2 files, 300 insertions, 5 deletions — matches the lane record. PC HEAD == 60fc8223f9cb6f21586870f3ba63ae0b3642d3e4, parent 766fb0c, branch port/s2-w05, tree clean.
- NAMING GREP on added lines: ZERO hits for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address (0x00xxxxxx) patterns.
- NOTE 1 (non-blocking, EXE governs): ledger line 1098 prose labels object DAT_00f6269c / atexit FUN_00d90390, but the exe gives object 0x00f617c0 / thunk 0x00d8efd0 by BOTH extraction paths (uniform stride with neighbours) — same prose-label error class CA-43 found at line 1056. The lane implemented the exe values. Ledger NOT edited (per brief). Line 1101's ledger prose (FUN_00c00d1f(FUN_00d8f000)) agrees with the exe thunk 0x00d8f000 — no discrepancy.
- Lane-reported VM test result 129 passed / 0 failed was NOT independently re-run by this read-only audit; it is consistent with the committed aggregate test asserting registered_count 1100 (present in the committed file) over the CA-43 baseline of 127/0 + 2 new tests.
- No ledger edits, no code edits, no flips made by this lane.
