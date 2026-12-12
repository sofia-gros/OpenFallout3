# S2-RA-F3BLK-CA-29 status — INDEPENDENT ELEMENT RE-AUDIT of CA-29 @ 9bdfd5e — RA PASS (25/25)

- Lane: 2026-12-05 11:04–11:12 JST, VM only (PC read-only via ssh-pc.sh git archive over ssh stdout, no PowerShell redirects). Audit only — no commits/ledger edits/flips/pushes. Scratch: ~/workspace/openfallout3/step2-scratch-ra-ca29/ (audit.py, audit_out.txt, exe_rows.json, port_compare.py, port_compare.txt, ra_ca29_{base,new}.tar, tree_{base,new}/).
- Target: commit 9bdfd5eae4337fdb098d6a5ce20de2a29bf2ebc8 on PC worktree A:\Project\openfo3-s2-w05 (HEAD verified == 9bdfd5e, tree clean, parent == 2696c7b CA-28 audited commit). 25 rows, VA 0x00cb0860–0x00cb1160, ledger-S026 lines 703–727 (re-read this lane: exactly these 25 VAs in order, all 関数がない未実装; line 728 = frontier 0x00cb11c0).
- Evidence basis: REAL-EXE VAs — VM exe copy MD5 cca1519163124089e768cfe336c416a5 (re-verified this lane). All exe facts below are from THIS lane's own capstone disassembly, not the implementation record.

## Chain continuity (vs CA-28 @ 2696c7b)
- PC `git diff --stat 2696c7b..9bdfd5e`: exactly 2 files — crates/fo3_ui/src/lib.rs, crates/fo3_ui/src/setting_collection.rs; 300 insertions / 5 deletions (matches implementation record).
- Base tar SHA-256 d77675d6b1282d08022848efe357a0a3c89f7eade4dfe98f4ffdd7d8c3afc728 == RA-CA-28's recorded hash for 2696c7b. Extracted file hashes: base setting_collection.rs 31e386b2… / lib.rs 669a555e… (== CA-28 post-commit hashes); new setting_collection.rs 7c0b801c… / lib.rs c9fc117c… (== implementation record's transferred-file hashes).
- Removed lines in setting_collection.rs diff: ONLY the header count comment (700→725), the aggregate array size (700→725), and the registered_count assert (700→725). No earlier block altered. lib.rs diff: single export line rewritten to add TWENTY_NINTH_BLOCK_SETTINGS.
- Header counts: 700→725, blocks 28→29 verified in the new file header.

## AGGREGATE INITIALIZER ARRAY — prefix verification (the disclosed-incident check)
- **First 700 entries of the new 725-entry aggregate array are an EXACT entry-by-entry prefix of the CA-28 base array: prefix mismatches = [] (zero).**
- **initialize_setting_gun_shell_camera_distance occurs EXACTLY ONCE in the new aggregate, at index 699 (the final base entry — precisely the entry the first buggy generation dropped).** The disclosed generation incident is independently confirmed repaired.
- No duplicate entries in the new aggregate (725 entries, 725 distinct). Tail (entries 700–724) == the 25 new block-29 initializer fns, in exe VA order. Aggregate declared size 725, actual count 725, registered_count assert 725 present.

