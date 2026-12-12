# S2-RA-F3BLK-CA-5 status — independent re-audit, f3blk_00ca0000 fifth slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run; ledger NOT flipped by this lane.
- Target: commit ac61b45b4f1a7074ab9c2c549b6c0b5236a12224 on port/s2-w05 (stacked on 113e778).
- Code audited from the implementation lane's archive `step2-scratch-f3blk-ca-5/ca5_ac61b45.tar` (SHA-256 d331f31dc2ab9ca914a99547ee8a0cf02847d81cfe35fcc8154ab2a2d7bf20f9 — verified this lane, matches implementation record). Archive tree files byte-identical to the lane's VM originals modulo CRLF; LF-normalized git blob hashes match the record exactly: setting_collection.rs = 61c9ea7176666feea816d1f974f0a14f6acb749c, lib.rs = 96eaa0a1620c5e63c087ac61a43f80f4df5288c6.

## Own exe evidence (~/workspace/openfallout3/playercam-work/Fallout3.exe, capstone disassembly + section reads this lane; script/output in ~/workspace/openfallout3/ra-f3blk-ca-5-scratch/audit.py / audit_out.txt)

- All 25 initializers (0x00ca25b0 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). Full disassembly recorded for rows 0x00ca25b0 and 0x00ca2eb0; structured sequence verified for all 25.
- atexit thunks 0x00d8b1a0 + 0x10·k (25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — object matches the row's initializer push in every case.
- Shared seams re-checked (settled slices 1–4, NOT re-litigated): collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0 (Register +4), 0x00402ba0 (Remove +8)] ✓; setting vtable 0x00db3a94 slot+0 = 0x004031f0 ✓; ensure bucket arg dword [0x00f4d614] = 401 ✓. Port-side reuse by diff: 113e778→ac61b45 diff to setting_collection.rs = 286 added lines + exactly 4 changed lines (header doc 100→125 settings, initializer array 100→125, registered-count assert 100→125, and the second header-doc line) — 25 statics, FIFTH_BLOCK_SETTINGS, 25 initializer fns, 2 new tests, global test extended. Ensure/Register/Remove machinery, shared `initialize_setting` helper and exit-cleanup byte-unchanged — the four shared seams carry over unchanged. Only lib.rs change: `FIFTH_BLOCK_SETTINGS` added to the pub-use list.
- Destructor 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → collection vtable +8 (Remove) → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip. All 25 slice-5 names begin 'f' (0x66, 20 rows) or 'i' (0x69, 5 rows) — first bytes read from .rdata this lane — so the 0x53-gate is binary-proven NEVER taken for these 25 rows. ✓
- Setting objects in .data (0x00f5e7b4 + 12·k, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison, port_match=True for 25/25). Module total: exactly 125 statics / 125 initializer fns; FIFTH_BLOCK_SETTINGS holds exactly the 25 slice-5 statics in address order; the 25 new initializer fns carry VA doc comments 0x00ca25b0–0x00ca2eb0 in address order.

## Specific re-verifications

