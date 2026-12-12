# S2-RA-F3BLK-CA-28 status — INDEPENDENT ELEMENT RE-AUDIT of CA-28 @ 2696c7b

- Lane: 2026-12-05 10:51–11:00 JST, VM only (PC read-only via ssh-pc.sh git archive + scp, options inline+quoted). Audit only — no commits/ledger edits/flips/pushes.
- Target: commit 2696c7b940561deee831155536fe7b7413c43788 on PC worktree A:\Project\openfo3-s2-w05 (PC HEAD verified == 2696c7b, tree clean), base = CA-27 audited 8a3acd97352f06e6a3acd27f8b6cca21b321b18e.
- Scope: 25 rows, ledger-S026.tsv, crates/fo3_ui/src/setting_collection.rs TWENTY_EIGHTH_BLOCK_SETTINGS, VA 0x00caff00–0x00cb0800.
- Evidence basis: REAL-EXE VAs — VM exe copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (re-verified this lane, matches brief). Scripts/output: step2-scratch-ra-ca28/audit.py / audit_out.txt / exe_rows.json / port_compare.py / port_compare.txt.

## Chain continuity (element 1)
- PC `git diff --stat 8a3acd9 2696c7b` = exactly 2 files (crates/fo3_ui/src/setting_collection.rs, crates/fo3_ui/src/lib.rs), 300 insertions / 5 deletions — identical shape to the implementation record.
- Tar SHA-256 (PC certutil == VM sha256sum): new d77675d6b1282d08022848efe357a0a3c89f7eade4dfe98f4ffdd7d8c3afc728; base 0f992aeb17083e9a9d3fedd8a6d922751a43fd9513c6b89f29c83958b744b5b8 (== RA-CA-27's recorded hash for 8a3acd9).
- Base file hashes == CA-27 recorded post-commit hashes (setting_collection.rs 5642d5d4…, lib.rs 211eea66…); new file hashes == implementation record's transferred-file hashes (31e386b2…, 669a555e…).
- Diff removed lines are ONLY: the two header doc lines carrying the old counts, `let initializers: [fn(); 675]`, and the `registered_count(), 675` assert — no earlier block altered. Aggregate initializer: base 675 entries are an exact prefix of the new 700; new tail == the 25 block-28 init fns in exe order. Header counts 675→700, blocks 27→28; lib.rs change is the single export line adding TWENTY_EIGHTH_BLOCK_SETTINGS. Count assert `registered_count(), 700` present.
- Port statics total = 700; frontier name fGunDecalCameraDistance NOT present in new code (correctly not implemented).

## Exe audit summary (independent disassembly, this lane)
- All 25 initializers + frontier (0x00cb0860) share ONE identical 28-instruction normalized signature (26/26); calls per initializer = [0x00403080 ensure-singleton, edx (collection vtable +4), 0x00c00d1f atexit thunk].
- All 25 thunks verified exactly `mov ecx,<obj>; jmp 0x00403170` with obj == the initializer's pushed object VA (thunk_ok=True 25/25) — object VAs read from BOTH push and thunk, never stride (observed deltas +0xc objects / +0x10 thunks are a consequence, not an input).
- All 25 objects carry vtable 0x00db3a94. Buckets dword @0x00f4d614 = 401 re-read. Collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] — slot +4 = 0x00402ef0 Register, as canon.
- Type: the port's GameSetting stores raw value bits with f32/i32 as reinterpretations of the same slot (the exe's 12-byte object model); per-row type follows the canon name-prefix rule. ALL 25 exe names start with byte 0x66 ('f') — every row is f32-typed, NO i32 row in this slice (record's all-f32 claim independently confirmed). Block test reads all 25 via value_as_f32 (25 reads, 0 i32 reads).
- 0x53-gate: first byte of every name = 0x66 ('f') — the destructor-cleanup gate branch is never taken for this slice (re-verified per row from exe bytes, not trusted from the record).

## Per-row verdicts (object VA = initializer push AND thunk mov ecx; name = exe string at object name pointer, byte-exact vs port literal; bits = exe object value slot vs port static)

| # | VA | object | name (exe byte-exact) | value bits (f32) | thunk | verdict |
|---|---|---|---|---|---|---|
| 1 | 0x00caff00 | 0x00f603c8 | fGunSpreadCondMult | 0xbf800000 (-1.0) | 0x00d8d590 | PASS |
| 2 | 0x00caff60 | 0x00f603d4 | fGunSpreadSkillBase | 0x3f800000 (1.0) | 0x00d8d5a0 | PASS |
| 3 | 0x00caffc0 | 0x00f603e0 | fGunSpreadSkillMult | 0xbc23d70a (-0.01) | 0x00d8d5b0 | PASS |
| 4 | 0x00cb0020 | 0x00f603ec | fGunSpreadArmBase | 0x3f800000 (1.0) | 0x00d8d5c0 | PASS |
| 5 | 0x00cb0080 | 0x00f603f8 | fGunSpreadArmMult | 0xbf800000 (-1.0) | 0x00d8d5d0 | PASS |
| 6 | 0x00cb00e0 | 0x00f60404 | fGunSpreadNPCArmBase | 0x3f000000 (0.5) | 0x00d8d5e0 | PASS |
| 7 | 0x00cb0140 | 0x00f60410 | fGunSpreadNPCArmMult | 0x3f800000 (1.0) | 0x00d8d5f0 | PASS |
| 8 | 0x00cb01a0 | 0x00f6041c | fGunSpreadHeadBase | 0x3f800000 (1.0) | 0x00d8d600 | PASS |
| 9 | 0x00cb0200 | 0x00f60428 | fGunSpreadHeadMult | 0xbf800000 (-1.0) | 0x00d8d610 | PASS |
| 10 | 0x00cb0260 | 0x00f60434 | fGunSpreadDriftBase | 0x00000000 (0.0) | 0x00d8d620 | PASS |
| 11 | 0x00cb02c0 | 0x00f60440 | fGunSpreadDriftMult | 0x3dcccccd (0.1) | 0x00d8d630 | PASS |
| 12 | 0x00cb0320 | 0x00f6044c | fGunSpreadIronSightsBase | 0x3f800000 (1.0) | 0x00d8d640 | PASS |
| 13 | 0x00cb0380 | 0x00f60458 | fGunSpreadIronSightsMult | 0xbf266666 (-0.65) | 0x00d8d650 | PASS |
| 14 | 0x00cb03e0 | 0x00f60464 | fGunSpreadCrouchBase | 0x3f800000 (1.0) | 0x00d8d660 | PASS |
| 15 | 0x00cb0440 | 0x00f60470 | fGunSpreadCrouchMult | 0xbecccccd (-0.4) | 0x00d8d670 | PASS |
| 16 | 0x00cb04a0 | 0x00f6047c | fGunSpreadWalkBase | 0x3f800000 (1.0) | 0x00d8d680 | PASS |
| 17 | 0x00cb0500 | 0x00f60488 | fGunSpreadWalkMult | 0x00000000 (0.0) | 0x00d8d690 | PASS |
| 18 | 0x00cb0560 | 0x00f60494 | fGunSpreadRunBase | 0x3f800000 (1.0) | 0x00d8d6a0 | PASS |
| 19 | 0x00cb05c0 | 0x00f604a0 | fGunSpreadRunMult | 0x3f800000 (1.0) | 0x00d8d6b0 | PASS |
| 20 | 0x00cb0620 | 0x00f604ac | fGunShellRotateSpeed | 0x43960000 (300.0) | 0x00d8d6c0 | PASS |
| 21 | 0x00cb0680 | 0x00f604b8 | fGunShellEjectSpeed | 0x42c80000 (100.0) | 0x00d8d6d0 | PASS |
| 22 | 0x00cb06e0 | 0x00f604c4 | fGunShellLifetime | 0x40a00000 (5.0) | 0x00d8d6e0 | PASS |
| 23 | 0x00cb0740 | 0x00f604d0 | fGunShellDirectionRandomize | 0x3dcccccd (0.1) | 0x00d8d6f0 | PASS |
| 24 | 0x00cb07a0 | 0x00f604dc | fGunShellRotateRandomize | 0x3dcccccd (0.1) | 0x00d8d700 | PASS |
| 25 | 0x00cb0800 | 0x00f604e8 | fGunShellCameraDistance | 0x44000000 (512.0) | 0x00d8d710 | PASS |

Per row, elements (a)–(e) all proven from this lane's own disassembly + port extraction: (a) push VA == thunk mov ecx VA (port carries no VA table by design — object identity is the static itself under the pointer-identity canon; the checkable exe-side agreement holds 25/25); (b) name byte-exact, unique in port; (c) value bits identical, negatives (0xbf800000, 0xbc23d70a, 0xbf266666, 0xbecccccd) and large values (0x43960000=300.0, 0x44000000=512.0) included, all f32; (d) thunk target 0x00403170 + shared signature hold; (e) first byte 0x66 for all 25.

## Naming grep (element 3)
- setting_collection.rs at 2696c7b: FUN_/DAT_/Cls_/GlobalObjectO2 = 0 hits (base also 0). lib.rs: FUN_ 26 hits == base 26 (pre-existing, unchanged by diff); DAT_/Cls_/GlobalObjectO2 = 0.
- Added lines (299 in setting_collection.rs + lib.rs export line): 0 decompiler identifiers, 0 canon-address-like literals (0x00xxxxxx); only hex literals are value-bit patterns (spot-verified 0xbf80_0000, 0xbc23_d70a, 0xbf26_6666, 0xbecc_cccd, 0x4396_0000, 0x4400_0000 present verbatim).

## Seam reliance (stated explicitly)
Relied on the settled canon seams judged NON-BLOCKING in prior RA records (CA-1..CA-27): TLS heap-context, atexit→LIFO registry, alloc-failure expect as crash-equivalent, destructor vtable shell = S001 modernization layer. The slice-specific precondition of the 0x53-gate judgement was NOT merely relied on — it was re-verified per row from exe bytes (all first bytes 0x66). No other modelled/unproven element is relied on for any row.

## Unproven-marker gate
This record was grepped before issuing verdicts: every per-row element above traces to this lane's audit_out.txt / port_compare.txt output. No row carries an unproven or modelled element beyond the explicitly-stated NON-BLOCKING seams.

## FINAL VERDICT: RA PASS (25/25)
