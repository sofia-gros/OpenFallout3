# S2-RA-F3BLK-CA-32 status — independent element-level re-audit of F3BLK-CA slice 32

- Lane start: 2026-12-05 11:30 JST. Lane: S2-RA-F3BLK-CA-32 (VM re-audit, OpenFallout3 STEP 2).
- Scope: 25 Setting-initializer rows, ledger-S026 lines 778–802, VA 0x00cb2480–0x00cb2d80, implemented at commit 2856bb1a436a33abb823d963950b5c5896a5e3c8 on PC worktree A:\Project\openfo3-s2-w05 (branch port/s2-w05, stacked on CA-31 @ 1a4d51c).
- Baseline: implementation record ~/workspace/openfallout3/S2-W3-F3BLK-CA-32-STATUS.md (read first, per Improvement #21).
- Evidence basis: REAL exe, VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (re-verified this lane at start).
- Audit per row, element-by-element: name bytes from .rdata, value bits, type per row, object VA from BOTH initializer push and thunk `mov ecx` (never stride-computed), vtable 0x00db3a94, 401 buckets, Register slot +4 = 0x00402ef0, 0x53-gate analysis per row.
- String rows (#1–4, #14): independently verify pointer bits stored in object, exact NUL-terminated string bytes at each pointed .rdata address, and consistency with the sFirstPersonSkeleton precedent as judged element-faithful by RA-CA-31.
- Aggregate: first 775 entries exact prefix of CA-31's array, 800 distinct, tail = 25 new in VA order; header counts 775→800 / 31→32; naming grep on added lines; next-frontier spot-check (0x00cb2de0 fCombatGiantCreatureReachMult, object 0x00f609a4, bits 0x40000000, thunk 0x00d8dd60).
- Deliverable: per-row PASS/FAIL verdicts (25 rows) in THIS file. No ledger or code edits.

## Stage log
- [x] Status file created; implementation record read; exe MD5 re-verified.
- [x] Stage 1: independent exe audit (own PE parse in Python + objdump disassembly; NO reuse of the impl lane's audit.py). Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca32/ (ra_audit.py, ra_audit_out.json).
- [x] Stage 2: committed code fetched via `git show` from PC worktree (HEAD 2856bb1 verified, parent 1a4d51c, branch port/s2-w05, tree clean). CRLF-normalized SHA-256 of fetched files match the impl record exactly: setting_collection.rs da1e50e3… / lib.rs bf8bf2f1… (CA-31 base: 92eb9a09… / a141556f…). Per-row comparison done.
- [x] Stage 3: aggregate/header/naming/frontier checks; ledger lines 778–802 read directly from ~/workspace/openfallout3/audit/chunks/ledger-S026.tsv (VAs + DAT_ object addresses + verdict 関数がない未実装 all match). Verdicts written below.

## Exe-side findings (independent)
- 26 initializer functions disassembled over 0x00cb2480–0x00cb2e40 (25 rows + frontier), each exactly 28 instructions, ONE distinct normalized signature across all 26; each pushes its object VA and its thunk VA and calls Register via collection vtable slot +4.
- Object VA from initializer push == thunk `mov ecx` for all 26 rows (read individually, never stride-computed); every thunk = `mov ecx,<obj>; jmp 0x00403170`.
- Object image (12 bytes, layout +0 vtable / +4 value bits / +8 name ptr — read from file bytes): vtable = 0x00db3a94 for all 26; every name pointer lands in .rdata; name bytes read byte-exact from .rdata.
- Collection vtable 0x00db3a64 slots read from exe = [0x00403060, 0x00402ef0, 0x00402ba0]; slot +4 = 0x00402ef0 (Register) ✓. Buckets dword @0x00f4d614 = 401 ✓.
- 0x53-gate: all 25 names begin 'f' (0x66), 'i' (0x69) or 's' (0x73); none begins 0x53 → gate branch never taken, all 25 rows ✓.
- Type split independently confirmed: 11 f32 + 9 i32 (#13,15,18–23,25) + 5 string-pointer rows (#1–4, #14).
- String rows, raw bytes at pointed .rdata addresses (single backslashes, NUL-terminated, read byte-exact): 0x00ded654 "Effects\ImpactMeleeBloodSpray01.nif" (35+NUL); 0x00ded694 "Effects\ImpactBallisticMetal01.nif" (34+NUL); 0x00ded6d4 "Effects\ImpactBallisticConcrete01.nif" (37+NUL); 0x00ded71c "Effects\ImpactBallisticWood01.nif" (33+NUL); 0x00ded83c "Your attack has no effect." (26+NUL). Pointer bits stored in each object = exactly these addresses.
- Next-frontier spot-check PASS (all elements): 0x00cb2de0 fCombatGiantCreatureReachMult, object 0x00f609a4 (push == thunk mov ecx), bits 0x40000000 (f32 2.0), thunk 0x00d8dd60, vtable 0x00db3a94. Correctly NOT implemented in the commit (grep: 0 hits in committed setting_collection.rs).

## Code-side findings (commit 2856bb1)
- All 25 statics carry name + value bits byte/bit-exact vs my exe audit (table below). Block array THIRTY_SECOND_BLOCK_SETTINGS order = exe VA order.
- Tests: names+bits asserted for all 25; value_as_f32 reads for the 11 f32 rows (35, 85, 0, 50, 20, 40, 0.1, 10, 0.9, 1.0, 1.5); value_as_i32 for the 9 i32 rows (5, 100, 5, 5, 5, 5, 5, 25, 5); the 5 string rows asserted by value_bits only — exactly the claimed handling.
- Aggregate: CA-32 `[fn(); 800]` array's first 775 entries are an EXACT prefix of CA-31's `[fn(); 775]` array; 800 distinct entries; tail = the 25 new block-32 initializer fns in VA order; aggregate test asserts registered_count 800. Header counts 775→800 / 31→32 ✓ (module doc header: 最初の 800 件 / 32 ブロック). lib.rs adds the THIRTY_SECOND_BLOCK_SETTINGS export (only lib.rs change) ✓.
- Diff shape: setting_collection.rs +299 added lines (my difflib count), lib.rs 1 line replaced — consistent with impl record (300 insertions / 5 deletions total). Added-lines naming grep (FUN_/DAT_/Cls_/GlobalObjectO2, canon-address pattern 0x00……): ZERO hits ✓.
- Test suite not re-run by this lane; impl record's 105 passed / 0 failed is consistent with the code as committed (two new block-32 tests + 800-count aggregate assertions present verbatim).

## String-row precedent judgment
Consistent with RA-CA-31's judgment on the sFirstPersonSkeleton precedent: the precedent IS element-faithful for rows #1–4 and #14. The row's elements are the 12-byte object (vtable / value slot / name pointer) and the Register behavior; the value slot's content in the original is exactly the pointer bits (0x00ded654 / 0x00ded694 / 0x00ded6d4 / 0x00ded71c / 0x00ded83c), and the port stores exactly those bits. The string content at each pointed address is a separate .rdata datum referenced by the object, not part of the object or the initializer; resolving it belongs to the consumer layer. All five pointed strings were independently read byte-exact from the exe this lane (listed above), including sNormalWeaponsResisted → "Your attack has no effect.".

## Per-row verdicts (25/25 PASS)

| # | init VA | object | name | value bits | type | verdict |
|---|---|---|---|---|---|---|
| 1 | 0x00cb2480 | 0x00f60878 | sBloodParticleMeleeDefault | 0x00ded654 → "Effects\ImpactMeleeBloodSpray01.nif" | string ptr | PASS |
| 2 | 0x00cb24e0 | 0x00f60884 | sImpactParticleMetalDefault | 0x00ded694 → "Effects\ImpactBallisticMetal01.nif" | string ptr | PASS |
| 3 | 0x00cb2540 | 0x00f60890 | sImpactParticleConcreteDefault | 0x00ded6d4 → "Effects\ImpactBallisticConcrete01.nif" | string ptr | PASS |
| 4 | 0x00cb25a0 | 0x00f6089c | sImpactParticleWoodDefault | 0x00ded71c → "Effects\ImpactBallisticWood01.nif" | string ptr | PASS |
| 5 | 0x00cb2600 | 0x00f608a8 | fDeathForceForceMin | 0x420c0000 | f32 35 | PASS |
| 6 | 0x00cb2660 | 0x00f608b4 | fDeathForceForceMax | 0x42aa0000 | f32 85 | PASS |
| 7 | 0x00cb26c0 | 0x00f608c0 | fDeathForceDamageMin | 0x00000000 | f32 0 | PASS |
| 8 | 0x00cb2720 | 0x00f608cc | fDeathForceDamageMax | 0x42480000 | f32 50 | PASS |
| 9 | 0x00cb2780 | 0x00f608d8 | fDeathForceRangedForceMin | 0x41a00000 | f32 20 | PASS |
| 10 | 0x00cb27e0 | 0x00f608e4 | fDeathForceRangedForceMax | 0x42200000 | f32 40 | PASS |
| 11 | 0x00cb2840 | 0x00f608f0 | fDeathForceRangedDamageMin | 0x3dcccccd | f32 0.1 | PASS |
| 12 | 0x00cb28a0 | 0x00f608fc | fDeathForceRangedDamageMax | 0x41200000 | f32 10 | PASS |
| 13 | 0x00cb2900 | 0x00f60908 | iAINPCRacePowerChance | 0x00000005 | i32 5 | PASS |
| 14 | 0x00cb2960 | 0x00f60914 | sNormalWeaponsResisted | 0x00ded83c → "Your attack has no effect." | string ptr | PASS |
| 15 | 0x00cb29c0 | 0x00f60920 | iCombatHighPriorityModifier | 0x00000064 | i32 100 | PASS |
| 16 | 0x00cb2a20 | 0x00f6092c | fAICombatUnreachableTargetPriorityMult | 0x3f666666 | f32 0.9 | PASS |
| 17 | 0x00cb2a80 | 0x00f60938 | fAICombatNoTargetLOSPriorityMult | 0x3f800000 | f32 1.0 | PASS |
| 18 | 0x00cb2ae0 | 0x00f60944 | iPerkAttackDisarmChance | 0x00000005 | i32 5 | PASS |
| 19 | 0x00cb2b40 | 0x00f60950 | iPerkBlockDisarmChance | 0x00000005 | i32 5 | PASS |
| 20 | 0x00cb2ba0 | 0x00f6095c | iPerkBlockStaggerChance | 0x00000005 | i32 5 | PASS |
| 21 | 0x00cb2c00 | 0x00f60968 | iPerkMarksmanKnockdownChance | 0x00000005 | i32 5 | PASS |
| 22 | 0x00cb2c60 | 0x00f60974 | iPerkMarksmanParalyzeChance | 0x00000005 | i32 5 | PASS |
| 23 | 0x00cb2cc0 | 0x00f60980 | iPerkHandToHandBlockRecoilChance | 0x00000019 | i32 25 | PASS |
| 24 | 0x00cb2d20 | 0x00f6098c | fPerkLightArmorMasterRatingMult | 0x3fc00000 | f32 1.5 | PASS |
| 25 | 0x00cb2d80 | 0x00f60998 | iPerkLightArmorMasterMinSum | 0x00000005 | i32 5 | PASS |

Every row: object VA from BOTH initializer push and thunk mov ecx (equal), vtable 0x00db3a94, name bytes byte-exact from .rdata, value bits bit-exact in both the exe object image and the committed static, Register slot +4 = 0x00402ef0, 401 buckets, 0x53-gate not taken.

## Result
**25/25 PASS, 0 FAIL.** No element discrepancy found in slice 32. No ledgers or code edited by this lane.
- Lane DONE 2026-12-05 ~11:36 JST.
