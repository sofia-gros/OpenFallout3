# S2-RA-F3BLK-CA-22 status — independent re-audit, f3blk_00ca0000 twenty-second slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run by this lane; ledger NOT flipped by this lane; NO code edits.
- Target: commit **404112e4f3068f2cbbaadcf1ded5c13a552252a7** on port/s2-w05 (stacked on dff295c, CA-21).
- Code obtained independently: PC HEAD verified = 404112e4f3068f2cbbaadcf1ded5c13a552252a7, tree clean; PC `git archive` of 404112e → single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-22/ra_ca22_404112e.tar, SHA-256 **2f9b9962a8693c974c8589c0069f0c9d207bc1a37a1dda23200e3688c55c5256** verified on VM after transfer (matches PC Get-FileHash; size 10,383,360 bytes matches PC). Base archive of dff295c obtained the same way: SHA-256 f8a255664950a42838c38161de19d0100386fca3b87575eb63cd59ca4e25683d (matches PC AND the RA-CA-21 lane's independently recorded hash for its own dff295c archive; size 10,373,120 bytes). Both size AND hash verified BEFORE extraction; the implementation lane's own copies were NOT used as the audit source.
- Archive extraction: iterating members with `tarfile.next()` and writing each file from `extractfile()` reads (every member's full data read and length-checked): 440 members, 377/377 files for BOTH trees.
- Hash chain: after CR normalization, the extracted setting_collection.rs / lib.rs hash to 28b225c8… / fe507803… — exactly the implementation record's recorded hashes; the base extractions hash to 35dd3f78… / 66238945… — exactly RA-CA-21's verified new-file hashes (chain continuity).
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output: step2-scratch-ra-ca-22/audit.py / audit_out.txt (exe), port_compare.py / port_compare.txt (port), diff_setting_collection.rs.txt / diff_lib.rs.txt (normalized file diffs vs dff295c). Ledger traces in audit/chunks/ledger-S026.tsv rows for 0x00cac6c0–0x00cacfc0 are consistent with the exe evidence (same objects, singleton, Register, atexit thunks).

## Own exe evidence (this lane)

- All 25 initializers (0x00cac6c0 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 (normalized signature equal for all 25) — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). **Object VA and thunk VA were parsed from each initializer's own pushes** (object = the push immediately before `call edx`; thunk = the push immediately before `call 0x00c00d1f`), never stride-assumed.
- atexit thunks (VA read from each initializer, 0x00d8cc30 + 0x10·k, 25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — thunk object matches the row's initializer push in every case; thunk deltas uniformly 0x10 (measured).
- Setting objects in .data (address = the initializer-pushed VA, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison: every name present exactly once with matching bits, ALL True). Port totals: exactly 550 statics and 550 `initialize_setting_*` fns parsed; TWENTY_SECOND_BLOCK_SETTINGS holds exactly the 25 slice-22 statics in exe VA order (array order == exe order verified programmatically); the 25 new initializer fns carry VA doc comments 0x00cac6c0–0x00cacfc0 in ascending file order, each body = `initialize_setting(&<its static>)` (port_compare.txt: VA order and per-row static name both match for 25/25).

## No-stride-interruption claim — CONFIRMED independently

- Object VAs were read from each initializer's own push AND its thunk for all 25 rows. Measured object deltas: **0xc for all 24 consecutive pairs** — objects run continuously 0x00f5fcc0 → 0x00f5fde0 with NO interruption in this slice. The frontier continues at 0x00f5fdec (next row, below).

## Diff scope vs dff295c — additive twenty-second block only

File-to-file diff of this lane's two independently obtained archives, corroborated by (a) PC `git diff --stat dff295c 404112e` = 2 files, 295 insertions / 5 deletions, and (b) full-tree `diff -rq` of the two extracted trees: ONLY setting_collection.rs and lib.rs differ in the whole tree. Normalized local diffs: setting_collection.rs = 294 added / 4 deleted; lib.rs = 1 added / 1 deleted (totals 295/5, matching PC). Deleted lines are ONLY: lib.rs pub-use line (replaced, adding TWENTY_SECOND_BLOCK_SETTINGS), header doc 525→550 settings / 21→22 blocks (2 lines), initializer array `[fn(); 525]`→`[550]`, registered-count assert 525→550. Added hunks are only: the 25 statics, TWENTY_SECOND_BLOCK_SETTINGS array, the 25 initializer fns, 2 new tests, and the aggregate-test extension. Ensure/Register/Remove machinery, the shared `initialize_setting` helper, exit-cleanup registry and header machinery are unchanged (no machinery lines appear in the diff) — seams carry over as settled in slices 1–21, re-judged below for these 25 rows. Header counts 525→550 / 21→22 blocks confirmed in the new file (Japanese header text: 「550 件の初期化関数 (25 件ずつ 22 ブロック)」).

## Standing seams — re-judged for THESE 25 rows

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data at their initializer-pushed addresses this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every one of the 25 initializers calls ensure first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. The exe's TLS heap-context inside ensure/allocation is part of the shared machinery, unchanged by this slice's diff; the port's Mutex-guarded singleton models the game-visible result identically for these rows. Seam stands as settled (S001 現代化層 shell). ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own (push-read) object; port machinery unchanged by the diff. ✓
4. **atexit → LIFO registry** — each of the 25 initializers registers exactly its own thunk via `call 0x00c00d1f`; the port's SETTING_EXIT_CLEANUPS registry runs cleanups in reverse registration order, machinery unchanged by the diff. The 25 new rows enter the registry in address order like the exe's initializer order. Seam stands as settled. ✓
5. **Alloc-failure expect** — shared machinery, unchanged by the diff; all 25 new initializer fns call ensure (via the shared helper) before access, exactly as the exe calls 0x00403080 before dereferencing [0x010701a8], so the expect is unreachable-by-construction for these rows in the same way the exe's null-deref is. Seam stands as settled. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 for 24 rows and 'i' = 0x69 for iVATSCameraHitDist (verified individually from each row's name pointer). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **f32-vs-i32 per row, decoded by this lane**: 24 rows are f-prefixed f32 (first byte 0x66); ONE i32 row: **iVATSCameraHitDist** (first byte 0x69 = 'i', bits **0x00000064**, i32 = 100) — read from .data this lane and matched exactly in the port static `GameSetting::new(0x0000_0064, "iVATSCameraHitDist")`, with the port test reading it via `value_as_i32()` = 100 (line 5946 of the new file). The implementation lane's "24 f32 + 1 i32" claim is VERIFIED. The two zero f32 rows fMotionBlur / fVATSCameraMinTime = **0x00000000** verified exactly. f32 values decoded from bits for all 24 f32 rows (all match port bits exactly, programmatic): 1.0 / 0.86 / 1.15 / 5.0 / 0.15 / 1.7 / 310.0 / 600.0 / 0.15 / 1.0 / 300.0 / 0.25 / 5.0 / 0.3 / 0.15 / 0.1 / 0.0 / 100.0 / 3.0 / 1.0 / 0.43 / 0.75 / 20.0 / 0.0. ✓
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files: **ZERO**; over the whole port setting_collection.rs: **ZERO**. Canon addresses appear only in the established VA doc-comment form, as in slices 1–21.
- **Exclusions**: next row 0x00cad020 read this lane (initializer pushes object 0x00f5fdec, thunk 0x00d8cdc0 = `mov ecx,0x00f5fdec; jmp 0x00403170`, vt 0x00db3a94, bits 0x3ecccccd = 0.4, name fVATSGrenadeDistAimZMult, same 28-instruction shape) — that VA and that name appear NOWHERE in the new code ✓.
- **Owner ruling 2026-12-05 09:35 applied**: verdicts rest on computation-trace identity (ensure → Register(vtable+4, own object) → atexit(own thunk); constants, order, side effects), not on syntactic form; the port's shared-helper shape is the settled equivalent from slices 1–21, unchanged by this diff. No element was left unproven or merely modelled beyond those disclosed settled seams.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object at the initializer-pushed VA in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in TWENTY_SECOND_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00cac6c0 | 0x00f5fcc0 | fAutoAimMeleeChaseMult | 0x3f800000 (1.0) | match | PASS |
| 0x00cac720 | 0x00f5fccc | fAutoAimMissRatioLow | 0x3f5c28f6 (0.86) | match | PASS |
| 0x00cac780 | 0x00f5fcd8 | fAutoAimMissRatioHigh | 0x3f933333 (1.15) | match | PASS |
| 0x00cac7e0 | 0x00f5fce4 | fDOFDistanceMult | 0x40a00000 (5.0) | match | PASS |
| 0x00cac840 | 0x00f5fcf0 | fIronSightsDOFSwitchSeconds | 0x3e19999a (0.15) | match | PASS |
| 0x00cac8a0 | 0x00f5fcfc | fIronSightsDOFStrengthCap | 0x3fd9999a (1.7) | match | PASS |
| 0x00cac900 | 0x00f5fd08 | fIronSightsDOFDistance | 0x439b0000 (310.0) | match | PASS |
| 0x00cac960 | 0x00f5fd14 | fIronSightsDOFRange | 0x44160000 (600.0) | match | PASS |
| 0x00cac9c0 | 0x00f5fd20 | fVATSDOFSwitchSeconds | 0x3e19999a (0.15) | match | PASS |
| 0x00caca20 | 0x00f5fd2c | fVATSDOFStrengthCap | 0x3f800000 (1.0) | match | PASS |
| 0x00caca80 | 0x00f5fd38 | fVATSDOFRange | 0x43960000 (300.0) | match | PASS |
| 0x00cacae0 | 0x00f5fd44 | fVATSRadialStrength | 0x3e800000 (0.25) | match | PASS |
| 0x00cacb40 | 0x00f5fd50 | fVATSRadialRampup | 0x40a00000 (5.0) | match | PASS |
| 0x00cacba0 | 0x00f5fd5c | fVATSRadialStart | 0x3e99999a (0.3) | match | PASS |
| 0x00cacc00 | 0x00f5fd68 | fIronSightsMotionBlur | 0x3e19999a (0.15) | match | PASS |
| 0x00cacc60 | 0x00f5fd74 | fIronSightsGunMotionBlur | 0x3dcccccd (0.1) | match | PASS |
| 0x00caccc0 | 0x00f5fd80 | fMotionBlur | 0x00000000 (0.0) | match | PASS |
| 0x00cacd20 | 0x00f5fd8c | fObjectMotionBlur | 0x42c80000 (100.0) | match | PASS |
| 0x00cacd80 | 0x00f5fd98 | fVATSPlayerTimeUpdateMult | 0x40400000 (3.0) | match | PASS |
| 0x00cacde0 | 0x00f5fda4 | fVATSTargetTimeUpdateMult | 0x3f800000 (1.0) | match | PASS |
| 0x00cace40 | 0x00f5fdb0 | fVATSShotBurstTime | 0x3edc28f6 (0.43) | match | PASS |
| 0x00cacea0 | 0x00f5fdbc | fVATSShotLongBurstTime | 0x3f400000 (0.75) | match | PASS |
| 0x00cacf00 | 0x00f5fdc8 | iVATSCameraHitDist | 0x00000064 (i32 100) | match | PASS |
| 0x00cacf60 | 0x00f5fdd4 | fVATSCameraMaxTime | 0x41a00000 (20.0) | match | PASS |
| 0x00cacfc0 | 0x00f5fde0 | fVATSCameraMinTime | 0x00000000 (0.0) | match | PASS |

## Result

- **Commit audited: 404112e4f3068f2cbbaadcf1ded5c13a552252a7 — Flip-ready: 25 / 25 PASS** — VAs 0x00cac6c0, 0x00cac720, 0x00cac780, 0x00cac7e0, 0x00cac840, 0x00cac8a0, 0x00cac900, 0x00cac960, 0x00cac9c0, 0x00caca20, 0x00caca80, 0x00cacae0, 0x00cacb40, 0x00cacba0, 0x00cacc00, 0x00cacc60, 0x00caccc0, 0x00cacd20, 0x00cacd80, 0x00cacde0, 0x00cace40, 0x00cacea0, 0x00cacf00, 0x00cacf60, 0x00cacfc0 (all PASS, under the same shared disclosed seams settled in slices 1–21 — verified reused unchanged by diff, re-judged above for these rows, none re-litigated).
- NOT-PASS rows: none.
- No-stride-interruption claim CONFIRMED independently: all 24 measured object deltas = 0xc (0x00f5fcc0→0x00f5fde0, push- and thunk-verified per row); frontier continues at 0x00f5fdec.
- f32/i32 claim CONFIRMED: 24 f32 rows + ONE i32 row iVATSCameraHitDist (bits 0x00000064 = 100, first byte 0x69); both 0.0 rows (bits 0x00000000) verified exactly.
- Next row 0x00cad020 (fVATSGrenadeDistAimZMult, object 0x00f5fdec, bits 0x3ecccccd = 0.4, thunk 0x00d8cdc0) verified in the exe this lane and confirmed ABSENT from the port code.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~09:55 JST.
