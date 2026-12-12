# S2-RA-F3BLK-CA-34 status — independent re-audit of F3BLK-CA slice 34

- Lane: S2-RA-F3BLK-CA-34 (VM re-audit, OpenFallout3 STEP 2). Start: 2026-12-05 11:42 JST.
- Scope: 25 Setting-initializer rows, ledger-S026 lines 828–852, VA 0x00cb3740–0x00cb4040. Commit under audit: 9eea69e12edc434371c83c80e9fca28d88297deb on PC worktree A:\Project\openfo3-s2-w05 (branch port/s2-w05, stacked on CA-33 @ f19f8c3).
- Implementation record: ~/workspace/openfallout3/S2-W3-F3BLK-CA-34-STATUS.md (read first, per Improvement #21).
- Evidence basis: REAL exe VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, expected MD5 cca1519163124089e768cfe336c416a5. Committed code read via PC `git show` (binary-safe).
- Method: per-row element audit — name bytes from .rdata, value bits, type per row, object VA from BOTH initializer push and thunk `mov ecx`, vtable 0x00db3a94, 401 buckets, Register slot +4 = 0x00402ef0, 0x53-gate per row. Claimed type split: 18 f32 + 7 i32, no strings. Plus aggregate prefix (825 exact prefix, 850 distinct, tail 25 new in VA order), header counts 825→850 / 33→34, naming grep on added lines, next-frontier spot-check (0x00cb40a0 fBloodSplatterMaxSize, obj 0x00f60bfc, bits 0x3e000000, thunk 0x00d8e080).
- Do NOT edit ledgers or code.

## Stages
- [x] Stage 1: exe MD5 cca1519163124089e768cfe336c416a5 VERIFIED. Independent audit (ra-ca34/audit2.py): all 25 rows + frontier — names from .rdata byte-exact, value bits, object VA identical from initializer push AND thunk mov ecx, every thunk `mov ecx,obj; jmp 0x403170`, vtable 0x00db3a94 all rows, ONE normalized signature across 26 initializers, buckets dword @0x00f4d614 = 401, collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0 (+4 Register), 0x00402ba0], gate first bytes only 0x66 ('f') / 0x69 ('i'), never 0x53. Type split exe-side: 18 'f' rows + 7 'i' rows (#14–20), no 's'/string rows.
- [x] Stage 2: PC HEAD verified = 9eea69e12edc434371c83c80e9fca28d88297deb, parent f19f8c3 (CA-33), branch port/s2-w05, tree clean. Files fetched via `git show` (ssh transport strips CR; CRLF-restored SHA-256 matches impl record exactly: setting_collection.rs ab2ca2b4…, lib.rs 9b7ae951…). All 25 committed statics carry name + value bits exact vs my exe audit (ra-ca34/compare.py). Block-34 test: expected (name,bits) table 25/25 exact; 18 value_as_f32 reads + 7 value_as_i32 reads in exe order, i32 literals 75/50/50/50/50/50/10 exact; register/lookup test present; aggregate test asserts registered_count 850 and block-34[24] lookup.
- [x] Stage 3: aggregate — new array 850 entries, all distinct, first 825 EXACT prefix of CA-33 (f19f8c3) base array, tail = the 25 block-34 initializer fns in exe VA order (mapped via initialize_setting bodies to the block-34 statics in order). Header counts 850 / 34th block present; lib.rs exports THIRTY_FOURTH_BLOCK_SETTINGS; bucket const = 401 in code. Naming grep on the commit diff (300 added lines, 2 files, 300 insertions/5 deletions): ZERO hits for FUN_/DAT_/Cls_/GlobalObjectO2 and canon-address patterns. Frontier fBloodSplatterMaxSize / BLOOD_SPLATTER_MAX_SIZE absent from code (not implemented). Ledger-S026 lines 828–852 confirmed = VA 0x00cb3740–0x00cb4040 in order, all 関数がない未実装.
- [x] Stage 4: verdicts below. DONE 2026-12-05.

## Per-row verdicts (25/25 PASS)

| # | VA | name | verdict | notes |
|---|---|---|---|---|
| 1 | 0x00cb3740 | fCheckPositionFallDistance | PASS | obj 0x00f60ad0 (push==thunk), bits 0x42900000, f32 |
| 2 | 0x00cb37a0 | fAICombatSlopeDifference | PASS | obj 0x00f60adc, bits 0x42400000, f32 |
| 3 | 0x00cb3800 | fPhysicsDamage1Mass | PASS | obj 0x00f60ae8, bits 0x41200000, f32 |
| 4 | 0x00cb3860 | fPhysicsDamage2Mass | PASS | obj 0x00f60af4, bits 0x42480000, f32 |
| 5 | 0x00cb38c0 | fPhysicsDamage3Mass | PASS | obj 0x00f60b00, bits 0x42c80000, f32 |
| 6 | 0x00cb3920 | fPhysicsDamage1Damage | PASS | obj 0x00f60b0c, bits 0x3f800000, f32 |
| 7 | 0x00cb3980 | fPhysicsDamage2Damage | PASS | obj 0x00f60b18, bits 0x40a00000, f32 |
| 8 | 0x00cb39e0 | fPhysicsDamage3Damage | PASS | obj 0x00f60b24, bits 0x41200000, f32 |
| 9 | 0x00cb3a40 | fPhysicsDamageSpeedBase | PASS | obj 0x00f60b30, bits 0x3f800000, f32 |
| 10 | 0x00cb3aa0 | fPhysicsDamageSpeedMult | PASS | obj 0x00f60b3c, bits 0x38d1b717, f32 |
| 11 | 0x00cb3b00 | fPhysicsDamageSpeedMin | PASS | obj 0x00f60b48, bits 0x43fa0000, f32 |
| 12 | 0x00cb3b60 | fGetHitPainMult | PASS | obj 0x00f60b54, bits 0x3fc00000, f32 |
| 13 | 0x00cb3bc0 | fBeamWidthDefault | PASS | obj 0x00f60b60, bits 0x40a00000, f32 |
| 14 | 0x00cb3c20 | iMessIntactLimbDismemberChance | PASS | obj 0x00f60b6c, i32 75 |
| 15 | 0x00cb3c80 | iMessIntactLimbExplodeBonus | PASS | obj 0x00f60b78, i32 50 |
| 16 | 0x00cb3ce0 | iMessCrippledLimbExplodeBonus | PASS | obj 0x00f60b84, i32 50 |
| 17 | 0x00cb3d40 | iMessTargetedLimbExplodeBonus | PASS | obj 0x00f60b90, i32 50 |
| 18 | 0x00cb3da0 | iMessTorsoExplodeChance | PASS | obj 0x00f60b9c, i32 50 |
| 19 | 0x00cb3e00 | iCombatCrippledTorsoHitStaggerChance | PASS | obj 0x00f60ba8, i32 50 |
| 20 | 0x00cb3e60 | iDismemberBloodDecalCount | PASS | obj 0x00f60bb4, i32 10 |
| 21 | 0x00cb3ec0 | fExplodeLimbRemovalDelay | PASS | obj 0x00f60bc0, bits 0x3e800000, f32 |
| 22 | 0x00cb3f20 | fExplodeLimbRemovalDelayVATS | PASS | obj 0x00f60bcc, bits 0x3e800000, f32 |
| 23 | 0x00cb3f80 | fBloodSplatterDuration | PASS | obj 0x00f60bd8, bits 0x40a00000, f32 |
| 24 | 0x00cb3fe0 | fBloodSplatterFadeStart | PASS | obj 0x00f60be4, bits 0x3f4ccccd, f32 |
| 25 | 0x00cb4040 | fBloodSplatterMinSize | PASS | obj 0x00f60bf0, bits 0x3ccccccd, f32 |

Common elements verified for every row: vtable dword at object = 0x00db3a94; thunk = `mov ecx,<same obj>; jmp 0x00403170`; initializer signature identical (one normalized signature across all 26 incl. frontier); 0x53-gate never taken (first bytes 0x66/0x69 only); collection vtable 0x00db3a64 slot +4 = 0x00402ef0 (Register); buckets = 401.
Next-frontier spot-check PASS: 0x00cb40a0 fBloodSplatterMaxSize, obj 0x00f60bfc, bits 0x3e000000, thunk 0x00d8e080 — all confirmed in exe; not present in committed code.
Type split confirmed independently: 18 f32 + 7 i32, no string rows.
FAIL count: 0. No ledgers or code edited.
