# S2-RA-F3BLK-CA-14 status — independent re-audit, f3blk_00ca0000 fourteenth slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run by this lane; ledger NOT flipped by this lane.
- Target: commit 2d8a9aad9b3c185537a2fefc5ff53f0744a49e43 on port/s2-w05 (stacked on 3461ff1, CA-13).
- Code obtained independently: PC HEAD verified = 2d8a9aad9b3c185537a2fefc5ff53f0744a49e43, tree clean; PC `git archive` of 2d8a9aa → single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-14/ra_ca14_2d8a9aa.tar, SHA-256 **5a3f88869de2fac049841b2e8c9666930bb3c93663e214bb08009c5b1e92a6ff** verified on VM after transfer (matches PC Get-FileHash; size 10,260,480 bytes matches PC). Base archive of 3461ff1 obtained the same way: SHA-256 c8fed0eafb4b27af489024345248EB703F050D0068EB8F35E140A4002EE3dadf (matches PC AND the RA-CA-13 lane's independently recorded hash for its own 3461ff1 archive; size 10,240,000 bytes). Transfer note: a first scp attempt produced a transient truncated copy of the new tar, caught by the SHA-256 check (hash mismatch) BEFORE extraction; the tar was re-transferred and re-verified to the matching hash above before any extraction — the verified archive is the only one used. The implementation lane's own copies were NOT used as the audit source (they were used only for the CRLF cross-check below).
- Archive quirk: the PC `git archive` extraction carries CRLF line terminators (PC autocrlf). After CR normalization, the extracted setting_collection.rs / lib.rs are content-identical to the implementation lane's LF copies (whose SHA-256 are the record's 2955af2c… / 4b0abd1a…); all port comparisons in this lane were run on the CR-normalized archive text, and the full-tree diff was run on the raw extractions.
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output: step2-scratch-ra-ca-14/audit.py / audit_out.txt (exe), port_compare.py / port_compare.txt (port), diff_setting_collection.rs.txt + diff_lib.rs.txt (normalized file diffs vs 3461ff1).

## Own exe evidence (this lane)

- All 25 initializers (0x00ca7bc0 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 (normalized signature equal for all 25) — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). **Object VA and thunk VA were parsed from each initializer's own pushes** (object = the push immediately before `call edx`; thunk = the push immediately before `call 0x00c00d1f`), never stride-assumed.
- atexit thunks (VA read from each initializer, 0x00d8bfb0 + 0x10·k, 25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — thunk object matches the row's initializer push in every case; thunk deltas uniformly 0x10 (measured).
- Setting objects in .data (address = the initializer-pushed VA, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison, ALL_MATCH=True for 25/25). Port totals: exactly 350 statics and 350 `initialize_setting_*` fns parsed; FOURTEENTH_BLOCK_SETTINGS holds exactly the 25 slice-14 statics in address order; the 25 new initializer fns carry VA doc comments 0x00ca7bc0–0x00ca84c0 in address order, each body = `initialize_setting(&<its static>)`, targets == array order.

## No-stride-interruption claim — CONFIRMED independently

- Object VAs were read from each initializer's own push AND its thunk for all 25 rows. Measured object deltas: **0xc for all 24 consecutive pairs** — objects run continuously 0x00f5f360 → 0x00f5f480 with NO interruption in this slice (contrast CA-13's verified 0xec jump). The frontier continues at 0x00f5f48c (next row, below). The implementation record's "no interruption this slice" claim is TRUE, verified from the pushes/thunks themselves, not from stride.

## Diff scope vs 3461ff1 — additive fourteenth block only

File-to-file diff of this lane's two independently obtained archives, corroborated by (a) PC `git diff --stat 3461ff1 2d8a9aa` = 2 files, 294 insertions / 5 deletions, and (b) full-tree `diff -rq` of the two extracted trees: ONLY setting_collection.rs and lib.rs differ in the whole tree. Normalized local diffs: setting_collection.rs = 293 added / 4 deleted; lib.rs = 1 added / 1 deleted (totals 294/5, matching PC). Deleted lines are ONLY: lib.rs pub-use line (replaced, adding FOURTEENTH_BLOCK_SETTINGS), header doc 325→350 settings / 13→14 blocks (2 lines), initializer array `[fn(); 325]`→`[350]`, registered-count assert 325→350. Added hunks are only: the 25 statics, FOURTEENTH_BLOCK_SETTINGS array, the 25 initializer fns, 2 new tests, and the aggregate-test extension. Ensure/Register/Remove machinery, the shared `initialize_setting` helper, exit-cleanup registry and header machinery are unchanged (no machinery lines appear in the diff) — seams carry over as settled in slices 1–13, re-judged below for these 25 rows. Header counts 325→350 / 13→14 blocks confirmed in the new file.

