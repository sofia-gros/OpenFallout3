# S2-RA-F3BLK-CA-16 status — independent re-audit, f3blk_00ca0000 sixteenth slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run by this lane; ledger NOT flipped by this lane.
- Target: commit 70633b2d72a3dbca62cfcee366f3936c28c4be87 on port/s2-w05 (stacked on 302cfb8, CA-15).
- Code obtained independently: PC HEAD verified = 70633b2d72a3dbca62cfcee366f3936c28c4be87, tree clean; PC `git archive` of 70633b2 → single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-16/ra_ca16_70633b2.tar, SHA-256 **37796e603889b80a1485034bf31d213eddc6a7ee6cdaa66d582417570875a75a** verified on VM after transfer (matches PC Get-FileHash; size 10,291,200 bytes matches PC). Base archive of 302cfb8 obtained the same way: SHA-256 c93029db0460f019a0eeec6ebe47b6034962ce359eabd9e4626c33c9080ed641 (matches PC AND the RA-CA-15 lane's independently recorded hash for its own 302cfb8 archive; size 10,280,960 bytes). Both size AND hash verified BEFORE extraction; the implementation lane's own copies were NOT used as the audit source (only as the hash cross-check below).
- Archive quirk: the PC `git archive` extraction carries CRLF line terminators (PC autocrlf). After CR normalization, the extracted setting_collection.rs / lib.rs hash to bcc77b13… / a3313328… — exactly the implementation record's recorded hashes; the base extractions hash to 594e0037… / d6c58273…, exactly RA-CA-15's verified new-file hashes (chain continuity). All port comparisons in this lane were run on the CR-normalized archive text, and the full-tree diff was run on the raw extractions.
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output: step2-scratch-ra-ca-16/audit.py / audit_out.txt (exe), port_compare.py / port_compare.txt (port), diff_setting_collection.rs.txt / diff_lib.rs.txt (normalized file diffs vs 302cfb8).

## Own exe evidence (this lane)

- All 25 initializers (0x00ca8e80 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 (normalized signature equal for all 25) — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). **Object VA and thunk VA were parsed from each initializer's own pushes** (object = the push immediately before `call edx`; thunk = the push immediately before `call 0x00c00d1f`), never stride-assumed.
- atexit thunks (VA read from each initializer, 0x00d8c2d0 + 0x10·k, 25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — thunk object matches the row's initializer push in every case; thunk deltas uniformly 0x10 (measured).
- Setting objects in .data (address = the initializer-pushed VA, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison: every name present exactly once with matching bits, ALL True). Port totals: exactly 400 statics and 400 `initialize_setting_*` fns parsed; SIXTEENTH_BLOCK_SETTINGS holds exactly the 25 slice-16 statics in exe VA order (array order == exe order verified programmatically); the 25 new initializer fns carry VA doc comments 0x00ca8e80–0x00ca9780 in address order, each body = `initialize_setting(&<its static>)`.

## No-stride-interruption claim — CONFIRMED independently

- Object VAs were read from each initializer's own push AND its thunk for all 25 rows. Measured object deltas: **0xc for all 24 consecutive pairs** — objects run continuously 0x00f5f5b8 → 0x00f5f6d8 with NO interruption in this slice. The frontier continues at 0x00f5f6e4 (next row, below). The implementation record's "continuous stride this slice" claim is TRUE, verified from the pushes/thunks themselves, not from stride.

## Diff scope vs 302cfb8 — additive sixteenth block only

File-to-file diff of this lane's two independently obtained archives, corroborated by (a) PC `git diff --stat 302cfb8 70633b2` = 2 files, 293 insertions / 5 deletions, and (b) full-tree `diff -rq` of the two extracted trees: ONLY setting_collection.rs and lib.rs differ in the whole tree. Normalized local diffs: setting_collection.rs = 292 added / 4 deleted; lib.rs = 1 added / 1 deleted (totals 293/5, matching PC). Deleted lines are ONLY: lib.rs pub-use line (replaced, adding SIXTEENTH_BLOCK_SETTINGS), header doc 375→400 settings / 15→16 blocks (2 lines), initializer array `[fn(); 375]`→`[400]`, registered-count assert 375→400. Added hunks are only: the 25 statics, SIXTEENTH_BLOCK_SETTINGS array, the 25 initializer fns, 2 new tests, and the aggregate-test extension. Ensure/Register/Remove machinery, the shared `initialize_setting` helper, exit-cleanup registry and header machinery are unchanged (no machinery lines appear in the diff) — seams carry over as settled in slices 1–15, re-judged below for these 25 rows. Header counts 375→400 / 15→16 blocks confirmed in the new file (Japanese header text: 「400 件の初期化関数 (25 件ずつ 16 ブロック)」).

## Standing seams — re-judged for THESE 25 rows

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data at their initializer-pushed addresses this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every one of the 25 initializers calls ensure first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. The exe's TLS heap-context inside ensure/allocation is part of the shared machinery, unchanged by this slice's diff; the port's Mutex-guarded singleton models the game-visible result identically for these rows. Seam stands as settled (S001 現代化層 shell). ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own (push-read) object; port machinery unchanged by the diff. ✓
4. **atexit → LIFO registry** — each of the 25 initializers registers exactly its own thunk via `call 0x00c00d1f`; the port's SETTING_EXIT_CLEANUPS registry runs cleanups in reverse registration order, machinery unchanged by the diff. The 25 new rows enter the registry in address order like the exe's initializer order. Seam stands as settled. ✓
5. **Alloc-failure expect** — shared machinery, unchanged by the diff; all 25 new initializer fns call ensure (via the shared helper) before access, exactly as the exe calls 0x00403080 before dereferencing [0x010701a8], so the expect is unreachable-by-construction for these rows in the same way the exe's null-deref is. Seam stands as settled. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 for 24 rows and 'i' = 0x69 for the one i-row (iCombatTargetLostRemoveSearchCount; verified individually from each row's name pointer). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **i32 row decoded by this lane**: iCombatTargetLostRemoveSearchCount (0x00ca9480) bits 0x00000002 = **i32 2** ✓ — matches port bits exactly (port stores the raw bits in the same union; the new test reads it back as i32 2 per the record, and the bits/name programmatic comparison covers this row).
- **f32 rows decoded from bits by this lane** (24 rows, all match port bits exactly, programmatic): 1.0 / 1.5 / 1.5 / 0.85 (0x3f59999a) / 1.5 / 10.0 / 12.0 / 0.5 / 256.0 / 512.0 / 30.0 / 15.0 / 3072.0 / 30.0 / 60.0 / 4096.0 / 10.0 / 20.0 / 5.0 / 10.0 / 15.0 / 512.0 / 3.0 / 512.0. 24 f-prefixed rows + 1 i-prefixed row, confirmed from .rdata bytes. ✓
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files: **ZERO**; over the whole port setting_collection.rs: **ZERO**. (lib.rs carries 15 lines with such identifiers in its pre-existing module-header comments — identical count in the 302cfb8 base; none are in this slice's added lines.)
- **Exclusions**: next row 0x00ca97e0 read this lane (initializer pushes object 0x00f5f6e4, thunk 0x00d8c460 = `mov ecx,0x00f5f6e4; jmp 0x00403170`, vt 0x00db3a94, bits 0x44000000 = 512.0, name fCombatFollowRadiusBase, same 28-instruction shape) — that VA and that name appear NOWHERE in the new code ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object at the initializer-pushed VA in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in SIXTEENTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca8e80 | 0x00f5f5b8 | fAutomaticWeaponBurstCooldownTime | 0x3f800000 (1.0) | match | PASS |
| 0x00ca8ee0 | 0x00f5f5c4 | fCombatAbsoluteMaxRangeMult | 0x3fc00000 (1.5) | match | PASS |
| 0x00ca8f40 | 0x00f5f5d0 | fCombatCurrentWeaponAbsoluteMaxRangeMult | 0x3fc00000 (1.5) | match | PASS |
| 0x00ca8fa0 | 0x00f5f5dc | fCombatProjectileMaxRangeOptimalMult | 0x3f59999a (0.85) | match | PASS |
| 0x00ca9000 | 0x00f5f5e8 | fCombatCoverMaxRangeMult | 0x3fc00000 (1.5) | match | PASS |
| 0x00ca9060 | 0x00f5f5f4 | fCombatMissileStickDepth | 0x41200000 (10.0) | match | PASS |
| 0x00ca90c0 | 0x00f5f600 | fCombatMissileImpaleDepth | 0x41400000 (12.0) | match | PASS |
| 0x00ca9120 | 0x00f5f60c | fCombatPathingLookAheadDelta | 0x3f000000 (0.5) | match | PASS |
| 0x00ca9180 | 0x00f5f618 | fCoveredAdvanceMinAdvanceDistanceMin | 0x43800000 (256.0) | match | PASS |
| 0x00ca91e0 | 0x00f5f624 | fCoveredAdvanceMinAdvanceDistanceMax | 0x44000000 (512.0) | match | PASS |
| 0x00ca9240 | 0x00f5f630 | fCombatGroupFleeingTargetLostRemoveTime | 0x41f00000 (30.0) | match | PASS |
| 0x00ca92a0 | 0x00f5f63c | fCombatGroupFleeingTargetLostRemoveDistanceTime | 0x41700000 (15.0) | match | PASS |
| 0x00ca9300 | 0x00f5f648 | fCombatGroupFleeingTargetLostRemoveDistance | 0x45400000 (3072.0) | match | PASS |
| 0x00ca9360 | 0x00f5f654 | fCombatTargetLostRemoveTime | 0x41f00000 (30.0) | match | PASS |
| 0x00ca93c0 | 0x00f5f660 | fCombatTargetLostRemoveDistanceTime | 0x42700000 (60.0) | match | PASS |
| 0x00ca9420 | 0x00f5f66c | fCombatTargetLostRemoveDistance | 0x45800000 (4096.0) | match | PASS |
| 0x00ca9480 | 0x00f5f678 | iCombatTargetLostRemoveSearchCount | 0x00000002 (i32 2) | match | PASS |
| 0x00ca94e0 | 0x00f5f684 | fCombatSearchTargetHiddenRemoveTime | 0x41200000 (10.0) | match | PASS |
| 0x00ca9540 | 0x00f5f690 | fCombatSearchTargetHiddenMaxTime | 0x41a00000 (20.0) | match | PASS |
| 0x00ca95a0 | 0x00f5f69c | fCombatLOSBufferTime | 0x40a00000 (5.0) | match | PASS |
| 0x00ca9600 | 0x00f5f6a8 | fCombatDetectionBufferTime | 0x41200000 (10.0) | match | PASS |
| 0x00ca9660 | 0x00f5f6b4 | fCombatDetectionLostTime | 0x41700000 (15.0) | match | PASS |
| 0x00ca96c0 | 0x00f5f6c0 | fCombatFollowSneakFollowRadius | 0x44000000 (512.0) | match | PASS |
| 0x00ca9720 | 0x00f5f6cc | fCombatFollowRadiusMult | 0x40400000 (3.0) | match | PASS |
| 0x00ca9780 | 0x00f5f6d8 | fCombatFollowRadiusMin | 0x44000000 (512.0) | match | PASS |

## Result

- **Flip-ready: 25 / 25** — VAs 0x00ca8e80, 0x00ca8ee0, 0x00ca8f40, 0x00ca8fa0, 0x00ca9000, 0x00ca9060, 0x00ca90c0, 0x00ca9120, 0x00ca9180, 0x00ca91e0, 0x00ca9240, 0x00ca92a0, 0x00ca9300, 0x00ca9360, 0x00ca93c0, 0x00ca9420, 0x00ca9480, 0x00ca94e0, 0x00ca9540, 0x00ca95a0, 0x00ca9600, 0x00ca9660, 0x00ca96c0, 0x00ca9720, 0x00ca9780 (all PASS, under the same shared disclosed seams settled in slices 1–15 — verified reused unchanged by diff, re-judged above for these rows, none re-litigated).
- NOT-PASS rows: none.
- No-stride-interruption claim CONFIRMED independently: all 24 measured object deltas = 0xc (0x00f5f5b8→0x00f5f6d8, push- and thunk-verified per row); frontier continues at 0x00f5f6e4.
- Next row 0x00ca97e0 (fCombatFollowRadiusBase, object 0x00f5f6e4, bits 0x44000000 = 512.0, thunk 0x00d8c460) verified in the exe this lane and confirmed ABSENT from the port code.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~09:05 JST.
