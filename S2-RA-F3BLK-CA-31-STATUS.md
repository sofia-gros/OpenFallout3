# S2-RA-F3BLK-CA-31 status — independent element-level re-audit of F3BLK-CA slice 31

- Lane start: 2026-12-05 11:24 JST. Lane: S2-RA-F3BLK-CA-31 (VM re-audit, OpenFallout3 STEP 2).
- Scope: 25 Setting-initializer rows, ledger-S026 lines 753–777, implemented at commit 1a4d51c2decd9508074b68bdf7390e84d8107b60 on PC worktree A:\Project\openfo3-s2-w05 (branch port/s2-w05, stacked on CA-30 @ 9c68a29).
- Baseline: implementation record ~/workspace/openfallout3/S2-W3-F3BLK-CA-31-STATUS.md (read first, per Improvement #21).
- Evidence basis: REAL exe, VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (re-verified this lane at start).
- Audit per row, element-by-element: name bytes from .rdata, value bits, type per row, object VA from BOTH initializer push and thunk `mov ecx` (never stride-computed), vtable 0x00db3a94, 401 buckets, Register slot +4 = 0x00402ef0, 0x53-gate analysis per row.
- String rows (#22–25): independently verify pointer bits stored in object, exact NUL-terminated string bytes at each pointed .rdata address, and judge whether the sFirstPersonSkeleton precedent (pointer bits stored, value_bits asserted) is element-faithful or whether string CONTENT is an element the port must carry.
- Aggregate: first 750 entries exact prefix of CA-30's array, 775 distinct, tail = 25 new in VA order; header counts 750→775 / 30→31; naming grep on added lines; next-frontier spot-check (0x00cb2480 sBloodParticleMeleeDefault, object 0x00f60878, bits 0x00ded654 → "Effects\ImpactMeleeBloodSpray01.nif", thunk 0x00d8dbd0).
- Deliverable: per-row PASS/FAIL verdicts (25 rows) in THIS file. No ledger or code edits.

## Stage log
- [x] Status file created; implementation record read; exe MD5 re-verified.
- [x] Stage 1: independent exe audit (own PE parse in Python + objdump disassembly; NO reuse of the impl lane's audit.py). Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca31/ (ra_audit.py, ra_audit_out.json).
- [x] Stage 2: committed code fetched via `git show` from PC worktree (HEAD 1a4d51c verified, parent 9c68a29, tree clean). CRLF-normalized SHA-256 of fetched files match the impl record exactly: setting_collection.rs 92eb9a09…, lib.rs a141556f… (CA-30: e45e848c… / acf1ec21…). Per-row comparison done.
- [x] Stage 3: aggregate/header/naming/frontier checks; ledger lines 753–777 read directly from ~/workspace/openfallout3/audit/chunks/ledger-S026.tsv (VAs + DAT_ object addresses + verdict 関数がない未実装 all match). Verdicts written below.

## Exe-side findings (independent)
- 26 initializer functions found by SEH-prologue scan over 0x00cb1b20–0x00cb24e0 (25 rows + frontier), each exactly 28 instructions, identical shape; each pushes its object VA and its thunk VA and calls Register via collection vtable slot +4.
- Object VA from initializer push == thunk `mov ecx` for all 26 rows (read individually, never stride-computed); every thunk = `mov ecx,<obj>; jmp 0x00403170`.
- Object image (12 bytes, layout +0 vtable / +4 value bits / +8 name ptr — independently confirmed from file bytes): vtable = 0x00db3a94 for all 26; every name pointer lands in .rdata; name bytes read byte-exact from .rdata.
- Collection vtable 0x00db3a64 slots read from exe = [0x00403060, 0x00402ef0, 0x00402ba0]; slot +4 = 0x00402ef0 (Register) ✓. Buckets dword @0x00f4d614 = 401 ✓.
- 0x53-gate: all 25 names begin 'f' (0x66), 'i' (0x69) or 's' (0x73); none begins 0x53 → gate branch never taken, all 25 rows ✓.
- Type split independently confirmed: 19 f32 + 2 i32 (#2 iMineDisarmExperience=0, #9 iProjectileMineShooterCanTrigger=0) + 4 string-pointer rows (#22–25).
- String rows, raw bytes at pointed .rdata addresses (single backslashes, NUL-terminated, read byte-exact): 0x00ded580 "Effects\BloodSpray.nif" (22+NUL); 0x00ded5b0 "Gore\BloodSprayLimb01.nif" (25+NUL); 0x00ded5e8 "Gore\RobotLimbSpray01.nif" (25+NUL); 0x00ded624 "Effects\blooddecal.dds" (22+NUL). Pointer bits stored in each object = exactly these addresses.
- Next-frontier spot-check PASS (all elements): 0x00cb2480 sBloodParticleMeleeDefault, object 0x00f60878 (push == thunk mov ecx), bits 0x00ded654 → "Effects\ImpactMeleeBloodSpray01.nif" (35+NUL), thunk 0x00d8dbd0, vtable 0x00db3a94. Correctly NOT implemented in the commit.

## Code-side findings (commit 1a4d51c)
- All 25 statics carry name + value bits byte/bit-exact vs my exe audit (table below). Block array THIRTY_FIRST_BLOCK_SETTINGS order = exe VA order.
- Tests: names+bits asserted for all 25; value_as_f32 reads for the 19 f32 rows; value_as_i32 = 0 for the 2 i32 rows; the 4 string rows asserted by value_bits only — exactly the claimed handling.
- Aggregate: CA-31 `[fn(); 775]` array's first 750 entries are an EXACT prefix of CA-30's `[fn(); 750]` array; 775 distinct entries; tail = the 25 new block-31 initializer fns in VA order; aggregate test asserts registered_count 775. Header counts 750→775 / 30→31 ✓ (module doc header). lib.rs adds the THIRTY_FIRST_BLOCK_SETTINGS export (only lib.rs change) ✓.
- Diff shape: setting_collection.rs +299/−4, lib.rs +1/−1 (total 300/5) — matches impl record. Added-lines naming grep (FUN_/DAT_/Cls_/GlobalObjectO2, canon-address pattern 0x00……): ZERO hits ✓.
- Test suite not re-run by this lane; impl record's 103 passed / 0 failed is consistent with the code as committed (two new block-31 tests + 775-count aggregate assertions present verbatim).

## String-row precedent judgment
The sFirstPersonSkeleton precedent (block 7) stores only the pointer bits (0x00de9180) and asserts value_bits; its pointed string "Characters\_1stPerson\Skeleton.NIF" was independently re-verified in the exe at 0x00de9180 this lane. JUDGMENT: the precedent IS element-faithful for rows #22–25. The row's elements are the 12-byte object (vtable / value slot / name pointer) and the Register behavior; the value slot's content in the original is exactly the pointer bits, and the port stores exactly those bits. The string content is a separate .rdata datum referenced by the object, not part of the object or the initializer; resolving it belongs to the consumer layer (the same layer that will one day dereference the precedent row). Non-blocking observation: block 7 documents its pointed-to string in a comment, block 31 does not document the four strings anywhere in the port code — a documentation gap only, no element differs.

## Per-row verdicts (25/25 PASS)

| # | init VA | object | name | value bits | type | verdict |
|---|---|---|---|---|---|---|
| 1 | 0x00cb1b20 | 0x00f6074c | fMineExteriorRadiusMult | 0x3f800000 | f32 1.0 | PASS |
| 2 | 0x00cb1b80 | 0x00f60758 | iMineDisarmExperience | 0x00000000 | i32 0 | PASS |
| 3 | 0x00cb1be0 | 0x00f60764 | fArrowOptimalDistance | 0x447a0000 | f32 1000 | PASS |
| 4 | 0x00cb1c40 | 0x00f60770 | fArrowMaxDistance | 0x44fa0000 | f32 2000 | PASS |
| 5 | 0x00cb1ca0 | 0x00f6077c | fGrenadeRestitution | 0x00000000 | f32 0 | PASS |
| 6 | 0x00cb1d00 | 0x00f60788 | fGrenadeFriction | 0x00000000 | f32 0 | PASS |
| 7 | 0x00cb1d60 | 0x00f60794 | fProjectileInventoryGrenadeTimer | 0x40000000 | f32 2 | PASS |
| 8 | 0x00cb1dc0 | 0x00f607a0 | fProjectileInventoryGrenadeFreakoutTime | 0x3f000000 | f32 0.5 | PASS |
| 9 | 0x00cb1e20 | 0x00f607ac | iProjectileMineShooterCanTrigger | 0x00000000 | i32 0 | PASS |
| 10 | 0x00cb1e80 | 0x00f607b8 | fRockitDamageBonusWeightMult | 0x00000000 | f32 0 | PASS |
| 11 | 0x00cb1ee0 | 0x00f607c4 | fRockitDamageBonusWeightMin | 0x00000000 | f32 0 | PASS |
| 12 | 0x00cb1f40 | 0x00f607d0 | fMinesDelayMin | 0x3dcccccd | f32 0.1 | PASS |
| 13 | 0x00cb1fa0 | 0x00f607dc | fMinesBlinkMax | 0x40000000 | f32 2 | PASS |
| 14 | 0x00cb2000 | 0x00f607e8 | fMinesBlinkSlow | 0x3e800000 | f32 0.25 | PASS |
| 15 | 0x00cb2060 | 0x00f607f4 | fMinesBlinkFast | 0x3dcccccd | f32 0.1 | PASS |
| 16 | 0x00cb20c0 | 0x00f60800 | fEnemyHealthBarTimer | 0x40b00000 | f32 5.5 | PASS |
| 17 | 0x00cb2120 | 0x00f6080c | fCombatMaxHoldScore | 0x41f00000 | f32 30 | PASS |
| 18 | 0x00cb2180 | 0x00f60818 | fWeaponClutterKnockMult | 0x443b8000 | f32 750 | PASS |
| 19 | 0x00cb21e0 | 0x00f60824 | fWeaponClutterKnockMaxWeaponMass | 0x40a00000 | f32 5 | PASS |
| 20 | 0x00cb2240 | 0x00f60830 | fWeaponClutterKnockMinClutterMass | 0x41700000 | f32 15 | PASS |
| 21 | 0x00cb22a0 | 0x00f6083c | fWeaponClutterKnockBipedScale | 0x40a00000 | f32 5 | PASS |
| 22 | 0x00cb2300 | 0x00f60848 | sBloodParticleDefault | 0x00ded580 → "Effects\BloodSpray.nif" | string ptr | PASS |
| 23 | 0x00cb2360 | 0x00f60854 | sDismemberParticleDefault | 0x00ded5b0 → "Gore\BloodSprayLimb01.nif" | string ptr | PASS |
| 24 | 0x00cb23c0 | 0x00f60860 | sDismemberRobotParticleDefault | 0x00ded5e8 → "Gore\RobotLimbSpray01.nif" | string ptr | PASS |
| 25 | 0x00cb2420 | 0x00f6086c | sBloodTextureDefault | 0x00ded624 → "Effects\blooddecal.dds" | string ptr | PASS |

Every row: object VA from BOTH initializer push and thunk mov ecx (equal), vtable 0x00db3a94, name bytes byte-exact from .rdata, value bits bit-exact in both the exe object image and the committed static, Register slot +4 = 0x00402ef0, 401 buckets, 0x53-gate not taken.

## Result
**25/25 PASS, 0 FAIL.** No element discrepancy found in slice 31. No ledgers or code edited by this lane.
- Lane DONE 2026-12-05 ~11:31 JST.
