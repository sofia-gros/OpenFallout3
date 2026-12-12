# S2-RA-F3BLK-CA-15 status — independent re-audit, f3blk_00ca0000 fifteenth slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run by this lane; ledger NOT flipped by this lane.
- Target: commit 302cfb84e3370a5972de31bc84341bac273ddb55 on port/s2-w05 (stacked on 2d8a9aa, CA-14).
- Code obtained independently: PC HEAD verified = 302cfb84e3370a5972de31bc84341bac273ddb55, tree clean; PC `git archive` of 302cfb8 → single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-15/ra_ca15_302cfb8.tar, SHA-256 **c93029db0460f019a0eeec6ebe47b6034962ce359eabd9e4626c33c9080ed641** verified on VM after transfer (matches PC Get-FileHash; size 10,280,960 bytes matches PC). Base archive of 2d8a9aa obtained the same way: SHA-256 5a3f88869de2fac049841b2e8c9666930bb3c93663e214bb08009c5b1e92a6ff (matches PC AND the RA-CA-14 lane's independently recorded hash for its own 2d8a9aa archive; size 10,260,480 bytes). Both size AND hash verified BEFORE extraction; the implementation lane's own copies were NOT used as the audit source (only as the hash cross-check below).
- Archive quirk: the PC `git archive` extraction carries CRLF line terminators (PC autocrlf). After CR normalization, the extracted setting_collection.rs / lib.rs hash to 594e0037… / d6c58273… — exactly the implementation record's recorded hashes; all port comparisons in this lane were run on the CR-normalized archive text, and the full-tree diff was run on the raw extractions.
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output: step2-scratch-ra-ca-15/audit.py / audit_out.txt (exe), port_compare.py / port_compare.txt (port), diff_setting_collection.rs.txt (normalized file diff vs 2d8a9aa).

## Own exe evidence (this lane)

- All 25 initializers (0x00ca8520 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 (normalized signature equal for all 25) — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). **Object VA and thunk VA were parsed from each initializer's own pushes** (object = the push immediately before `call edx`; thunk = the push immediately before `call 0x00c00d1f`), never stride-assumed.
- atexit thunks (VA read from each initializer, 0x00d8c140 + 0x10·k, 25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — thunk object matches the row's initializer push in every case; thunk deltas uniformly 0x10 (measured).
- Setting objects in .data (address = the initializer-pushed VA, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison: every name present exactly once with matching bits, ALL True). Port totals: exactly 375 statics and 375 `initialize_setting_*` fns parsed; FIFTEENTH_BLOCK_SETTINGS holds exactly the 25 slice-15 statics in exe VA order (array order == exe order verified programmatically); the 25 new initializer fns carry VA doc comments 0x00ca8520–0x00ca8e20 in address order, each body = `initialize_setting(&<its static>)`.

## No-stride-interruption claim — CONFIRMED independently

- Object VAs were read from each initializer's own push AND its thunk for all 25 rows. Measured object deltas: **0xc for all 24 consecutive pairs** — objects run continuously 0x00f5f48c → 0x00f5f5ac with NO interruption in this slice. The frontier continues at 0x00f5f5b8 (next row, below). The implementation record's "continuous stride this slice" claim is TRUE, verified from the pushes/thunks themselves, not from stride.

## Diff scope vs 2d8a9aa — additive fifteenth block only

File-to-file diff of this lane's two independently obtained archives, corroborated by (a) PC `git diff --stat 2d8a9aa 302cfb8` = 2 files, 291 insertions / 5 deletions, and (b) full-tree `diff -rq` of the two extracted trees: ONLY setting_collection.rs and lib.rs differ in the whole tree. Normalized local diffs: setting_collection.rs = 290 added / 4 deleted; lib.rs = 1 added / 1 deleted (totals 291/5, matching PC). Deleted lines are ONLY: lib.rs pub-use line (replaced, adding FIFTEENTH_BLOCK_SETTINGS), header doc 350→375 settings / 14→15 blocks (2 lines), initializer array `[fn(); 350]`→`[375]`, registered-count assert 350→375. Added hunks are only: the 25 statics, FIFTEENTH_BLOCK_SETTINGS array, the 25 initializer fns, 2 new tests, and the aggregate-test extension. Ensure/Register/Remove machinery, the shared `initialize_setting` helper, exit-cleanup registry and header machinery are unchanged (no machinery lines appear in the diff) — seams carry over as settled in slices 1–14, re-judged below for these 25 rows. Header counts 350→375 / 14→15 blocks confirmed in the new file.

## Standing seams — re-judged for THESE 25 rows

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data at their initializer-pushed addresses this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every one of the 25 initializers calls ensure first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. The exe's TLS heap-context inside ensure/allocation is part of the shared machinery, unchanged by this slice's diff; the port's Mutex-guarded singleton models the game-visible result identically for these rows. Seam stands as settled (S001 現代化層 shell). ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own (push-read) object; port machinery unchanged by the diff. ✓
4. **atexit → LIFO registry** — each of the 25 initializers registers exactly its own thunk via `call 0x00c00d1f`; the port's SETTING_EXIT_CLEANUPS registry runs cleanups in reverse registration order, machinery unchanged by the diff. The 25 new rows enter the registry in address order like the exe's initializer order. Seam stands as settled. ✓
5. **Alloc-failure expect** — shared machinery, unchanged by the diff; all 25 new initializer fns call ensure (via the shared helper) before access, exactly as the exe calls 0x00403080 before dereferencing [0x010701a8], so the expect is unreachable-by-construction for these rows in the same way the exe's null-deref is. Seam stands as settled. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 for 24 rows and 'i' = 0x69 for the one i-row (iBallisticProjectilePathPickSegments; verified individually from each row's name pointer). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **i32 row decoded by this lane**: iBallisticProjectilePathPickSegments (0x00ca8ca0) bits 0x00000004 = **i32 4** ✓ — matches port bits exactly (port stores the raw bits in the same union; the new test reads it back as i32 4 per the record, and the bits/name programmatic comparison covers this row).
- **f32 rows decoded from bits by this lane** (24 rows, all match port bits exactly, programmatic): 5.0 / 0.5 / 32.0 / 0.67 (0x3f2b851f) / 5.0 / 5.0 / 0.33 (0x3ea8f5c3) / 0.25 / 0.5 / 5.0 / 1.25 / 512.0 / 25.0 / 64.0 / 25.0 / 512.0 / 5.0 / 64.0 / 256.0 / 2048.0 / 0.8 (0x3f4ccccd) / 5.0 / 1.0 / 1.0. 24 f-prefixed rows + 1 i-prefixed row, confirmed from .rdata bytes. ✓
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files: **ZERO**; over the whole port setting_collection.rs: **ZERO**. (lib.rs carries 15 such identifiers in its pre-existing module-header comments — identical count in the 2d8a9aa base; none are in this slice's added lines.)
- **Exclusions**: next row 0x00ca8e80 read this lane (initializer pushes object 0x00f5f5b8, thunk 0x00d8c2d0 = `mov ecx,0x00f5f5b8; jmp 0x00403170`, vt 0x00db3a94, bits 0x3f800000 = 1.0, name fAutomaticWeaponBurstCooldownTime, same 28-instruction shape) — that VA and that name appear NOWHERE in the new code ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object at the initializer-pushed VA in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in FIFTEENTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca8520 | 0x00f5f48c | fPickupWeaponDistanceMinMaxDPSMult | 0x40a00000 (5.0) | match | PASS |
| 0x00ca8580 | 0x00f5f498 | fPickupWeaponMeleeWeaponDPSMult | 0x3f000000 (0.5) | match | PASS |
| 0x00ca85e0 | 0x00f5f4a4 | fPickupItemDistanceFudge | 0x42000000 (32.0) | match | PASS |
| 0x00ca8640 | 0x00f5f4b0 | fGrenadeHighArcSpeedPercentage | 0x3f2b851f (0.67) | match | PASS |
| 0x00ca86a0 | 0x00f5f4bc | fCoverEvaluationLastSeenExpireTime | 0x40a00000 (5.0) | match | PASS |
| 0x00ca8700 | 0x00f5f4c8 | fCoverFiredProjectileExpireTime | 0x40a00000 (5.0) | match | PASS |
| 0x00ca8760 | 0x00f5f4d4 | fCoverWaitReloadClipPercent | 0x3ea8f5c3 (0.33) | match | PASS |
| 0x00ca87c0 | 0x00f5f4e0 | fCoverFiringReloadClipPercent | 0x3e800000 (0.25) | match | PASS |
| 0x00ca8820 | 0x00f5f4ec | fEmbeddedWeaponSwitchChance | 0x3f000000 (0.5) | match | PASS |
| 0x00ca8880 | 0x00f5f4f8 | fEmbeddedWeaponSwitchTime | 0x40a00000 (5.0) | match | PASS |
| 0x00ca88e0 | 0x00f5f504 | fMovementTargetAvoidRadiusMult | 0x3fa00000 (1.25) | match | PASS |
| 0x00ca8940 | 0x00f5f510 | fMovementTargetAvoidRadius | 0x44000000 (512.0) | match | PASS |
| 0x00ca89a0 | 0x00f5f51c | fMovementTargetAvoidCost | 0x41c80000 (25.0) | match | PASS |
| 0x00ca8a00 | 0x00f5f528 | fMovementNearTargetAvoidRadius | 0x42800000 (64.0) | match | PASS |
| 0x00ca8a60 | 0x00f5f534 | fMovementNearTargetAvoidCost | 0x41c80000 (25.0) | match | PASS |
| 0x00ca8ac0 | 0x00f5f540 | fCombatIronSightsDistance | 0x44000000 (512.0) | match | PASS |
| 0x00ca8b20 | 0x00f5f54c | fCombatIronSightsRangeMult | 0x40a00000 (5.0) | match | PASS |
| 0x00ca8b80 | 0x00f5f558 | fTargetMovedRepathLength | 0x42800000 (64.0) | match | PASS |
| 0x00ca8be0 | 0x00f5f564 | fTargetMovedCoveredMoveRepathLength | 0x43800000 (256.0) | match | PASS |
| 0x00ca8c40 | 0x00f5f570 | fTargetMovedRepathLengthLow | 0x45000000 (2048.0) | match | PASS |
| 0x00ca8ca0 | 0x00f5f57c | iBallisticProjectilePathPickSegments | 0x00000004 (i32 4) | match | PASS |
| 0x00ca8d00 | 0x00f5f588 | fGrenadeThrowHitFractionThreshold | 0x3f4ccccd (0.8) | match | PASS |
| 0x00ca8d60 | 0x00f5f594 | fNPCMaxGunWobbleAngle | 0x40a00000 (5.0) | match | PASS |
| 0x00ca8dc0 | 0x00f5f5a0 | fMeleeMovementRestrictionsUpdateTime | 0x3f800000 (1.0) | match | PASS |
| 0x00ca8e20 | 0x00f5f5ac | fAutomaticWeaponBurstFireTime | 0x3f800000 (1.0) | match | PASS |

## Result

- **Flip-ready: 25 / 25** — VAs 0x00ca8520, 0x00ca8580, 0x00ca85e0, 0x00ca8640, 0x00ca86a0, 0x00ca8700, 0x00ca8760, 0x00ca87c0, 0x00ca8820, 0x00ca8880, 0x00ca88e0, 0x00ca8940, 0x00ca89a0, 0x00ca8a00, 0x00ca8a60, 0x00ca8ac0, 0x00ca8b20, 0x00ca8b80, 0x00ca8be0, 0x00ca8c40, 0x00ca8ca0, 0x00ca8d00, 0x00ca8d60, 0x00ca8dc0, 0x00ca8e20 (all PASS, under the same shared disclosed seams settled in slices 1–14 — verified reused unchanged by diff, re-judged above for these rows, none re-litigated).
- NOT-PASS rows: none.
- No-stride-interruption claim CONFIRMED independently: all 24 measured object deltas = 0xc (0x00f5f48c→0x00f5f5ac, push- and thunk-verified per row); frontier continues at 0x00f5f5b8.
- Next row 0x00ca8e80 (fAutomaticWeaponBurstCooldownTime, object 0x00f5f5b8, bits 0x3f800000 = 1.0, thunk 0x00d8c2d0) verified in the exe this lane and confirmed ABSENT from the port code.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~09:0x JST.
