# S2-RA-F3BLK-CA-6 status — independent re-audit, f3blk_00ca0000 sixth slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run; ledger NOT flipped by this lane.
- Target: commit 800cc9dfcfc96cd9c4da1b0563b9c5b428c338e0 on port/s2-w05 (stacked on ac61b45).
- Code audited from the implementation lane's archive `step2-scratch-f3blk-ca-6/ca6_800cc9d.tar` (SHA-256 a33627c54ebe799c781d72ee2c7879cd2e135c3a9a92a2290154a1d7f10e6b6b — computed this lane). Archive files byte-identical to the lane's VM originals modulo CRLF; LF-normalized git blob hashes: setting_collection.rs (crates/fo3_ui/src/) = 0ace73e79faf2d8c620904c1e3f39c1c2b7fce86, lib.rs (crates/fo3_ui/src/) = 6e1e69a31aed23dd039b24c2ba6075ec23cde073.

## Own exe evidence (~/workspace/openfallout3/playercam-work/Fallout3.exe, capstone disassembly + section reads this lane; script/output in ~/workspace/openfallout3/ra-f3blk-ca-6-scratch/audit.py / audit_out.txt)

- All 25 initializers (0x00ca2f10 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). Full disassembly recorded for rows 0x00ca2f10 and 0x00ca3810; structured sequence verified for all 25.
- atexit thunks 0x00d8b330 + 0x10·k (25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — object matches the row's initializer push in every case.
- Shared seams re-checked (settled slices 1–5, NOT re-litigated): collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0 (Register +4), 0x00402ba0 (Remove +8)] ✓; setting vtable 0x00db3a94 slot+0 = 0x004031f0 ✓; ensure bucket arg dword [0x00f4d614] = 401 ✓. Port-side reuse by diff: ac61b45→800cc9d diff to setting_collection.rs = 283 added lines + exactly 3 changed lines (header doc 125→150 settings, initializer array 125→150, registered-count assert 125→150) — 25 statics, SIXTH_BLOCK_SETTINGS, 25 initializer fns, new tests, global test extended. Ensure/Register/Remove machinery, shared `initialize_setting` helper and exit-cleanup byte-unchanged — the shared seams carry over unchanged. Only lib.rs change: `SIXTH_BLOCK_SETTINGS` added to the pub-use list.
- Destructor 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → collection vtable +8 (Remove) → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip. All 25 slice-6 names begin 'f' (0x66, 24 rows) or 'i' (0x69, 1 row) — first bytes read from .rdata this lane — so the 0x53-gate is binary-proven NEVER taken for these 25 rows. ✓
- Setting objects in .data (0x00f5e8e0 + 12·k, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison, port_match=True for 25/25). Module total: exactly 150 statics / 150 initializer fns; SIXTH_BLOCK_SETTINGS holds exactly the 25 slice-6 statics in address order; the 25 new initializer fns carry VA doc comments 0x00ca2f10–0x00ca3810 in address order.

## Specific re-verifications

