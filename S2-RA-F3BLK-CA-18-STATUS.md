# S2-RA-F3BLK-CA-18 status — independent re-audit, f3blk_00ca0000 eighteenth slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run by this lane; ledger NOT flipped by this lane.
- Target: commit 9314e4db75b5eb19f7d604a0e63a6b074cf48170 on port/s2-w05 (stacked on a0f49dc, CA-17).
- Code obtained independently: PC HEAD verified = 9314e4db75b5eb19f7d604a0e63a6b074cf48170, tree clean; PC `git archive` of 9314e4d → single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-18/ra_ca18_9314e4d.tar, SHA-256 **2dc82faa77f719c69ce01201f64e4975387e74238141f684f21d0883e122117d** verified on VM after transfer (matches PC Get-FileHash; size 10,321,920 bytes matches PC). Base archive of a0f49dc obtained the same way: SHA-256 22a7d6925dc50f67b1e385b3d15c6007374d3755a3ed6ae6709115df82f5412f (matches PC AND the RA-CA-17 lane's independently recorded hash for its own a0f49dc archive; size 10,311,680 bytes). Both size AND hash verified BEFORE extraction; the implementation lane's own copies were NOT used as the audit source.
- Archive quirk: the PC `git archive` extraction carries CRLF line terminators (PC autocrlf). After CR normalization, the extracted setting_collection.rs / lib.rs hash to eee8baa3… / e72a4d71… — exactly the implementation record's recorded hashes; the base extractions hash to 86cb38b9… / c3d6dce4…, exactly RA-CA-17's verified new-file hashes (chain continuity). All port comparisons in this lane were run on the CR-normalized archive text, and the full-tree diff was run on the raw extractions.
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output: step2-scratch-ra-ca-18/audit.py / audit_out.txt (exe), port_compare.py / port_compare.txt + fn_check.txt (port), diff_setting_collection.rs.txt / diff_lib.rs.txt (normalized file diffs vs a0f49dc).

## Own exe evidence (this lane)

- All 25 initializers (0x00caa140 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 (normalized signature equal for all 25) — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). **Object VA and thunk VA were parsed from each initializer's own pushes** (object = the push immediately before `call edx`; thunk = the push immediately before `call 0x00c00d1f`), never stride-assumed.
- atexit thunks (VA read from each initializer, 0x00d8c5f0 + 0x10·k, 25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — thunk object matches the row's initializer push in every case; thunk deltas uniformly 0x10 (measured).
- Setting objects in .data (address = the initializer-pushed VA, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison: every name present exactly once with matching bits, ALL True). Port totals: exactly 450 statics and 450 `initialize_setting_*` fns parsed; EIGHTEENTH_BLOCK_SETTINGS holds exactly the 25 slice-18 statics in exe VA order (array order == exe order verified programmatically); the 25 new initializer fns carry VA doc comments 0x00caa140–0x00caaa40 in address order, each body = `initialize_setting(&<its static>)` (fn_check.txt: VA order and per-row static name both match for 25/25).

## No-stride-interruption claim — CONFIRMED independently

- Object VAs were read from each initializer's own push AND its thunk for all 25 rows. Measured object deltas: **0xc for all 24 consecutive pairs** — objects run continuously 0x00f5f810 → 0x00f5f930 with NO interruption in this slice. The frontier continues at 0x00f5f93c (next row, below). The implementation record's "continuous stride this slice" claim is TRUE, verified from the pushes/thunks themselves, not from stride.

## Diff scope vs a0f49dc — additive eighteenth block only

File-to-file diff of this lane's two independently obtained archives, corroborated by (a) PC `git diff --stat a0f49dc 9314e4d` = 2 files, 294 insertions / 5 deletions, and (b) full-tree `diff -rq` of the two extracted trees: ONLY setting_collection.rs and lib.rs differ in the whole tree. Normalized local diffs: setting_collection.rs = 293 added / 4 deleted; lib.rs = 1 added / 1 deleted (totals 294/5, matching PC). Deleted lines are ONLY: lib.rs pub-use line (replaced, adding EIGHTEENTH_BLOCK_SETTINGS), header doc 425→450 settings / 17→18 blocks (2 lines), initializer array `[fn(); 425]`→`[450]`, registered-count assert 425→450. Added hunks are only: the 25 statics, EIGHTEENTH_BLOCK_SETTINGS array, the 25 initializer fns, 2 new tests, and the aggregate-test extension. Ensure/Register/Remove machinery, the shared `initialize_setting` helper, exit-cleanup registry and header machinery are unchanged (no machinery lines appear in the diff) — seams carry over as settled in slices 1–17, re-judged below for these 25 rows. Header counts 425→450 / 17→18 blocks confirmed in the new file (Japanese header text: 「450 件の初期化関数 (25 件ずつ 18 ブロック)」).

## Standing seams — re-judged for THESE 25 rows

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data at their initializer-pushed addresses this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every one of the 25 initializers calls ensure first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. The exe's TLS heap-context inside ensure/allocation is part of the shared machinery, unchanged by this slice's diff; the port's Mutex-guarded singleton models the game-visible result identically for these rows. Seam stands as settled (S001 現代化層 shell). ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own (push-read) object; port machinery unchanged by the diff. ✓
4. **atexit → LIFO registry** — each of the 25 initializers registers exactly its own thunk via `call 0x00c00d1f`; the port's SETTING_EXIT_CLEANUPS registry runs cleanups in reverse registration order, machinery unchanged by the diff. The 25 new rows enter the registry in address order like the exe's initializer order. Seam stands as settled. ✓
5. **Alloc-failure expect** — shared machinery, unchanged by the diff; all 25 new initializer fns call ensure (via the shared helper) before access, exactly as the exe calls 0x00403080 before dereferencing [0x010701a8], so the expect is unreachable-by-construction for these rows in the same way the exe's null-deref is. Seam stands as settled. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 for 24 rows and 'i' = 0x69 for the single i-row (iCombatSearchMaxSearchDoorFailure, verified individually from each row's name pointer). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **i32-vs-f32 per row, decoded by this lane**: 24 rows are f-prefixed f32 and exactly ONE row is i-prefixed i32 — **iCombatSearchMaxSearchDoorFailure (VA 0x00caa740, object 0x00f5f8d0, bits 0x00000005 = i32 5)**, confirmed from the exe .data bits and the .rdata name's 'i' first byte; the port static for it carries bits 0x0000_0005 exactly. The brief's claimed single i-row is VERIFIED. f32 values decoded from bits for the other 24 (all match port bits exactly, programmatic): 5.0 / 30.0 / 15.0 / 0.75 / 128.0 / 1.0 / 5.0 / 1536.0 / 1024.0 / 2048.0 / 4096.0 / 512.0 / 1024.0 / 2048.0 / 256.0 / 256.0 / 1.0 / 512.0 / 384.0 / 256.0 / 1.0 / 512.0 / 1.0 / 2.0. ✓
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files: **ZERO**; over the whole port setting_collection.rs: **ZERO**. (lib.rs carries 15 lines with such identifiers in its pre-existing module-header comments — identical count in the a0f49dc base; none are in this slice's added lines.)
- **Exclusions**: next row 0x00caaaa0 read this lane (initializer pushes object 0x00f5f93c, thunk 0x00d8c780 = `mov ecx,0x00f5f93c; jmp 0x00403170`, vt 0x00db3a94, bits 0x44c00000 = 1536.0, name fCombatSearchCheckDoorDistance, same 28-instruction shape) — that VA and that name appear NOWHERE in the new code ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object at the initializer-pushed VA in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in EIGHTEENTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00caa140 | 0x00f5f810 | fCombatFleeTargetAvoidCost | 0x40a00000 (5.0) | match | PASS |
| 0x00caa1a0 | 0x00f5f81c | fCombatFleeLastDoorRestrictTime | 0x41f00000 (30.0) | match | PASS |
| 0x00caa200 | 0x00f5f828 | fCombatFleeUseDoorRestrictTime | 0x41700000 (15.0) | match | PASS |
| 0x00caa260 | 0x00f5f834 | fCombatFleeInitialDoorRestrictChance | 0x3f400000 (0.75) | match | PASS |
| 0x00caa2c0 | 0x00f5f840 | fCombatFleeDoorTargetCheckDistance | 0x43000000 (128.0) | match | PASS |
| 0x00caa320 | 0x00f5f84c | fCombatSearchUpdateTime | 0x3f800000 (1.0) | match | PASS |
| 0x00caa380 | 0x00f5f858 | fCombatSearchAreaUpdateTime | 0x40a00000 (5.0) | match | PASS |
| 0x00caa3e0 | 0x00f5f864 | fCombatSearchSightRadius | 0x44c00000 (1536.0) | match | PASS |
| 0x00caa440 | 0x00f5f870 | fCombatSearchExteriorMinRadius | 0x44800000 (1024.0) | match | PASS |
| 0x00caa4a0 | 0x00f5f87c | fCombatSearchExteriorMediumRadius | 0x45000000 (2048.0) | match | PASS |
| 0x00caa500 | 0x00f5f888 | fCombatSearchExteriorMaxRadius | 0x45800000 (4096.0) | match | PASS |
| 0x00caa560 | 0x00f5f894 | fCombatSearchInteriorMinRadius | 0x44000000 (512.0) | match | PASS |
| 0x00caa5c0 | 0x00f5f8a0 | fCombatSearchInteriorMediumRadius | 0x44800000 (1024.0) | match | PASS |
| 0x00caa620 | 0x00f5f8ac | fCombatSearchInteriorMaxRadius | 0x45000000 (2048.0) | match | PASS |
| 0x00caa680 | 0x00f5f8b8 | fCombatSearchBufferDistance | 0x43800000 (256.0) | match | PASS |
| 0x00caa6e0 | 0x00f5f8c4 | fCombatSearchLocationRemoveDistance | 0x43800000 (256.0) | match | PASS |
| 0x00caa740 | 0x00f5f8d0 | iCombatSearchMaxSearchDoorFailure | 0x00000005 (i32 5) | match | PASS |
| 0x00caa7a0 | 0x00f5f8dc | fCombatSearchLookTime | 0x3f800000 (1.0) | match | PASS |
| 0x00caa800 | 0x00f5f8e8 | fCombatSearchCheckDestinationMaxDistance | 0x44000000 (512.0) | match | PASS |
| 0x00caa860 | 0x00f5f8f4 | fCombatSearchCheckDestinationMidDistance | 0x43c00000 (384.0) | match | PASS |
| 0x00caa8c0 | 0x00f5f900 | fCombatSearchCheckDestinationMinDistance | 0x43800000 (256.0) | match | PASS |
| 0x00caa920 | 0x00f5f90c | fCombatSearchCheckDestinationTime | 0x3f800000 (1.0) | match | PASS |
| 0x00caa980 | 0x00f5f918 | fCombatSearchCheckInvestigateMaxDistance | 0x44000000 (512.0) | match | PASS |
| 0x00caa9e0 | 0x00f5f924 | fCombatSearchCheckInvestigateTime | 0x3f800000 (1.0) | match | PASS |
| 0x00caaa40 | 0x00f5f930 | fCombatSearchCheckInvestigateInitialTime | 0x40000000 (2.0) | match | PASS |

## Result

- **Flip-ready: 25 / 25** — VAs 0x00caa140, 0x00caa1a0, 0x00caa200, 0x00caa260, 0x00caa2c0, 0x00caa320, 0x00caa380, 0x00caa3e0, 0x00caa440, 0x00caa4a0, 0x00caa500, 0x00caa560, 0x00caa5c0, 0x00caa620, 0x00caa680, 0x00caa6e0, 0x00caa740, 0x00caa7a0, 0x00caa800, 0x00caa860, 0x00caa8c0, 0x00caa920, 0x00caa980, 0x00caa9e0, 0x00caaa40 (all PASS, under the same shared disclosed seams settled in slices 1–17 — verified reused unchanged by diff, re-judged above for these rows, none re-litigated).
- NOT-PASS rows: none.
- No-stride-interruption claim CONFIRMED independently: all 24 measured object deltas = 0xc (0x00f5f810→0x00f5f930, push- and thunk-verified per row); frontier continues at 0x00f5f93c.
- Single i-row claim CONFIRMED: exactly one i-prefixed row, iCombatSearchMaxSearchDoorFailure at 0x00caa740, bits 0x00000005 (i32 5); the other 24 rows are f32.
- Next row 0x00caaaa0 (fCombatSearchCheckDoorDistance, object 0x00f5f93c, bits 0x44c00000 = 1536.0, thunk 0x00d8c780) verified in the exe this lane and confirmed ABSENT from the port code.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~09:35 JST.
