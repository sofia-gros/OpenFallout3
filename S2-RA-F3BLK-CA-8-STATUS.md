# S2-RA-F3BLK-CA-8 status — independent re-audit, f3blk_00ca0000 eighth slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run by this lane; ledger NOT flipped by this lane.
- Target: commit a47733aae1398bec6b46794e77ecd8219424609f on port/s2-w05 (stacked on 792522d).
- Code obtained independently: PC `git archive` of a47733a (PC HEAD verified = a47733aae1398bec6b46794e77ecd8219424609f), single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-8/ra_ca8_a47733a.tar, SHA-256 **fd4970cefed4f7f951268f8d53ff80718d25c21c5fa618104a1251f38933f829** verified on VM after transfer completed (matches PC Get-FileHash and the implementation lane's recorded hash). Extracted to step2-scratch-ra-ca-8/tree/. Note: archive files carry CRLF; `diff --strip-trailing-cr` vs the implementation lane's LF working copies (setting_collection_new.rs 18ab3272…, lib_new.rs d1aa4f5a…) = ZERO content difference for both files.

## Own exe evidence (~/workspace/openfallout3/playercam-work/Fallout3.exe, capstone disassembly + section reads this lane; script/output in step2-scratch-ra-ca-8/audit.py / audit_out.txt; port comparison in port_compare.txt)

- All 25 initializers (0x00ca41d0 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). Full disassembly recorded for 0x00ca41d0.
- atexit thunks 0x00d8b650 + 0x10·k (25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — object matches the row's initializer push in every case.
- Setting objects in .data (0x00f5eb38 + 12·k, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison, ALL_MATCH=True for 25/25). Module total in port: exactly 200 `initialize_setting_*` fns; EIGHTH_BLOCK_SETTINGS holds exactly the 25 slice-8 statics in address order; the 25 new initializer fns carry VA doc comments 0x00ca41d0–0x00ca4ad0 in address order, each body = `initialize_setting(&<its static>)`.
- Ledger traces (audit/chunks/ledger-S026.tsv, read this lane): all 25 rows carry objects DAT_00f5eb38..DAT_00f5ec58 stepping 12 and thunks FUN_00d8b650..FUN_00d8b7d0 stepping 0x10, matching the exe exactly; all 25 ledger verdicts are 関数がない未実装 (pre-implementation state).

## Spelling rows — explicit verdicts (name bytes read from .rdata this lane)

- **0x00ca4410 iLowResponsiblityLevel** (nameptr 0x00de94b0): exe bytes spell "Responsiblity" — missing the second "i" of Responsibility. Port reproduces it exactly (static LOW_RESPONSIBLITY_LEVEL, bits 0x00000024). **PASS.**
- **0x00ca4470 iMediumResponsiblityLevel** (nameptr 0x00de94c8): same exe misspelling. Port reproduces it exactly (bits 0x00000032). **PASS.**
- **0x00ca44d0 iHighResponsibility** (nameptr 0x00de94e4): exe bytes spell "Responsibility" correctly and there is NO "Level" suffix. Port matches exactly (bits 0x0000005a). **PASS.**

## Four shared seams — judgement as applied to these 25 rows

Base→new diff (implementation lane's CA-7 base files vs CA-8 new files, cross-checked against this lane's archive): setting_collection.rs additions = the 25 statics + EIGHTH_BLOCK_SETTINGS array + 25 initializer fns + 2 tests; changed lines only = header doc 175→200 settings / 7→8 blocks, initializer array [fn(); 175]→[200], registered-count assert 175→200, aggregate-test extension; lib.rs = only `EIGHTH_BLOCK_SETTINGS` added to the pub-use list. Ensure/Register/Remove machinery, the shared `initialize_setting` helper and exit cleanup are unchanged — seams carry over as settled in slices 1–7, re-verified at the points CA-8 touches:

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets)** — every one of the 25 initializers calls it first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own object pushed; port machinery unchanged by the diff. ✓
4. **Destructor vtable shell (atexit thunk → 0x00403170: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip)** — re-disassembled this lane (0x4031ce: cmp 0x53; cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 (21 rows) and 'i' = 0x69 (4 rows: iLowResponsiblityLevel, iMediumResponsiblityLevel, iHighResponsibility, iCurrentTargetBonus). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **i32 rows decoded by this lane**: 0x00ca4410 = **36** ✓; 0x00ca4470 = **50** ✓; 0x00ca44d0 = **90** ✓; 0x00ca4710 = **50** ✓ (port tests assert 36/50/90/50 via value_as_i32()).
- **Fractional/negative f32 decoded from bits by this lane**: 0x00ca41d0 0xc1200000 = **-10.0** ✓; 0x00ca4230 0x42c4cccd = **98.4** ✓; 0x00ca42f0 0xc1c66666 = **-24.8** ✓; 0x00ca4650 / 0x00ca4950 0x3f4ccccd = **0.8** ✓; 0x00ca48f0 0x3f000000 = **0.5** ✓; 0x00ca4ad0 0x3f99999a = **1.2** ✓.
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2|f3m_|RegistrySetting` over all added lines of both changed files: **ZERO**.
- **Exclusions**: next row 0x00ca4b30 read this lane (object 0x00f5ec64, name fCheckDeadBodyTimer, bits 0x41a00000) — that VA and name appear NOWHERE in the new code ✓; 0x00ca74f0 body re-read = `mov ecx,0x01073230; jmp 0x008a8440` forwarding thunk (現代化層), absent from the port code, untouched ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in EIGHTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca41d0 | 0x00f5eb38 | fOverShoulderOffsetPointZoomingZ | 0xc1200000 (-10.0) | match | PASS |
| 0x00ca4230 | 0x00f5eb44 | fOverShoulderOffsetPointX | 0x42c4cccd (98.4) | match | PASS |
| 0x00ca4290 | 0x00f5eb50 | fOverShoulderOffsetPointY | 0x41800000 (16.0) | match | PASS |
| 0x00ca42f0 | 0x00f5eb5c | fOverShoulderOffsetPointZ | 0xc1c66666 (-24.8) | match | PASS |
| 0x00ca4350 | 0x00f5eb68 | fMountedMaxLookingDown | 0x42200000 (40.0) | match | PASS |
| 0x00ca43b0 | 0x00f5eb74 | fSittingMaxLookingDown | 0x42200000 (40.0) | match | PASS |
| 0x00ca4410 | 0x00f5eb80 | iLowResponsiblityLevel (exe misspelling) | 0x00000024 (i32 36) | match | PASS |
| 0x00ca4470 | 0x00f5eb8c | iMediumResponsiblityLevel (exe misspelling) | 0x00000032 (i32 50) | match | PASS |
| 0x00ca44d0 | 0x00f5eb98 | iHighResponsibility (correct spelling, no "Level") | 0x0000005a (i32 90) | match | PASS |
| 0x00ca4530 | 0x00f5eba4 | fDistanceExteriorReactCombat | 0x44160000 (600.0) | match | PASS |
| 0x00ca4590 | 0x00f5ebb0 | fDistanceInteriorReactCombat | 0x43960000 (300.0) | match | PASS |
| 0x00ca45f0 | 0x00f5ebbc | fFleeIsSafeTimer | 0x41f00000 (30.0) | match | PASS |
| 0x00ca4650 | 0x00f5ebc8 | fBowHoldTimer | 0x3f4ccccd (0.8) | match | PASS |
| 0x00ca46b0 | 0x00f5ebd4 | fCombatRoundAmount | 0x40400000 (3.0) | match | PASS |
| 0x00ca4710 | 0x00f5ebe0 | iCurrentTargetBonus | 0x00000032 (i32 50) | match | PASS |
| 0x00ca4770 | 0x00f5ebec | fRemoteCombatMissedAttack | 0x40800000 (4.0) | match | PASS |
| 0x00ca47d0 | 0x00f5ebf8 | fDyingTimer | 0x40000000 (2.0) | match | PASS |
| 0x00ca4830 | 0x00f5ec04 | fReEquipArmorTime | 0x3f800000 (1.0) | match | PASS |
| 0x00ca4890 | 0x00f5ec10 | fPlayerDeathReloadTime | 0x40a00000 (5.0) | match | PASS |
| 0x00ca48f0 | 0x00f5ec1c | fPlayerWeaponReloadTimer | 0x3f000000 (0.5) | match | PASS |
| 0x00ca4950 | 0x00f5ec28 | fPlayerPipBoyLightTimer | 0x3f4ccccd (0.8) | match | PASS |
| 0x00ca49b0 | 0x00f5ec34 | fObjectWeightPickupDetectionMult | 0x3f800000 (1.0) | match | PASS |
| 0x00ca4a10 | 0x00f5ec40 | fSpellCastingDetectionMod | 0x41200000 (10.0) | match | PASS |
| 0x00ca4a70 | 0x00f5ec4c | fSpellCastingDetectionHitActorMod | 0x42200000 (40.0) | match | PASS |
| 0x00ca4ad0 | 0x00f5ec58 | fDetectionActionTimer | 0x3f99999a (1.2) | match | PASS |

## Result

- **Flip-ready: 25 / 25** (all PASS, under the same shared disclosed seams settled in slices 1–7 — verified reused unchanged by diff, none re-litigated).
- NOT-PASS rows: none.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~08:05 JST.