## Exe-side shared facts (this lane's disassembly)
- All 25 initializers + frontier share ONE identical 28-instruction normalized signature (26/26 in one signature class). All calls per initializer: [0x403080, edx, 0xc00d1f].
- All 25 thunks: `mov ecx, <obj>; jmp 0x00403170`, with obj == the initializer's pushed object VA — 25/25 (object VAs read from BOTH places per row, never stride-computed; the observed +0xc object / +0x10 thunk spacing is a consequence, not an input).
- All 25 objects: vtable 0x00db3a94 (12-byte Setting objects). Buckets dword @0x00f4d614 = 401 re-read. Collection vtable 0x00db3a64 slots [0x00403060, 0x00402ef0, 0x00402ba0] — slot +4 = Register 0x00402ef0.
- Type split: 24 f32 rows + 1 i32 row (#5 iDebrisMaxCount, bits 0x00000019 = 25). Port block test reads 24 via value_as_f32() + 1 via value_as_i32() (`assert_eq!(DEBRIS_MAX_COUNT.value_as_i32(), 25)`), static bits 0x0000_0019.
- (e) 0x53-gate re-verified per row for THIS slice: 24 names start 'f' (0x66), 1 name starts 'i' (0x69) — gate branch never taken for all 25 rows.
- Frontier (NOT implemented, correctly absent from port): 0x00cb11c0 fVATSTargetFOVMultFarDist, obj 0x00f60620, bits 0x44dac000, thunk 0x00d8d8b0. (Minor note: implementation record glosses those bits as f32 1755.0; this lane's decode of 0x44dac000 is 1750.0 — bits agree, gloss differs; frontier only, outside the audited slice, non-blocking.)

## Per-row verdicts
Elements per row: (a) initializer push VA == thunk mov-ecx VA; (b) name at object name-pointer byte-exact vs port (unique in port); (c) value bits identical exe vs port static; (d) thunk jmp 0x00403170 + shared signature; (e) first byte 0x66/0x69.

| # | VA | object | name | exe bits | port bits | (a)–(e) | verdict |
|---|---|---|---|---|---|---|---|
| 1 | 0x00cb0860 | 0x00f604f4 | fGunDecalCameraDistance | 0x45000000 | 0x45000000 | all proven | PASS |
| 2 | 0x00cb08c0 | 0x00f60500 | fGunParticleCameraDistance | 0x44800000 | 0x44800000 | all proven | PASS |
| 3 | 0x00cb0920 | 0x00f6050c | fGunReferenceSkill | 0x00000000 | 0x00000000 | all proven | PASS |
| 4 | 0x00cb0980 | 0x00f60518 | fDebrisFadeTime | 0x3f800000 | 0x3f800000 | all proven | PASS |
| 5 | 0x00cb09e0 | 0x00f60524 | iDebrisMaxCount | 0x00000019 (i32 25) | 0x00000019 | all proven | PASS |
| 6 | 0x00cb0a40 | 0x00f60530 | fNonAttackGunWobbleMult | 0x3e800000 | 0x3e800000 | all proven | PASS |
| 7 | 0x00cb0aa0 | 0x00f6053c | fGunWobbleMultScope | 0x3e4ccccd | 0x3e4ccccd | all proven | PASS |
| 8 | 0x00cb0b00 | 0x00f60548 | fGunWobbleChaseDriftTime | 0x3f400000 | 0x3f400000 | all proven | PASS |
| 9 | 0x00cb0b60 | 0x00f60554 | fGrenadeAgeMax | 0x42b40000 | 0x42b40000 | all proven | PASS |
| 10 | 0x00cb0bc0 | 0x00f60560 | fMineAgeMax | 0x00000000 | 0x00000000 | all proven | PASS |
| 11 | 0x00cb0c20 | 0x00f6056c | fArrowSpeedMult | 0x44bb8000 | 0x44bb8000 | all proven | PASS |
| 12 | 0x00cb0c80 | 0x00f60578 | fArrowAgeMax | 0x42b40000 | 0x42b40000 | all proven | PASS |
| 13 | 0x00cb0ce0 | 0x00f60584 | fArrowBounceRotateSpeed | 0x40f00000 | 0x40f00000 | all proven | PASS |
| 14 | 0x00cb0d40 | 0x00f60590 | fArrowBounceLinearSpeed | 0x3dcccccd | 0x3dcccccd | all proven | PASS |
| 15 | 0x00cb0da0 | 0x00f6059c | fArrowBounceBlockPercentage | 0x3f733333 | 0x3f733333 | all proven | PASS |
| 16 | 0x00cb0e00 | 0x00f605a8 | fArrowGravityBase | 0x3e99999a | 0x3e99999a | all proven | PASS |
| 17 | 0x00cb0e60 | 0x00f605b4 | fArrowGravityMult | 0x3b03126f | 0x3b03126f | all proven | PASS |
| 18 | 0x00cb0ec0 | 0x00f605c0 | fArrowGravityMin | 0x3d4ccccd | 0x3d4ccccd | all proven | PASS |
| 19 | 0x00cb0f20 | 0x00f605cc | fArrowBowTimerBase | 0x3e800000 | 0x3e800000 | all proven | PASS |
| 20 | 0x00cb0f80 | 0x00f605d8 | fArrowBowTimerMult | 0x3ecccccd | 0x3ecccccd | all proven | PASS |
| 21 | 0x00cb0fe0 | 0x00f605e4 | fArrowWeakSpeed | 0x3c23d70a | 0x3c23d70a | all proven | PASS |
| 22 | 0x00cb1040 | 0x00f605f0 | fArrowWeakGravity | 0x3fe00000 | 0x3fe00000 | all proven | PASS |
| 23 | 0x00cb10a0 | 0x00f605fc | fIronSightsFOVTimeChange | 0x3e800000 | 0x3e800000 | all proven | PASS |
| 24 | 0x00cb1100 | 0x00f60608 | fVATSTargetFOVMultNear | 0x42380000 | 0x42380000 | all proven | PASS |
| 25 | 0x00cb1160 | 0x00f60614 | fVATSTargetFOVMultFar | 0x41f00000 | 0x41f00000 | all proven | PASS |

Note on (a): the port carries no object-VA table by design — object identity is the static itself under the pointer-identity canon; the checkable exe-side agreement (push == thunk) holds 25/25, as in prior RAs. Block array TWENTY_NINTH_BLOCK_SETTINGS: 25 entries, order == exe VA order; 25 block init fns in exe order; total named statics in port = 725, total init fns = 725.

## Naming grep
- Added lines (299 in setting_collection.rs): decompiler identifiers (FUN_/DAT_/Cls_/GlobalObjectO2) = 0; canon-address-like literals (0x00xxxxxx) = 0 (only value-bit hex literals).
- Whole-file counts: setting_collection.rs FUN_/DAT_/Cls_/GlobalObjectO2 = 0 in both base and new. lib.rs FUN_ count 26 in BOTH base and new (pre-existing, unchanged by this commit — verified by diff); other patterns 0/0.

## Seam reliance (explicit)
Relied on the settled canon seams judged NON-BLOCKING in prior RA records (CA-1..CA-28): pointer-identity keying (hash = ptr % 401, pointer equality), Register via collection vtable +4 = 0x00402ef0, verbatim duplicate log string, atexit destructor thunks, TLS heap-context, alloc-failure expect as crash-equivalent, and the destructor vtable shell as S001 modernization layer with its 0x53-gate cleanup branch — the gate condition itself was RE-VERIFIED per row for this slice from the names' first bytes (0x66 ×24, 0x69 ×1; never 0x53). No other modelled/unproven element was relied on; every per-row element above is proven from this lane's own disassembly and port extraction (UNPROVEN-MARKER GATE applied to this record before verdicts: no row carries an unproven element).

## Final verdict
**RA PASS (25/25)** — CA-29 @ 9bdfd5eae4337fdb098d6a5ce20de2a29bf2ebc8 confirmed: chain continuity from CA-28, aggregate first-700 prefix exact with gun_shell_camera_distance present exactly once (incident repair confirmed), all 25 rows element-proven against the real exe, naming clean. No held rows.
