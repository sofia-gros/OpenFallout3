# S2-RA-F3BLK-CA-11 status — independent re-audit, f3blk_00ca0000 eleventh slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run by this lane; ledger NOT flipped by this lane.
- Target: commit 5094afb1c6c0c29f9934c82e29153ab326f57509 on port/s2-w05 (stacked on 7959db2, CA-10).
- Code obtained independently: PC HEAD verified = 5094afb1c6c0c29f9934c82e29153ab326f57509, tree clean; PC `git archive` of 5094afb → single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-11/ra_ca11_5094afb.tar, SHA-256 **c4790e94ed2380e9fc8a610daa0cd2b0e21cb5f85b1decfa99f40a474bed1ddf** verified on VM after transfer (matches PC Get-FileHash and the implementation lane's recorded hash). Extracted to step2-scratch-ra-ca-11/tree/. The implementation lane's own copies were NOT used.
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output: step2-scratch-ra-ca-11/audit.py / audit_out.txt (exe), port_compare.py / port_compare.txt (port), local_diff.txt (tree-to-tree diff of this lane's 5094afb archive vs the RA-CA-10 lane's 7959db2 archive), diff_ca10_ca11_utf8.txt (PC git diff).

## Own exe evidence (this lane)

- All 25 initializers (0x00ca5df0 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 (normalized signature equal for all 25) — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). **Object VA and thunk VA were parsed from each initializer's own pushes** (push immediately before `call edx` / before `call 0x00c00d1f`), never stride-assumed.
- atexit thunks (VA read from each initializer, 0x00d8bb00 + 0x10·k, 25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — thunk object matches the row's initializer push in every case; thunk chain itself is unbroken.
- Setting objects in .data (address = the initializer-pushed VA, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison, ALL_MATCH=True for 25/25). Port totals: exactly 275 statics and 275 `initialize_setting_*` fns parsed; ELEVENTH_BLOCK_SETTINGS holds exactly the 25 slice-11 statics in address order; the 25 new initializer fns carry VA doc comments 0x00ca5df0–0x00ca66f0 in address order, each body = `initialize_setting(&<its static>)`, targets == array order.

## Stride interruption — independently CONFIRMED (this lane)

- Rows 0–12: object deltas are 0xc throughout (0x00f5eebc → 0x00f5ef4c). Row 12→13 delta is **0x4c**, not 0xc: the stride-assumed row-13 object would be 0x00f5ef58, but row 13's initializer (0x00ca62d0) actually pushes **0x00f5ef98**, and its thunk (0x00d8bbd0) carries 0x00f5ef98. Rows 13–24 resume 0xc deltas from 0x00f5ef98 (→ 0x00f5f01c).
- The 64 bytes at 0x00f5ef58..0x00f5ef97 are 16 dwords, ALL pointing into the earlier Setting range 0x00f5ed60..0x00f5ede4 (CA-9/CA-10-era objects; programmatic range check True) — a pointer-array structure, NOT Settings: 0x00f5ef58 itself does not start with vtable 0x00db3a94, whereas 0x00f5ef98 does (vtable 0x00db3a94, bits 0x43070000, name fDetectionLargeActorThreshold). The implementation lane's finding and its per-row object VAs are correct in every row, including around the interruption (rows 12 and 13 verified individually above).

## Diff scope — additive eleventh block only

Tree-to-tree diff of this lane's two independently obtained archives (7959db2 → 5094afb), corroborated by PC `git diff --stat` (2 files, 288 insertions / 5 deletions): setting_collection.rs local diff = 287 added / 4 deleted; lib.rs = 1 added / 1 deleted. Deleted lines are ONLY: lib.rs pub-use line (replaced, adding ELEVENTH_BLOCK_SETTINGS), header doc 250→275 settings / 10→11 blocks (2 lines), initializer array `[fn(); 250]`→`[275]`, registered-count assert 250→275. Added hunks are only: the 25 statics, ELEVENTH_BLOCK_SETTINGS array, the 25 initializer fns, 2 new tests, and the aggregate-test extension. Ensure/Register/Remove machinery, the shared `initialize_setting` helper, exit-cleanup registry and header machinery are byte-unchanged — seams carry over as settled in slices 1–10, re-judged below for these 25 rows.

## Standing seams — re-judged for THESE 25 rows

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data at their initializer-pushed addresses this lane (including post-interruption rows 13–24). ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every one of the 25 initializers calls ensure first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. The exe's TLS heap-context inside ensure/allocation is part of the shared machinery, unchanged by this slice's diff; the port's Mutex-guarded singleton models the game-visible result identically for these rows. Seam stands as settled. ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own (push-read) object; port machinery unchanged by the diff. ✓
4. **atexit → LIFO registry** — each of the 25 initializers registers exactly its own thunk via `call 0x00c00d1f`; the port's SETTING_EXIT_CLEANUPS registry runs cleanups in reverse registration order, machinery unchanged by the diff. The 25 new rows enter the registry in address order like the exe's initializer order. Seam stands as settled. ✓
5. **Alloc-failure expect** — shared machinery, unchanged by the diff; all 25 new initializer fns call ensure (via the shared helper) before access, exactly as the exe calls 0x00403080 before dereferencing [0x010701a8], so the expect is unreachable-by-construction for these rows in the same way the exe's null-deref is. Seam stands as settled. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'i' = 0x69 (2 rows: iKarmaMin, iKarmaMax) and 'f' = 0x66 (23 rows). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **i32 rows decoded by this lane**: iKarmaMin bits 0xfffffc18 = **−1000** ✓; iKarmaMax bits 0x000003e8 = **1000** ✓ (the slice's only i-prefixed rows; port bits identical).
- **Negative-float rows decoded by this lane**: fAVDHealthEnduranceOffset 0xbf800000 = −1.0 ✓; fAVDNPCHealthEnduranceOffset 0xbf800000 = −1.0 ✓ — match port bits exactly.
- **Remaining f32 rows decoded from bits by this lane**: 1.5 / 0.75 / 1.25 / 0.9 / 150.0 / 0.5 / 1.0 / 128.0 / 0.2 / 100.0 / 50.0 / 135.0 / 1.0 / 5.0 / 20.0 / 5.0 / 20.0 / 2.0 / 65.0 / 25.0 / 150.0 — all match port bits exactly (programmatic). ✓
- **Canon spelling**: row 0x00ca66f0 name bytes in .rdata read this lane = "fAVDCarryWeightsBase" (plural "Weights") vs row 0x00ca6690 = "fAVDCarryWeightMult" (singular) — port preserves both verbatim, NOT normalized. ✓
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files (and the whole port file): **ZERO**.
- **Exclusions**: next row 0x00ca6750 read this lane (initializer pushes object 0x00f5f028, thunk 0x00d8bc90) — that VA and the name fAVDDefaultBodyPartCondition appear NOWHERE in the new code ✓; 0x00ca74f0 body re-read = `mov ecx,0x01073230; jmp 0x008a8440` forwarding thunk (現代化層), absent from the port code, untouched ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object at the initializer-pushed VA in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in ELEVENTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca5df0 | 0x00f5eebc | iKarmaMin | 0xfffffc18 (i32 −1000) | match | PASS |
| 0x00ca5e50 | 0x00f5eec8 | iKarmaMax | 0x000003e8 (i32 1000) | match | PASS |
| 0x00ca5eb0 | 0x00f5eed4 | fFollowWalkMaxSpeedupMultiplier | 0x3fc00000 (1.5) | match | PASS |
| 0x00ca5f10 | 0x00f5eee0 | fFollowWalkMinSlowdownMultiplier | 0x3f400000 (0.75) | match | PASS |
| 0x00ca5f70 | 0x00f5eeec | fFollowRunMaxSpeedupMultiplier | 0x3fa00000 (1.25) | match | PASS |
| 0x00ca5fd0 | 0x00f5eef8 | fFollowRunMinSlowdownMultiplier | 0x3f666666 (0.9) | match | PASS |
| 0x00ca6030 | 0x00f5ef04 | fFollowSlowdownZoneWidth | 0x43160000 (150.0) | match | PASS |
| 0x00ca6090 | 0x00f5ef10 | fFollowStopZoneMinMult | 0x3f000000 (0.5) | match | PASS |
| 0x00ca60f0 | 0x00f5ef1c | fFollowWalkZoneMult | 0x3f800000 (1.0) | match | PASS |
| 0x00ca6150 | 0x00f5ef28 | fFollowMatchSpeedZoneWidth | 0x43000000 (128.0) | match | PASS |
| 0x00ca61b0 | 0x00f5ef34 | fFollowExtraCatchUpSpeedMult | 0x3e4ccccd (0.2) | match | PASS |
| 0x00ca6210 | 0x00f5ef40 | fFollowSpaceBetweenFollowers | 0x42c80000 (100.0) | match | PASS |
| 0x00ca6270 | 0x00f5ef4c | fRadiationAvoidThreshold | 0x42480000 (50.0) | match | PASS |
| 0x00ca62d0 | 0x00f5ef98 | fDetectionLargeActorThreshold | 0x43070000 (135.0) | match | PASS |
| 0x00ca6330 | 0x00f5efa4 | fDetectionLargeActorSizeMult | 0x3f800000 (1.0) | match | PASS |
| 0x00ca6390 | 0x00f5efb0 | fAVDHealthEnduranceMult | 0x40a00000 (5.0) | match | PASS |
| 0x00ca63f0 | 0x00f5efbc | fAVDHealthEnduranceOffset | 0xbf800000 (−1.0) | match | PASS |
| 0x00ca6450 | 0x00f5efc8 | fAVDHealthLevelMult | 0x41a00000 (20.0) | match | PASS |
| 0x00ca64b0 | 0x00f5efd4 | fAVDNPCHealthEnduranceMult | 0x40a00000 (5.0) | match | PASS |
| 0x00ca6510 | 0x00f5efe0 | fAVDNPCHealthEnduranceOffset | 0xbf800000 (−1.0) | match | PASS |
| 0x00ca6570 | 0x00f5efec | fAVDNPCHealthLevelMult | 0x41a00000 (20.0) | match | PASS |
| 0x00ca65d0 | 0x00f5eff8 | fAVDActionPointsMult | 0x40000000 (2.0) | match | PASS |
| 0x00ca6630 | 0x00f5f004 | fAVDActionPointsBase | 0x42820000 (65.0) | match | PASS |
| 0x00ca6690 | 0x00f5f010 | fAVDCarryWeightMult | 0x41c80000 (25.0) | match | PASS |
| 0x00ca66f0 | 0x00f5f01c | fAVDCarryWeightsBase | 0x43160000 (150.0) | match | PASS |

## Result

- **Flip-ready: 25 / 25** — VAs 0x00ca5df0, 0x00ca5e50, 0x00ca5eb0, 0x00ca5f10, 0x00ca5f70, 0x00ca5fd0, 0x00ca6030, 0x00ca6090, 0x00ca60f0, 0x00ca6150, 0x00ca61b0, 0x00ca6210, 0x00ca6270, 0x00ca62d0, 0x00ca6330, 0x00ca6390, 0x00ca63f0, 0x00ca6450, 0x00ca64b0, 0x00ca6510, 0x00ca6570, 0x00ca65d0, 0x00ca6630, 0x00ca6690, 0x00ca66f0 (all PASS, under the same shared disclosed seams settled in slices 1–10 — verified reused unchanged by diff, re-judged above for these rows, none re-litigated).
- NOT-PASS rows: none.
- Stride interruption at 0x00f5ef58 independently confirmed; every object VA in this slice was read from its initializer push / thunk, and the implementation's addresses (incl. row 13 = 0x00f5ef98) are all correct.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~08:5x JST.
