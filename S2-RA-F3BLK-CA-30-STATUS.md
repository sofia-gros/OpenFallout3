# S2-RA-F3BLK-CA-30 status — INDEPENDENT ELEMENT RE-AUDIT of CA-30 @ 9c68a29 — RA PASS (25/25)

- Lane: 2026-12-05 11:17–11:24 JST, VM (PC read-only via ssh-pc.sh `git show`; the `git archive` ssh-stdout transfer truncated at ~10 MB on both commits, so the two audited files were fetched per-file via `git show`, binary-safe). Audit only — no commits/ledger edits/code edits/pushes. Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca30/ (audit.py, audit_out.txt, exe_rows.json, port_compare.py, port_compare.txt, tree_{base,new}/).
- Target: commit 9c68a297ae41a0b4f6e190f8e7d78a2d21be9cfc on PC worktree A:\Project\openfo3-s2-w05 (HEAD verified == 9c68a29, tree clean, parent == 9bdfd5e CA-29 audited commit). 25 rows, VA 0x00cb11c0–0x00cb1ac0, ledger-S026 lines 728–752 (re-read this lane from ~/workspace/openfallout3/audit/chunks/ledger-S026.tsv: exactly these 25 VAs in order, all 関数がない未実装， object DAT_ addresses matching the exe reads below; line 753 = frontier 0x00cb1b20).
- Evidence basis: REAL-EXE VAs — VM exe copy MD5 cca1519163124089e768cfe336c416a5 (re-verified this lane). All exe facts below are from THIS lane's own capstone disassembly, not the implementation record.

## Chain continuity (vs CA-29 @ 9bdfd5e)
- PC `git diff --stat 9bdfd5e..9c68a29`: exactly 2 files — crates/fo3_ui/src/lib.rs, crates/fo3_ui/src/setting_collection.rs; 300 insertions / 5 deletions (matches implementation record).
- Fetched-file SHA-256 (CRLF-normalized, matching the records' raw-byte convention): base setting_collection.rs 7c0b801c… / lib.rs c9fc117c… (== CA-29 post-commit hashes); new setting_collection.rs e45e848c… / lib.rs acf1ec21… (== CA-30 record's transferred-file hashes).
- Removed lines in setting_collection.rs diff: ONLY the header count comment (725→750, 29→30 blocks), the aggregate array size (725→750), and the registered_count assert (725→750). No earlier block altered. lib.rs diff: single export line rewritten to add THIRTIETH_BLOCK_SETTINGS.
- Header counts: 725→750, blocks 29→30 verified in the new file header.

## AGGREGATE INITIALIZER ARRAY — prefix verification
- **First 725 entries of the new 750-entry aggregate array are an EXACT entry-by-entry prefix of the CA-29 base array: prefix mismatches = [] (zero).**
- No duplicate entries in the new aggregate (750 entries, 750 distinct). Tail (entries 725–749) == the 25 new block-30 initializer fns, in exe VA order. Aggregate declared size 750, actual count 750, registered_count assert 750 present. Total statics in new file = 750; total init fns = 750.