- **Exe spellings byte-for-byte** (name bytes read from exe .rdata this lane): `iAlertAgressionMin` ("Agression", one 'g') ✓; `fAIPursueDistanceLineOfSight` ("Pursue") ✓; `fAItalktosameNPCtimer` and `fAItalktoNPCtimer` (lowercase talk/to/same/timer) ✓ — port statics carry exactly these strings (programmatic byte comparison). Port Rust identifiers differ (e.g. ALERT_AGGRESSION_MIN) — identifier only, not the setting name string.
- **i32 rows (5) decoded by this lane**: 0x00ca27f0 bits 0x00000032 = i32 **50** ✓; 0x00ca2850 0x00002710 = **10000** ✓; 0x00ca2910 0x00000004 = **4** ✓; 0x00ca2970 0x00000014 = **20** ✓; 0x00ca29d0 0x00000006 = **6** ✓ (port test asserts all five via value_as_i32()).
- **Negative / fractional f32 decoded from bits by this lane**: 0x00ca26d0 fLockPickBreakMult 0xba83126f = **−0.001** ✓ (port test asserts −0.001); 0x00ca2790 fLockTrapGoOffMult 0xbb03126f = **−0.002** ✓; 0x00ca2610/0x00ca2730 0x3ca3d70a = f32 0.019999999552965164, nearest f32 to **0.02** ✓; 0x00ca2670 0x3d4ccccd = **0.05** ✓; 0x00ca28b0 0x3fd9999a = **1.7** ✓ (test asserts 1.7).
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over the whole 113e778→ac61b45 diff (both files): **ZERO**.
- **Exclusions**: next initializer 0x00ca2f10 read this lane (object 0x00f5e8e0, name fAIGreetingTimer, bits 0x41a00000) — VA 0x00ca2f10 and that name appear NOWHERE in the new code ✓; 0x00ca74f0 body re-read this lane = `mov ecx,0x01073230; jmp 0x008a8440` forwarding thunk (現代化層), absent from the port code, untouched ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in FIFTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca25b0 | 0x00f5e7b4 | fLockPickQualityBase | 0x3f800000 (1.0) | match | PASS |
| 0x00ca2610 | 0x00f5e7c0 | fLockPickQualityMult | 0x3ca3d70a (0.02) | match | PASS |
| 0x00ca2670 | 0x00f5e7cc | fLockPickBreakBase | 0x3d4ccccd (0.05) | match | PASS |
| 0x00ca26d0 | 0x00f5e7d8 | fLockPickBreakMult | 0xba83126f (−0.001) | match | PASS |
| 0x00ca2730 | 0x00f5e7e4 | fLockTrapGoOffBase | 0x3ca3d70a (0.02) | match | PASS |
| 0x00ca2790 | 0x00f5e7f0 | fLockTrapGoOffMult | 0xbb03126f (−0.002) | match | PASS |
| 0x00ca27f0 | 0x00f5e7fc | iAlertAgressionMin | 0x00000032 (i32 50) | match | PASS |
| 0x00ca2850 | 0x00f5e808 | iCrimeAlarmRecDistance | 0x00002710 (i32 10000) | match | PASS |
| 0x00ca28b0 | 0x00f5e814 | fCrimeAlarmRespMult | 0x3fd9999a (1.7) | match | PASS |
| 0x00ca2910 | 0x00f5e820 | iNumberGuardsCrimeResponse | 0x00000004 (i32 4) | match | PASS |
| 0x00ca2970 | 0x00f5e82c | iNumberActorsInCombatPlayer | 0x00000014 (i32 20) | match | PASS |
| 0x00ca29d0 | 0x00f5e838 | iNumberActorsAllowedToFollowPlayer | 0x00000006 (i32 6) | match | PASS |
| 0x00ca2a30 | 0x00f5e844 | fAIMoveDistanceToRecalcFollowPath | 0x43960000 (300.0) | match | PASS |
| 0x00ca2a90 | 0x00f5e850 | fAIPursueDistanceLineOfSight | 0x451c4000 (2500.0) | match | PASS |
| 0x00ca2af0 | 0x00f5e85c | fAIEscortWaitDistanceExterior | 0x40000000 (2.0) | match | PASS |
| 0x00ca2b50 | 0x00f5e868 | fAIEscortWaitDistanceInterior | 0x44000000 (512.0) | match | PASS |
| 0x00ca2bb0 | 0x00f5e874 | fAIEscortHysteresisWidth | 0x42480000 (50.0) | match | PASS |
| 0x00ca2c10 | 0x00f5e880 | fAItalktosameNPCtimer | 0x42f00000 (120.0) | match | PASS |
| 0x00ca2c70 | 0x00f5e88c | fAItalktoNPCtimer | 0x42700000 (60.0) | match | PASS |
| 0x00ca2cd0 | 0x00f5e898 | fAIMaxHeadTrackDistanceFromPC | 0x44fa0000 (2000.0) | match | PASS |
| 0x00ca2d30 | 0x00f5e8a4 | fAIMaxHeadTrackDistance | 0x43c80000 (400.0) | match | PASS |
| 0x00ca2d90 | 0x00f5e8b0 | fAIBestHeadTrackDistance | 0x43fa0000 (500.0) | match | PASS |
| 0x00ca2df0 | 0x00f5e8bc | fAIInteriorHeadTrackMult | 0x3f000000 (0.5) | match | PASS |
| 0x00ca2e50 | 0x00f5e8c8 | fAIMinGreetingDistance | 0x43160000 (150.0) | match | PASS |
| 0x00ca2eb0 | 0x00f5e8d4 | fAIMaxSmileDistance | 0x43480000 (200.0) | match | PASS |

## Result

- **Flip-ready: 25 / 25** (all PASS, under the same four shared disclosed seams settled in slices 1–4 — verified reused unchanged by diff, none re-litigated).
- NOT-PASS rows: none.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~07:38 JST.