- **Exe spelling byte-for-byte** (name bytes read from exe .rdata this lane): `fAIAwareofPlayerTimer` (lowercase "of") ✓ — port static carries exactly this string (programmatic byte comparison).
- **i32 row (1) decoded by this lane**: 0x00ca31b0 bits 0x00000064 = i32 **100** ✓ (port test asserts it via value_as_i32()).
- **Fractional f32 decoded from bits by this lane**: 0x00ca3330 fPowerAttackDelay 0x3e99999a = f32 0.30000001192092896, nearest f32 to **0.3** ✓; 0x00ca3450 0x3dcccccd = **0.1** ✓; 0x00ca2f70/0x00ca33f0 0x3d4ccccd = **0.05** ✓; 0x00ca32d0/0x00ca3390 0x3e800000 = **0.25** ✓.
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over the whole ac61b45→800cc9d diff (both files): **ZERO**.
- **Exclusions**: next initializer 0x00ca3870 read this lane (object 0x00f5ea0c, name fVanityModeAutoYSpeed, bits 0x40000000) — VA 0x00ca3870 and that name appear NOWHERE in the new code ✓; 0x00ca74f0 body re-read this lane = `mov ecx,0x01073230; jmp 0x008a8440` forwarding thunk (現代化層), absent from the port code, untouched ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in SIXTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca2f10 | 0x00f5e8e0 | fAIGreetingTimer | 0x41a00000 (20.0) | match | PASS |
| 0x00ca2f70 | 0x00f5e8ec | fAIDefaultSpeechMult | 0x3d4ccccd (0.05) | match | PASS |
| 0x00ca2fd0 | 0x00f5e8f8 | fAIHoldDefaultHeadTrackTimer | 0x41200000 (10.0) | match | PASS |
| 0x00ca3030 | 0x00f5e904 | fAIExteriorSpectatorDetection | 0x447a0000 (1000.0) | match | PASS |
| 0x00ca3090 | 0x00f5e910 | fAIExteriorSpectatorDistance | 0x43e10000 (450.0) | match | PASS |
| 0x00ca30f0 | 0x00f5e91c | fAIInteriorSpectatorDetection | 0x44160000 (600.0) | match | PASS |
| 0x00ca3150 | 0x00f5e928 | fAIInteriorSpectatorDistance | 0x43480000 (200.0) | match | PASS |
| 0x00ca31b0 | 0x00f5e934 | iAIDistanceRadiusMinLocation | 0x00000064 (i32 100) | match | PASS |
| 0x00ca3210 | 0x00f5e940 | fAITrespassWarningTimer | 0x41200000 (10.0) | match | PASS |
| 0x00ca3270 | 0x00f5e94c | fAIAwareofPlayerTimer | 0x40a00000 (5.0) | match | PASS |
| 0x00ca32d0 | 0x00f5e958 | fAIConversationExploreTime | 0x3e800000 (0.25) | match | PASS |
| 0x00ca3330 | 0x00f5e964 | fPowerAttackDelay | 0x3e99999a (0.3) | match | PASS |
| 0x00ca3390 | 0x00f5e970 | fVanityModeDelay | 0x3e800000 (0.25) | match | PASS |
| 0x00ca33f0 | 0x00f5e97c | fVanityModeWheelInMult | 0x3d4ccccd (0.05) | match | PASS |
| 0x00ca3450 | 0x00f5e988 | fVanityModeWheelOutMult | 0x3dcccccd (0.1) | match | PASS |
| 0x00ca34b0 | 0x00f5e994 | fVanityModeWheelMin | 0x41f00000 (30.0) | match | PASS |
| 0x00ca3510 | 0x00f5e9a0 | fVanityModeWheelMax | 0x44160000 (600.0) | match | PASS |
| 0x00ca3570 | 0x00f5e9ac | fVanityModeWheelDefault | 0x42700000 (60.0) | match | PASS |
| 0x00ca35d0 | 0x00f5e9b8 | fVanityModeForceDefault | 0x43960000 (300.0) | match | PASS |
| 0x00ca3630 | 0x00f5e9c4 | fVanityModeWheelDeadMin | 0x42960000 (75.0) | match | PASS |
| 0x00ca3690 | 0x00f5e9d0 | fVanityModeXMult | 0x41f00000 (30.0) | match | PASS |
| 0x00ca36f0 | 0x00f5e9dc | fVanityModeYMult | 0x41200000 (10.0) | match | PASS |
| 0x00ca3750 | 0x00f5e9e8 | fVanityModeXBoxXMult | 0x40800000 (4.0) | match | PASS |
| 0x00ca37b0 | 0x00f5e9f4 | fVanityModeAutoDelay | 0x41f00000 (30.0) | match | PASS |
| 0x00ca3810 | 0x00f5ea00 | fVanityModeAutoXSpeed | 0x40e00000 (7.0) | match | PASS |

## Result

- **Flip-ready: 25 / 25** (all PASS, under the same shared disclosed seams settled in slices 1–5 — verified reused unchanged by diff, none re-litigated).
- NOT-PASS rows: none.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~07:42 JST.