## Standing seams — re-judged for THESE 25 rows

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data at their initializer-pushed addresses this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every one of the 25 initializers calls ensure first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. The exe's TLS heap-context inside ensure/allocation is part of the shared machinery, unchanged by this slice's diff; the port's Mutex-guarded singleton models the game-visible result identically for these rows. Seam stands as settled (S001 現代化層 shell). ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own (push-read) object; port machinery unchanged by the diff. ✓
4. **atexit → LIFO registry** — each of the 25 initializers registers exactly its own thunk via `call 0x00c00d1f`; the port's SETTING_EXIT_CLEANUPS registry runs cleanups in reverse registration order, machinery unchanged by the diff. The 25 new rows enter the registry in address order like the exe's initializer order. Seam stands as settled. ✓
5. **Alloc-failure expect** — shared machinery, unchanged by the diff; all 25 new initializer fns call ensure (via the shared helper) before access, exactly as the exe calls 0x00403080 before dereferencing [0x010701a8], so the expect is unreachable-by-construction for these rows in the same way the exe's null-deref is. Seam stands as settled. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 for 23 rows and 'i' = 0x69 for the two i-rows (iCombatTargetPlayerSoftCap, iAvoidHurtingNonTargetsResponsibility; verified individually from each row's name pointer). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **i32 rows decoded by this lane**: iCombatTargetPlayerSoftCap (0x00ca7bc0) bits 0x0000000f = **i32 15** ✓; iAvoidHurtingNonTargetsResponsibility (0x00ca7d40) bits 0x00000032 = **i32 50** ✓ — both match port bits exactly (port stores the raw bits in the same union; the two new tests read them back as i32 15 / 50 per the record, and the bits/name programmatic comparison covers both rows).
- **f32 rows decoded from bits by this lane** (23 rows, all match port bits exactly, programmatic): 50.0 / 20.0 / 3000.0 / 5.0 / 30.0 / 25.0 / 100.0 / **0.5 (0x3f000000)** / **2.5 (0x40200000)** / 5.0 / 5.0 / 2.5 / 1.0 / 0.5 / 256.0 / **2048.0 (0x45000000)** / 256.0 / 1024.0 / 512.0 / 2048.0 / 2.0 / 4.0 / 0.5 — the .5 / 2.5 / 2048.0-class values called out in the brief are bit-exact. 23 f-prefixed rows + 2 i-prefixed rows, confirmed from .rdata bytes. ✓
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files: **ZERO**; over the whole port setting_collection.rs: **ZERO**. (lib.rs carries 26 such identifiers in its pre-existing module-header comments — identical count and lines in the 3461ff1 base; none are in this slice's added lines.)
- **Exclusions**: next row 0x00ca8520 read this lane (initializer pushes object 0x00f5f48c, thunk 0x00d8c140 = `mov ecx,0x00f5f48c; jmp 0x00403170`, vt 0x00db3a94, bits 0x40a00000 = 5.0, name fPickupWeaponDistanceMinMaxDPSMult, same 28-instruction shape) — that VA and that name appear NOWHERE in the new code ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object at the initializer-pushed VA in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in FOURTEENTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca7bc0 | 0x00f5f360 | iCombatTargetPlayerSoftCap | 0x0000000f (i32 15) | match | PASS |
| 0x00ca7c20 | 0x00f5f36c | fCombatSplashDamageMinRadius | 0x42480000 (50.0) | match | PASS |
| 0x00ca7c80 | 0x00f5f378 | fCombatSplashDamageMinDamage | 0x41a00000 (20.0) | match | PASS |
| 0x00ca7ce0 | 0x00f5f384 | fCombatSplashDamageMaxSpeed | 0x453b8000 (3000.0) | match | PASS |
| 0x00ca7d40 | 0x00f5f390 | iAvoidHurtingNonTargetsResponsibility | 0x00000032 (i32 50) | match | PASS |
| 0x00ca7da0 | 0x00f5f39c | fDangerousProjectileExplosionDamage | 0x40a00000 (5.0) | match | PASS |
| 0x00ca7e00 | 0x00f5f3a8 | fDangerousProjectileExplosionRadius | 0x41f00000 (30.0) | match | PASS |
| 0x00ca7e60 | 0x00f5f3b4 | fDangerousObjectExplosionDamage | 0x41c80000 (25.0) | match | PASS |
| 0x00ca7ec0 | 0x00f5f3c0 | fDangerousObjectExplosionRadius | 0x42c80000 (100.0) | match | PASS |
| 0x00ca7f20 | 0x00f5f3cc | fCombatAvoidThreatsChance | 0x3f000000 (0.5) | match | PASS |
| 0x00ca7f80 | 0x00f5f3d8 | fExplosiveProjectileBlockedWaitTime | 0x40200000 (2.5) | match | PASS |
| 0x00ca7fe0 | 0x00f5f3e4 | fExplosiveProjectileBlockedResetTime | 0x40a00000 (5.0) | match | PASS |
| 0x00ca8040 | 0x00f5f3f0 | fCombatFindBetterWeaponTime | 0x40a00000 (5.0) | match | PASS |
| 0x00ca80a0 | 0x00f5f3fc | fCombatDisarmedFindBetterWeaponTime | 0x40200000 (2.5) | match | PASS |
| 0x00ca8100 | 0x00f5f408 | fCombatDisarmedFindBetterWeaponInitialTime | 0x3f800000 (1.0) | match | PASS |
| 0x00ca8160 | 0x00f5f414 | fPickupWeaponMinDPSImprovementPercent | 0x3f000000 (0.5) | match | PASS |
| 0x00ca81c0 | 0x00f5f420 | fPickupWeaponUnarmedDistanceMin | 0x43800000 (256.0) | match | PASS |
| 0x00ca8220 | 0x00f5f42c | fPickupWeaponUnarmedDistanceMax | 0x45000000 (2048.0) | match | PASS |
| 0x00ca8280 | 0x00f5f438 | fPickupWeaponMeleeDistanceMin | 0x43800000 (256.0) | match | PASS |
| 0x00ca82e0 | 0x00f5f444 | fPickupWeaponMeleeDistanceMax | 0x44800000 (1024.0) | match | PASS |
| 0x00ca8340 | 0x00f5f450 | fPickupWeaponRangedDistanceMin | 0x44000000 (512.0) | match | PASS |
| 0x00ca83a0 | 0x00f5f45c | fPickupWeaponRangedDistanceMax | 0x45000000 (2048.0) | match | PASS |
| 0x00ca8400 | 0x00f5f468 | fDisarmedPickupWeaponDistanceMult | 0x40000000 (2.0) | match | PASS |
| 0x00ca8460 | 0x00f5f474 | fPickupWeaponTargetUnreachableDistanceMult | 0x40800000 (4.0) | match | PASS |
| 0x00ca84c0 | 0x00f5f480 | fPickupWeaponRangedMeleeDPSRatioThreshold | 0x3f000000 (0.5) | match | PASS |

## Result

- **Flip-ready: 25 / 25** — VAs 0x00ca7bc0, 0x00ca7c20, 0x00ca7c80, 0x00ca7ce0, 0x00ca7d40, 0x00ca7da0, 0x00ca7e00, 0x00ca7e60, 0x00ca7ec0, 0x00ca7f20, 0x00ca7f80, 0x00ca7fe0, 0x00ca8040, 0x00ca80a0, 0x00ca8100, 0x00ca8160, 0x00ca81c0, 0x00ca8220, 0x00ca8280, 0x00ca82e0, 0x00ca8340, 0x00ca83a0, 0x00ca8400, 0x00ca8460, 0x00ca84c0 (all PASS, under the same shared disclosed seams settled in slices 1–13 — verified reused unchanged by diff, re-judged above for these rows, none re-litigated).
- NOT-PASS rows: none.
- No-stride-interruption claim CONFIRMED independently: all 24 measured object deltas = 0xc (0x00f5f360→0x00f5f480, push- and thunk-verified per row); frontier continues at 0x00f5f48c.
- Next row 0x00ca8520 (fPickupWeaponDistanceMinMaxDPSMult, object 0x00f5f48c, bits 0x40a00000 = 5.0, thunk 0x00d8c140) verified in the exe this lane and confirmed ABSENT from the port code.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~08:5x JST.
