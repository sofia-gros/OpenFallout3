# S2-RA-F3BLK-CA-13 status — independent re-audit, f3blk_00ca0000 thirteenth slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run by this lane; ledger NOT flipped by this lane.
- Target: commit 3461ff13abe6d5aa6dafece05a27cb7d170f24a1 on port/s2-w05 (stacked on 81238ee, CA-12).
- Code obtained independently: PC HEAD verified = 3461ff13abe6d5aa6dafece05a27cb7d170f24a1, tree clean; PC `git archive` of 3461ff1 → single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-13/ra_ca13_3461ff1.tar, SHA-256 **c8fed0eafb4b27af489024345248eb703f050d0068eb8f35e140a4002ee3dadf** verified on VM after transfer (matches PC Get-FileHash; size 10,240,000 bytes matches PC). Base archive of 81238ee obtained the same way: SHA-256 0f98e94e00b9409a3bcb601899e8df0752adfea76970e8f2767691a2b7564eac (matches PC AND the RA-CA-12 lane's independently recorded hash). The 81238ee tar has the known git-archive EOF padding quirk; the two files needed for the diff (setting_collection.rs, lib.rs) were extracted complete from this lane's own tar and are byte-identical (SHA-256 c3a783c2… / 9b9251ee…) to the RA-CA-12 lane's independent extraction. The implementation lane's own copies were NOT used.
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output: step2-scratch-ra-ca-13/audit.py / audit_out.txt (exe), port_compare.py / port_compare.txt (port), diff_sc.txt + diff_lib.txt (file diffs vs 81238ee).

## Own exe evidence (this lane)

- All 25 initializers (VAs per brief, skipping 0x00ca74f0): identical 28-instruction shape for 25/25 (normalized signature equal for all 25) — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). **Object VA and thunk VA were parsed from each initializer's own pushes**, never stride-assumed.
- atexit thunks (VA read from each initializer, 0x00d8be20 + 0x10·k, 25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — thunk object matches the row's initializer push in every case; thunk deltas uniformly 0x10 (measured).
- Setting objects in .data (address = the initializer-pushed VA, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison, ALL_MATCH=True for 25/25). Port totals: exactly 325 statics and 325 `initialize_setting_*` fns parsed; THIRTEENTH_BLOCK_SETTINGS holds exactly the 25 slice-13 statics in address order; the 25 new initializer fns carry VA doc comments 0x00ca70b0–0x00ca7b60 in address order (skipping 0x00ca74f0), each body = `initialize_setting(&<its static>)`, targets == array order.

## Stride interruption at 0x00ca7500 — CONFIRMED independently

- Object VAs were read from each initializer's own push AND its thunk for all 25 rows. Measured object deltas: 0xc for 23 of 24 consecutive pairs, but the pair row 6 → row 7 (0x00ca72f0 → 0x00ca7500) has delta **0xec**: row 7's object is **0x00f5f288**, NOT the stride-assumed 0x00f5f1a8 (0x00f5f19c + 0xc). The stride-assumed address was never used by this lane; at 0x00f5f288 the object independently starts with vtable 0x00db3a94, bits 0x40000000, name fAIMeleeWeaponMult, and its thunk (0x00d8be90) pushes exactly 0x00f5f288. Rows 7–24 resume measured 0xc stride from 0x00f5f288 (→0x00f5f354). The implementation lane's per-row object VAs — including every post-interruption VA — are correct in every row. The CA-13 stride-interruption claim is TRUE.

## Diff scope — additive thirteenth block only

File-to-file diff of this lane's two independently obtained archives' key files, corroborated by (a) PC `git diff --stat 81238ee 3461ff1` = 2 files, 293 insertions / 5 deletions, and (b) full-tree `diff -rq` of the new tree against the RA-CA-12 lane's independent 81238ee tree: ONLY setting_collection.rs and lib.rs differ in the whole tree. setting_collection.rs local diff = 292 added / 4 deleted; lib.rs = 1 added / 1 deleted. Deleted lines are ONLY: lib.rs pub-use line (replaced, adding THIRTEENTH_BLOCK_SETTINGS), header doc 300→325 settings / 12→13 blocks (2 lines), initializer array `[fn(); 300]`→`[325]`, registered-count assert 300→325. Added hunks are only: the 25 statics, THIRTEENTH_BLOCK_SETTINGS array, the 25 initializer fns, 2 new tests, and the aggregate-test extension. Ensure/Register/Remove machinery, the shared `initialize_setting` helper, exit-cleanup registry and header machinery are byte-unchanged — seams carry over as settled in slices 1–12, re-judged below for these 25 rows. Header counts 300→325 / 12→13 blocks confirmed in the new file.

## Standing seams — re-judged for THESE 25 rows

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data at their initializer-pushed addresses this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every one of the 25 initializers calls ensure first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. The exe's TLS heap-context inside ensure/allocation is part of the shared machinery, unchanged by this slice's diff; the port's Mutex-guarded singleton models the game-visible result identically for these rows. Seam stands as settled (S001 現代化層 shell). ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own (push-read) object; port machinery unchanged by the diff. ✓
4. **atexit → LIFO registry** — each of the 25 initializers registers exactly its own thunk via `call 0x00c00d1f`; the port's SETTING_EXIT_CLEANUPS registry runs cleanups in reverse registration order, machinery unchanged by the diff. The 25 new rows enter the registry in address order like the exe's initializer order. Seam stands as settled. ✓
5. **Alloc-failure expect** — shared machinery, unchanged by the diff; all 25 new initializer fns call ensure (via the shared helper) before access, exactly as the exe calls 0x00403080 before dereferencing [0x010701a8], so the expect is unreachable-by-construction for these rows in the same way the exe's null-deref is. Seam stands as settled. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 for 24 rows and 'i' = 0x69 for iAIFleeMaxHitCount (verified individually from each row's name pointer). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **i32 row decoded by this lane**: iAIFleeMaxHitCount (0x00ca7860) bits 0x00000003 = **i32 3** ✓ — matches port bits exactly (port stores the raw bits in the same union).
- **Spotlight f32 row**: fPlayerTargetCombatDistance (0x00ca7b60) bits 0x453b8000 = **3000.0** ✓ — matches port bits exactly.
- **Negative-float rows**: fAVDPoisonResistEnduranceOffset and fAVDRadResistEnduranceOffset bits 0xbf800000 = −1.0 ×2; fAIFleeConfMult bits 0xbf000000 = −0.5 ✓ — all match port bits exactly.
- **Remaining f32 rows decoded from bits by this lane**: 10.0 / 5.0 / 2.0 / 0.15 (0x3e19999a) / 2.0 / 2.0 / 1.0 / 1.3 (0x3fa66666) / 5.0 / 3.0 / 5.0 / 20.0 / 40.0 / 120.0 / 2.0 / 10.0 / 75.0 / 0.1 (0x3dcccccd) / 10.0 / 35.0 — all match port bits exactly (programmatic). 24 f-prefixed rows + 1 i-prefixed row, confirmed from .rdata bytes. ✓
- **Canon spelling**: "fAIRangMagicSpellMult" (0x00ca76e0) — canon writes "Rang", NOT "Range" — preserved verbatim in the port (static AI_RANG_MAGIC_SPELL_MULT, name string exact), NOT normalized. ✓
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files: **ZERO**; over the whole port setting_collection.rs: **ZERO**. (lib.rs carries 26 such identifiers in its pre-existing module-header comments — identical count and lines in the 81238ee base; none are in this slice's added lines.)
- **Exclusions**: next row 0x00ca7bc0 read this lane (initializer pushes object 0x00f5f360, thunk 0x00d8bfb0, bits 0x0000000f = i32 15, name iCombatTargetPlayerSoftCap) — that VA and that name appear NOWHERE in the new code ✓; skipped row 0x00ca74f0 body re-read this lane = `mov ecx,0x01073230; jmp 0x008a8440` forwarding thunk (現代化層), absent from the port code, untouched and unimplemented ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object at the initializer-pushed VA in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in THIRTEENTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca70b0 | 0x00f5f154 | fAVDTagSkillBonus | 0x41200000 (10.0) | match | PASS |
| 0x00ca7110 | 0x00f5f160 | fAVDPoisonResistEnduranceMult | 0x40a00000 (5.0) | match | PASS |
| 0x00ca7170 | 0x00f5f16c | fAVDPoisonResistEnduranceOffset | 0xbf800000 (−1.0) | match | PASS |
| 0x00ca71d0 | 0x00f5f178 | fAVDRadResistEnduranceMult | 0x40000000 (2.0) | match | PASS |
| 0x00ca7230 | 0x00f5f184 | fAVDRadResistEnduranceOffset | 0xbf800000 (−1.0) | match | PASS |
| 0x00ca7290 | 0x00f5f190 | fAVDUnarmedDamageMult | 0x3e19999a (0.15) | match | PASS |
| 0x00ca72f0 | 0x00f5f19c | fAVDUnarmedDamageBase | 0x40000000 (2.0) | match | PASS |
| 0x00ca7500 | 0x00f5f288 | fAIMeleeWeaponMult | 0x40000000 (2.0) | match | PASS |
| 0x00ca7560 | 0x00f5f294 | fAIMeleeArmorMult | 0x3f800000 (1.0) | match | PASS |
| 0x00ca75c0 | 0x00f5f2a0 | fAIMeleeHandMult | 0x3fa66666 (1.3) | match | PASS |
| 0x00ca7620 | 0x00f5f2ac | fAIRangedWeaponMult | 0x40a00000 (5.0) | match | PASS |
| 0x00ca7680 | 0x00f5f2b8 | fAIMagicSpellMult | 0x40400000 (3.0) | match | PASS |
| 0x00ca76e0 | 0x00f5f2c4 | fAIRangMagicSpellMult | 0x40a00000 (5.0) | match | PASS |
| 0x00ca7740 | 0x00f5f2d0 | fAIFleeHealthMult | 0x41a00000 (20.0) | match | PASS |
| 0x00ca77a0 | 0x00f5f2dc | fAIFleeConfBase | 0x42200000 (40.0) | match | PASS |
| 0x00ca7800 | 0x00f5f2e8 | fAIFleeConfMult | 0xbf000000 (−0.5) | match | PASS |
| 0x00ca7860 | 0x00f5f2f4 | iAIFleeMaxHitCount | 0x00000003 (i32 3) | match | PASS |
| 0x00ca78c0 | 0x00f5f300 | fAIFleeSuccessTimeout | 0x42f00000 (120.0) | match | PASS |
| 0x00ca7920 | 0x00f5f30c | fAIDodgeFavorLeftRightMult | 0x40000000 (2.0) | match | PASS |
| 0x00ca7980 | 0x00f5f318 | fAIDodgeDecisionBase | 0x41200000 (10.0) | match | PASS |
| 0x00ca79e0 | 0x00f5f324 | fAIDodgeWalkChance | 0x42960000 (75.0) | match | PASS |
| 0x00ca7a40 | 0x00f5f330 | fAIDodgeVerticalRangedAttackMult | 0x3dcccccd (0.1) | match | PASS |
| 0x00ca7aa0 | 0x00f5f33c | fDetectionEventExpireTime | 0x41200000 (10.0) | match | PASS |
| 0x00ca7b00 | 0x00f5f348 | fAIFaceTargetAnimationAngle | 0x420c0000 (35.0) | match | PASS |
| 0x00ca7b60 | 0x00f5f354 | fPlayerTargetCombatDistance | 0x453b8000 (3000.0) | match | PASS |

## Result

- **Flip-ready: 25 / 25** — VAs 0x00ca70b0, 0x00ca7110, 0x00ca7170, 0x00ca71d0, 0x00ca7230, 0x00ca7290, 0x00ca72f0, 0x00ca7500, 0x00ca7560, 0x00ca75c0, 0x00ca7620, 0x00ca7680, 0x00ca76e0, 0x00ca7740, 0x00ca77a0, 0x00ca7800, 0x00ca7860, 0x00ca78c0, 0x00ca7920, 0x00ca7980, 0x00ca79e0, 0x00ca7a40, 0x00ca7aa0, 0x00ca7b00, 0x00ca7b60 (all PASS, under the same shared disclosed seams settled in slices 1–12 — verified reused unchanged by diff, re-judged above for these rows, none re-litigated).
- NOT-PASS rows: none.
- Stride interruption at 0x00ca7500 CONFIRMED independently: measured delta 0xec (object 0x00f5f288, push- and thunk-verified); every post-interruption object VA confirmed from its own push/thunk; implementation addresses all correct.
- Skipped row 0x00ca74f0 （現代化層 forwarding thunk) verified untouched and unimplemented in the port.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~09:0x JST.