## Exe-side shared facts (this lane's disassembly)
- All 25 initializers + frontier share ONE identical 28-instruction normalized signature (26/26 in one signature class). All calls per initializer: [0x403080, edx, 0xc00d1f].
- All 25 thunks: `mov ecx, <obj>; jmp 0x00403170`, with obj == the initializer's pushed object VA — 25/25 (object VAs read from BOTH places per row, never stride-computed).
- All 25 objects: vtable 0x00db3a94. Buckets dword @0x00f4d614 = 401 re-read. Collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] — slot +4 = Register 0x00402ef0.
- Type split CONFIRMED independently: 22 f32 rows + 3 i32 rows (#16 iAimingNumIterations bits 0x0000000a = 10, #17 iArrowInventoryChance bits 0x00000032 = 50, #18 iArrowMaxRefCount bits 0x0000000f = 15). Port block test reads 22 via value_as_f32() + 3 via value_as_i32(), with all three i32 names/values asserted.
- 0x53-gate re-verified per row for THIS slice: 22 names start 'f' (0x66), 3 names start 'i' (0x69) — gate branch never taken for all 25 rows.
- Frontier-bits correction CONFIRMED: 0x44dac000 decodes to f32 **1750.0** (this lane's own decode) — CA-29's 1755.0 gloss was wrong, CA-30's correction is right; the bits themselves always agreed.
- Naming grep on added lines (diff base→new): decompiler identifiers (FUN_/DAT_/Cls_/GlobalObjectO2) = 0; canon-address-like literals (0x00xxxxxx) = 0. (lib.rs FUN_ count 26 exists identically in base and new — pre-existing, not on added lines.)
- Frontier spot-check (NOT implemented, correctly absent from port): 0x00cb1b20 fMineExteriorRadiusMult, obj 0x00f6074c (push == thunk mov ecx), bits 0x3f800000 (f32 1.0), thunk 0x00d8da40, vtable 0x00db3a94 — all confirmed in exe; name absent from new port code.

## Per-row verdicts
Elements per row: (a) initializer push VA == thunk mov-ecx VA; (b) name at object name-pointer byte-exact vs port (unique in port); (c) value bits identical exe vs port static; (d) thunk jmp 0x00403170 + shared signature; (e) first byte 0x66/0x69 (0x53-gate never taken).

| # | VA | object | name | exe bits | port bits | (a)–(e) | verdict |
|---|---|---|---|---|---|---|---|
| 1 | 0x00cb11c0 | 0x00f60620 | fVATSTargetFOVMultFarDist | 0x44dac000 | 0x44dac000 | all proven | PASS |
| 2 | 0x00cb1220 | 0x00f6062c | fVATSTargetFOVMinDist | 0x43160000 | 0x43160000 | all proven | PASS |
| 3 | 0x00cb1280 | 0x00f60638 | fVATSTargetFOVMinFOV | 0x3fc00000 | 0x3fc00000 | all proven | PASS |
| 4 | 0x00cb12e0 | 0x00f60644 | fVATSTargetRotateMult | 0x3ecccccd | 0x3ecccccd | all proven | PASS |
| 5 | 0x00cb1340 | 0x00f60650 | fVATSTargetScanRotateMult | 0x3f333333 | 0x3f333333 | all proven | PASS |
| 6 | 0x00cb13a0 | 0x00f6065c | fVATSTargetActorZMultNear | 0x3f4ccccd | 0x3f4ccccd | all proven | PASS |
| 7 | 0x00cb1400 | 0x00f60668 | fVATSTargetActorZMultFar | 0x3e4ccccd | 0x3e4ccccd | all proven | PASS |
| 8 | 0x00cb1460 | 0x00f60674 | fVATSTargetActorZMultFarDist | 0x432f0000 | 0x432f0000 | all proven | PASS |
| 9 | 0x00cb14c0 | 0x00f60680 | fVATSTargetActorHeightPanMult | 0x3e4ccccd | 0x3e4ccccd | all proven | PASS |
| 10 | 0x00cb1520 | 0x00f6068c | fVATSMoveCameraXPercent | 0x00000000 | 0x00000000 | all proven | PASS |
| 11 | 0x00cb1580 | 0x00f60698 | fVATSMoveCameraYPercent | 0x3e19999a | 0x3e19999a | all proven | PASS |
| 12 | 0x00cb15e0 | 0x00f606a4 | fVATSMoveCameraMaxSpeed | 0x469c4000 | 0x469c4000 | all proven | PASS |
| 13 | 0x00cb1640 | 0x00f606b0 | fVATSMoveCameraLimbPercent | 0x3dcccccd | 0x3dcccccd | all proven | PASS |
| 14 | 0x00cb16a0 | 0x00f606bc | fVATSMoveCameraLimbMult | 0x3eb33333 | 0x3eb33333 | all proven | PASS |
| 15 | 0x00cb1700 | 0x00f606c8 | fProjectileMaxDistance | 0x47000000 | 0x47000000 | all proven | PASS |
| 16 | 0x00cb1760 | 0x00f606d4 | iAimingNumIterations | 0x0000000a (i32 10) | 0x0000000a | all proven | PASS |
| 17 | 0x00cb17c0 | 0x00f606e0 | iArrowInventoryChance | 0x00000032 (i32 50) | 0x00000032 | all proven | PASS |
| 18 | 0x00cb1820 | 0x00f606ec | iArrowMaxRefCount | 0x0000000f (i32 15) | 0x0000000f | all proven | PASS |
| 19 | 0x00cb1880 | 0x00f606f8 | fArrowFakeMass | 0x3e800000 | 0x3e800000 | all proven | PASS |
| 20 | 0x00cb18e0 | 0x00f60704 | fProjectileCollisionImpulseScale | 0x3f800000 | 0x3f800000 | all proven | PASS |
| 21 | 0x00cb1940 | 0x00f60710 | fProjectileKnockMultClutter | 0x3e19999a | 0x3e19999a | all proven | PASS |
| 22 | 0x00cb19a0 | 0x00f6071c | fProjectileKnockMultProp | 0x3f800000 | 0x3f800000 | all proven | PASS |
| 23 | 0x00cb1a00 | 0x00f60728 | fProjectileKnockMultBiped | 0x3fe00000 | 0x3fe00000 | all proven | PASS |
| 24 | 0x00cb1a60 | 0x00f60734 | fProjectileKnockMultTrap | 0x3d4ccccd | 0x3d4ccccd | all proven | PASS |
| 25 | 0x00cb1ac0 | 0x00f60740 | fProjectileKnockMinMass | 0x40a00000 | 0x40a00000 | all proven | PASS |

## Summary
- **RA PASS — 25/25 rows, every element proven against the real exe.** No FAIL, no element left unverified.
- All CA-30 claims independently confirmed: 22 f32 + 3 i32 type split with the exact i32 values (10/50/15); aggregate prefix (first 725 exact, 750 distinct, tail = 25 new in VA order); header counts 725→750 / 29→30; frontier-bits correction (0x44dac000 = 1750.0); naming grep clean on added lines; next-frontier note spot-checked correct.
- No ledgers or code edited by this lane. Lane DONE 2026-12-05 ~11:24 JST.
