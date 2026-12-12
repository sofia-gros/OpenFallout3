# S2-RA-F3BLK-CA-33 status — independent element-level re-audit of F3BLK-CA slice 33

- Lane: S2-RA-F3BLK-CA-33 (VM re-audit, OpenFallout3 STEP 2). Start: 2026-12-05 11:34 JST.
- Scope: 25 Setting-initializer rows, ledger-S026 lines 803–827, initializer VAs 0x00cb2de0–0x00cb36e0.
- Baseline: commit f19f8c3593f4b495b9f6ae87445dc3006a2106af on PC worktree A:\Project\openfo3-s2-w05 (branch port/s2-w05, stacked on CA-32 @ 2856bb1).
- Implementation record read FIRST: S2-W3-F3BLK-CA-33-STATUS.md (claims: 17 f32 + 6 i32 + 2 string-ptr rows; vtable 0x00db3a94; 401 buckets; Register slot +4 = 0x00402ef0; aggregate 800→825 prefix-exact, 825 distinct, tail 25 new in VA order; header 800→825 / 32→33; next frontier 0x00cb3740 fCheckPositionFallDistance, obj 0x00f60ad0, bits 0x42900000, thunk 0x00d8def0).
- Exe: VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 — RE-VERIFIED this lane (matches).
- Method: independent element-level audit from the raw exe bytes (own parser, not the implementation lane's script): per row — name bytes from .rdata, value bits, type, object VA from BOTH initializer push and thunk mov ecx, vtable dword at object, 0x53-gate per row; string rows: pointer bits + exact NUL-terminated bytes at pointed .rdata address; aggregate/header/grep checks against committed files fetched via git show from the PC worktree.

## Stages
- [x] Status file created; implementation record read; exe MD5 verified.
- [x] Exe element audit (26 rows incl. next frontier) — own parser ra_audit33.py in step2-scratch-ra-ca33/. Findings: all 26 initializers = 28 instructions, ONE distinct normalized signature (row 21 included — identical shape despite ledger line 823's variant class label "SettingRegistration"; claim VERIFIED); object VA push == thunk mov ecx for all 26, thunk = mov ecx,<obj>; jmp 0x00403170; vtable 0x00db3a94 all rows; names byte-exact from .rdata; buckets dword @0x00f4d614 = 401; collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] (slot +4 = Register); 0x53-gate: first bytes 0x66/0x69/0x73 only, never taken; type split independently confirmed 17 f32 + 6 i32 (#3,11,15,16,17,19) + 2 string-ptr (#20,21); row 19 bits 0xffffffce signed-decodes to −50 (verified myself); string rows: #20 ptr 0x00dedbf4 → "is calmed and cannot respond." (29 bytes + NUL, .rdata), #21 ptr 0x00dedc28 → "The creature is calmed and cannot respond." (42 bytes + NUL, .rdata); frontier 0x00cb3740 fCheckPositionFallDistance obj 0x00f60ad0 bits 0x42900000 (f32 72.0) thunk 0x00d8def0 — all elements match the brief. Ledger lines 803–827 read directly from audit/chunks/ledger-S026.tsv: VAs + DAT_ object addresses + verdict 関数がない未実装 all match; line 823 indeed labels row 21's object "SettingRegistration" (variant label) while all other rows say "Setting".
- [x] Committed-code comparison (git show f19f8c3). PC HEAD verified = f19f8c3593f4b495b9f6ae87445dc3006a2106af, parent 2856bb1, branch port/s2-w05, tree clean. CRLF-normalized SHA-256 of fetched files match the impl record exactly: setting_collection.rs 04c15fc7… / lib.rs 3f7c7a8c… (base CA-32: da1e50e3… / bf8bf2f1…). All 25 committed statics carry name + value bits byte/bit-exact vs my exe audit (ra_compare33.py, ALL CHECKS PASS). Tests: block-33 test asserts all 25 (name, bits) pairs; 17 value_as_f32 reads + 6 value_as_i32 reads (1, 3, 30, 30, 30, −50) + the 2 string rows asserted by value_bits only; register/lookup test present.
- [x] Aggregate / header / naming-grep checks. Aggregate: first 800 entries EXACT prefix of CA-32's array; 825 distinct; tail = the 25 new block-33 initializer fns in exe VA order; aggregate test asserts registered_count 825. Header counts 800→825 / 32→33 ✓ (module doc: 最初の 825 件 / 25 件ずつ 33 ブロック). lib.rs: only change = THIRTY_THIRD_BLOCK_SETTINGS added to the export list. Added-lines naming grep (FUN_/DAT_/Cls_/GlobalObjectO2, canon-address pattern): ZERO hits over 300 added lines. Frontier fCheckPositionFallDistance correctly NOT implemented (0 hits in committed code).
- [x] Verdicts recorded; report to parent.

## String-row precedent judgment
Consistent with RA-CA-31/32: the precedent IS element-faithful for rows #20 and #21. Each row's elements are the 12-byte object (vtable / value slot / name pointer) and the Register behavior; the value slot's content in the original is exactly the pointer bits (0x00dedbf4 / 0x00dedc28), and the port stores exactly those bits. The pointed strings were independently read byte-exact from the exe this lane: 0x00dedbf4 "is calmed and cannot respond." (29 bytes + NUL) and 0x00dedc28 "The creature is calmed and cannot respond." (42 bytes + NUL), both in .rdata.

## Ledger line 823 / row 21 variant-label claim — VERIFIED
Ledger-S026 line 823 labels row 21's object "SettingRegistration DAT_00f60a94" (all other rows in 803–827 say "Setting"). My independent exe audit shows row 21's initializer is in the SAME single normalized 28-instruction signature shared by all 26 functions in the span, its object carries the same vtable 0x00db3a94, and its thunk is the same mov ecx,<obj>; jmp 0x00403170 shape. The variant label is a ledger naming artifact only; implementing row 21 in the established style is correct.

## Per-row verdicts (25/25 PASS)

| # | init VA | object | name | value bits | type | verdict |
|---|---|---|---|---|---|---|
| 1 | 0x00cb2de0 | 0x00f609a4 | fCombatGiantCreatureReachMult | 0x40000000 | f32 2.0 | PASS |
| 2 | 0x00cb2e40 | 0x00f609b0 | fCreatureDefaultTurningSpeed | 0x42340000 | f32 45 | PASS |
| 3 | 0x00cb2ea0 | 0x00f609bc | iCombatCastDrainMinimumValue | 0x00000001 | i32 1 | PASS |
| 4 | 0x00cb2f00 | 0x00f609c8 | fCombatLineOfSightTimer | 0x3e800000 | f32 0.25 | PASS |
| 5 | 0x00cb2f60 | 0x00f609d4 | fCombatCollectAlliesTimer | 0x3f800000 | f32 1.0 | PASS |
| 6 | 0x00cb2fc0 | 0x00f609e0 | fCombatMonitorBuffsTimer | 0x40400000 | f32 3.0 | PASS |
| 7 | 0x00cb3020 | 0x00f609ec | fCombatInTheWayTimer | 0x3f800000 | f32 1.0 | PASS |
| 8 | 0x00cb3080 | 0x00f609f8 | fCombatBuffStandoffTimer | 0x40400000 | f32 3.0 | PASS |
| 9 | 0x00cb30e0 | 0x00f60a04 | fCombatBuffMaxTimer | 0x40c00000 | f32 6.0 | PASS |
| 10 | 0x00cb3140 | 0x00f60a10 | fCombatRangedStandoffTimer | 0x40c00000 | f32 6.0 | PASS |
| 11 | 0x00cb31a0 | 0x00f60a1c | iAICombatMaxAllySummonCount | 0x00000003 | i32 3 | PASS |
| 12 | 0x00cb3200 | 0x00f60a28 | fAICombatNoAreaEffectAllyDistance | 0x43af0000 | f32 350 | PASS |
| 13 | 0x00cb3260 | 0x00f60a34 | fAICombatTargetUnreachablePriorityMult | 0x3e800000 | f32 0.25 | PASS |
| 14 | 0x00cb32c0 | 0x00f60a40 | fAIUpdateMovementRestrictionsDistance | 0x42400000 | f32 48 | PASS |
| 15 | 0x00cb3320 | 0x00f60a4c | iAICombatRestoreHealthPercentage | 0x0000001e | i32 30 | PASS |
| 16 | 0x00cb3380 | 0x00f60a58 | iAICombatRestoreMagickaPercentage | 0x0000001e | i32 30 | PASS |
| 17 | 0x00cb33e0 | 0x00f60a64 | iAICombatRestoreFatiguePercentage | 0x0000001e | i32 30 | PASS |
| 18 | 0x00cb3440 | 0x00f60a70 | fAIMagicTimer | 0x40400000 | f32 3.0 | PASS |
| 19 | 0x00cb34a0 | 0x00f60a7c | iAICombatMinDetection | 0xffffffce | i32 −50 | PASS |
| 20 | 0x00cb3500 | 0x00f60a88 | sActivateNPCCalmed | 0x00dedbf4 → "is calmed and cannot respond." | string ptr | PASS |
| 21 | 0x00cb3560 | 0x00f60a94 | sActivateCreatureCalmed | 0x00dedc28 → "The creature is calmed and cannot respond." | string ptr | PASS |
| 22 | 0x00cb35c0 | 0x00f60aa0 | fCombatVulnerabilityMod | 0x3dcccccd | f32 0.1 | PASS |
| 23 | 0x00cb3620 | 0x00f60aac | fCombatRelativeDamageMod | 0x42c80000 | f32 100 | PASS |
| 24 | 0x00cb3680 | 0x00f60ab8 | fCombatDamageScale | 0x3f000000 | f32 0.5 | PASS |
| 25 | 0x00cb36e0 | 0x00f60ac4 | fCombatDistanceMin | 0x43c80000 | f32 400 | PASS |

Every row: object VA from BOTH initializer push and thunk mov ecx (equal), vtable 0x00db3a94, name bytes byte-exact from .rdata, value bits bit-exact in both the exe object image and the committed static, Register slot +4 = 0x00402ef0, 401 buckets, 0x53-gate not taken. Next-frontier spot-check PASS (all elements): 0x00cb3740 fCheckPositionFallDistance, object 0x00f60ad0, bits 0x42900000 (f32 72.0), thunk 0x00d8def0 — correctly not implemented.

## Result
**25/25 PASS, 0 FAIL.** No element discrepancy found in slice 33. Test suite not re-run by this lane; the impl record's 107 passed / 0 failed is consistent with the code as committed (two new block-33 tests + 825-count aggregate assertions present verbatim). No ledgers or code edited by this lane.
- Lane DONE 2026-12-05 ~11:40 JST.
