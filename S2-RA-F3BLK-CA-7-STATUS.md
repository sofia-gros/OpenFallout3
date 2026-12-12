# S2-RA-F3BLK-CA-7 status — independent re-audit, f3blk_00ca0000 seventh slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run by this lane; ledger NOT flipped by this lane.
- Target: commit 792522dfde5c0841d848a44ab70871b4c8b772f8 on port/s2-w05 (stacked on 800cc9d).
- Code obtained independently: PC `git archive` of 792522d (PC HEAD verified = 792522dfde5c0841d848a44ab70871b4c8b772f8), single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-7/ra_ca7_792522d.tar, SHA-256 **92bbf5d1bf1f067e88f966b9489c28f4e6a0d46b71a33217313ef9e7e8110c8a** verified on VM after transfer completed (matches PC Get-FileHash and the implementation lane's recorded hash). Extracted to step2-scratch-ra-ca-7/tree/.

## Own exe evidence (~/workspace/openfallout3/playercam-work/Fallout3.exe, capstone disassembly + section reads this lane; script/output in step2-scratch-ra-ca-7/audit.py / audit_out.txt)

- All 25 initializers (0x00ca3870 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). Full disassembly recorded for 0x00ca3870, 0x00ca40b0 and 0x00ca4170 — byte-pattern identical apart from object/thunk/SEH-handler operands.
- atexit thunks 0x00d8b4c0 + 0x10·k (25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — object matches the row's initializer push in every case (special thunks re-disassembled individually: 0x00d8b4e0 → ecx=0x00f5ea24 for sFirstPersonSkeleton; 0x00d8b620 → ecx=0x00f5eb14 for 0x00ca40b0).
- Setting objects in .data (0x00f5ea0c + 12·k, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison, port_match=True for 25/25). Module total in port: exactly 175 statics / 175 initializer fns; SEVENTH_BLOCK_SETTINGS holds exactly the 25 slice-7 statics in address order; the 25 new initializer fns carry VA doc comments 0x00ca3870–0x00ca4170 in address order.
- Ledger traces (audit/chunks/ledger-S026.tsv, read this lane): all 25 rows carry objects DAT_00f5ea0c..DAT_00f5eb2c stepping 12 and thunks FUN_00d8b4c0..FUN_00d8b640 stepping 0x10, matching the exe exactly. The sole label divergence is 0x00ca40b0 (see below).

## Special rows — explicit verdicts

- **0x00ca3930 sFirstPersonSkeleton (string-pointer row)**: object 0x00f5ea24, vtable 0x00db3a94, value slot bits = **0x00de9180** — NOT an f32/i32; it is a pointer into .rdata, and the bytes at 0x00de9180 read this lane are exactly `Characters\_1stPerson\Skeleton.NIF` (NUL-terminated). Port stores the value-slot bits verbatim (0x00de_9180, asserted in its test) — matches the binary element-for-element. **PASS.**
- **0x00ca40b0 fOverShoulderRotMult — "RegistrySetting" arbitration**: the ledger trace labels its object `RegistrySetting DAT_00f5eb14`, but the REAL BINARY arbitrates against that label: object 0x00f5eb14 in .data has +0 vtable = **0x00db3a94** (the plain Setting vtable, same as all other 24 rows), its initializer 0x00ca40b0 is the identical 28-instruction Setting pattern (ensure 0x00403080 → Register via collection vtable +4 → atexit 0x00d8b620), and its thunk 0x00d8b620 is `mov ecx,0x00f5eb14; jmp 0x00403170`. No distinct RegistrySetting vtable, size, initializer or destructor exists at this row in the bytes. **Verdict: the implementation is correct — it is a plain Setting row (bits 0x3f19999a = 0.6); the ledger's "RegistrySetting" label is a decompiler naming artefact, not a binary difference. PASS.**

## Four shared seams — judgement as applied to these 25 rows

Base→new diff (800cc9d files vs 792522d archive, this lane): setting_collection.rs = 287 added lines, exactly 4 removed/changed lines (header doc 150→175 settings / 6→7 blocks, initializer array [fn(); 150]→[175], registered-count assert 150→175, plus the aggregate-test extension); lib.rs = only `SEVENTH_BLOCK_SETTINGS` added to the pub-use list. Ensure/Register/Remove machinery, the shared `initialize_setting` helper and exit cleanup are byte-unchanged — seams carry over as settled in slices 1–6, re-verified at the points CA-7 touches:

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data this lane, including the string-pointer row (value slot holds the pointer bits verbatim). ✓
2. **Ensure singleton (0x00403080, 401 buckets)** — every one of the 25 initializers calls it first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own object pushed; port machinery for register/lookup/remove unchanged by the diff. ✓
4. **Destructor vtable shell (atexit thunk → 0x00403170: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip)** — re-disassembled this lane. **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 (20 rows), 'i' = 0x69 (4 rows: iInventoryMenuIdleDelay, iActorTurnDegree, iActorKeepTurnDegree, iActorTorsoMaxRotation) and 's' = 0x73 (1 row: sFirstPersonSkeleton — lowercase 's', not 0x53 'S'). None equals 0x53, so the cleanup call at 0x004031d9 (ecx=0x01090a78, call 0x0086ba60) is binary-proven unreachable for all 25 rows. ✓

- **i32 rows decoded by this lane**: 0x00ca3c90 bits 0x0000000a = **10** ✓; 0x00ca3e70 0x00000064 = **100** ✓; 0x00ca3ed0 0x0000000a = **10** ✓; 0x00ca3f30 0x0000002d = **45** ✓ (port tests assert 10/100/45 via value_as_i32()).
- **Fractional/negative f32 decoded from bits by this lane**: 0x00ca3a50 0x3f59999a = **0.85** ✓; 0x00ca3b10 0x3d4ccccd = **0.05** ✓; 0x00ca3d50 0x3e19999a = **0.15** ✓; 0x00ca3db0 0x3dcccccd = **0.1** ✓; 0x00ca3e10 0x3e99999a = **0.3** ✓; 0x00ca4050 0xc1200000 = **-10.0** ✓; 0x00ca40b0 0x3f19999a = **0.6** ✓; zero rows 0x00ca3f90 / 0x00ca4110 bits 0x00000000 = 0.0 ✓.
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2|f3m_|RegistrySetting` over all added lines of both changed files: **ZERO**.
- **Exclusions**: next row 0x00ca41d0 read this lane (object 0x00f5eb38, name fOverShoulderOffsetPointZoomingZ, bits 0xc1200000) — that VA and name appear NOWHERE in the new code ✓; 0x00ca74f0 body re-read = `mov ecx,0x01073230; jmp 0x008a8440` forwarding thunk (現代化層), absent from the port code, untouched ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in SEVENTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca3870 | 0x00f5ea0c | fVanityModeAutoYSpeed | 0x40000000 (2.0) | match | PASS |
| 0x00ca38d0 | 0x00f5ea18 | fVanityModeAutoYDegrees | 0x41b00000 (22.0) | match | PASS |
| 0x00ca3930 | 0x00f5ea24 | sFirstPersonSkeleton | 0x00de9180 (ptr → "Characters\_1stPerson\Skeleton.NIF") | match | PASS |
| 0x00ca3990 | 0x00f5ea30 | fFirstPersonZoomMinMult | 0x3e800000 (0.25) | match | PASS |
| 0x00ca39f0 | 0x00f5ea3c | fFirstPersonZoomMaxMult | 0x40a00000 (5.0) | match | PASS |
| 0x00ca3a50 | 0x00f5ea48 | fFirstPersonHandFollowMult | 0x3f59999a (0.85) | match | PASS |
| 0x00ca3ab0 | 0x00f5ea54 | fFirstPersonHandChaseSeconds | 0x40000000 (2.0) | match | PASS |
| 0x00ca3b10 | 0x00f5ea60 | fFirstPersonHandChaseSecondsAttack | 0x3d4ccccd (0.05) | match | PASS |
| 0x00ca3b70 | 0x00f5ea6c | fFirstPersonCameraMult | 0x3f800000 (1.0) | match | PASS |
| 0x00ca3bd0 | 0x00f5ea78 | fChase3rdPersonVanityXYMult | 0x3f000000 (0.5) | match | PASS |
| 0x00ca3c30 | 0x00f5ea84 | fChase3rdPersonZUnitsPerSecond | 0x43960000 (300.0) | match | PASS |
| 0x00ca3c90 | 0x00f5ea90 | iInventoryMenuIdleDelay | 0x0000000a (i32 10) | match | PASS |
| 0x00ca3cf0 | 0x00f5ea9c | fCharacterDefaultTurningSpeed | 0x42b40000 (90.0) | match | PASS |
| 0x00ca3d50 | 0x00f5eaa8 | fPCTurnAnimDeltaThreshold | 0x3e19999a (0.15) | match | PASS |
| 0x00ca3db0 | 0x00f5eab4 | fPCTurnAnimMinTime | 0x3dcccccd (0.1) | match | PASS |
| 0x00ca3e10 | 0x00f5eac0 | fActorTurnAnimMinTime | 0x3e99999a (0.3) | match | PASS |
| 0x00ca3e70 | 0x00f5eacc | iActorTurnDegree | 0x00000064 (i32 100) | match | PASS |
| 0x00ca3ed0 | 0x00f5ead8 | iActorKeepTurnDegree | 0x0000000a (i32 10) | match | PASS |
| 0x00ca3f30 | 0x00f5eae4 | iActorTorsoMaxRotation | 0x0000002d (i32 45) | match | PASS |
| 0x00ca3f90 | 0x00f5eaf0 | fOverShoulderStartBlendDist | 0x00000000 (0.0) | match | PASS |
| 0x00ca3ff0 | 0x00f5eafc | fOverShoulderPosX | 0x42200000 (40.0) | match | PASS |
| 0x00ca4050 | 0x00f5eb08 | fOverShoulderPosZ | 0xc1200000 (-10.0) | match | PASS |
| 0x00ca40b0 | 0x00f5eb14 | fOverShoulderRotMult | 0x3f19999a (0.6) — ledger "RegistrySetting" label refuted by binary, plain Setting | match | PASS |
| 0x00ca4110 | 0x00f5eb20 | fOverShoulderOffsetPointZoomingX | 0x00000000 (0.0) | match | PASS |
| 0x00ca4170 | 0x00f5eb2c | fOverShoulderOffsetPointZoomingY | 0x461c4000 (10000.0) | match | PASS |

## Result

- **Flip-ready: 25 / 25** (all PASS, under the same shared disclosed seams settled in slices 1–6 — verified reused unchanged by diff, none re-litigated).
- NOT-PASS rows: none.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~07:50 JST.
