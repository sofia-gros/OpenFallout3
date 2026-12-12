# S2-RA-F3BLK-CA-2 status — independent re-audit, f3blk_00ca0000 second slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run; ledger NOT flipped by this lane.
- Target: commit 483afe16ef205c14dbc8476ece04212be5c89315 on port/s2-w05 (stacked on b039100).
- Code audited from the implementation lane's archive `step2-scratch-f3blk-ca-2/ca2_483afe1.tar` (SHA-256 8ca9c42e6ab3f89255e8c8fa555d9c895474666d07b8d1b41fb2966e0551693c — verified this lane, matches implementation record). LF-normalized git blob hashes of the extracted files match the implementation record exactly: setting_collection.rs = aefb8f1366963c7d6d80083dc34c158cdade7fb8, lib.rs = 7841a371ad7621cd88d6d98308c71b20ae9f24e2. Base (b039100) blobs likewise reproduce slice 1's audited hashes (6cdbc46e… / 44b8c3d1…).

## Own exe evidence (~/workspace/openfallout3/playercam-work/Fallout3.exe, capstone + section reads this lane; script/output in ~/workspace/openfallout3/ra-f3blk-ca-2-scratch/audit.py / audit_out.txt)

- All 25 initializers (0x00ca0990 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4, singleton dereferenced unconditionally); `push <thunk>; call 0x00c00d1f` (atexit import). Only SEH handler, object pointer, thunk pointer vary per row. Full disassembly spot-verified for rows 0x00ca0990 / 0x00ca0cf0 / 0x00ca0e70 / 0x00ca1290, structured sequence for all 25.
- atexit thunks 0x00d8acf0 + 0x10·k (25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — object matches the row's initializer push in every case.
- Shared seams re-checked against the binary (settled in slice 1, NOT re-litigated): collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0 (Register, +4), 0x00402ba0 (Remove, +8)] ✓; setting vtable 0x00db3a94 slot+0 = 0x004031f0 ✓; ensure bucket-count arg dword [0x00f4d614] = 401 ✓. Port-side reuse verified by diff (below): the b039100→483afe1 diff to setting_collection.rs contains ONLY additions (25 statics, SECOND_BLOCK_SETTINGS, 25 initializer fns, 2 new tests) plus 4 changed lines (2 header-doc lines now saying 50 settings, and 2 lines in the pre-existing global-initializer test extending its array 25→50 and count assert 25→50). The ensure/Register/Remove/map-set/find/erase machinery, the shared `initialize_setting` helper, and the exit-cleanup code are byte-unchanged from slice 1's audited code — the four shared seams (TLS heap-context no-state, atexit→LIFO cleanup registry, alloc-failure panic ≙ canon crash, destructor vtable-restore shell as S001 現代化層） therefore carry over unchanged.
- Destructor 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → collection vtable +8 (Remove) with the object → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi+8 name], 0x53` / jne skip. All 25 slice-2 names begin 'f' (0x66, 23 rows) or 'i' (0x69, 2 rows) — first bytes read from .rdata this lane — so the cleanup branch is binary-proven NEVER taken for these 25 rows. ✓ (specific check requested in the brief)
- Setting objects in .data (0x00f5e430 + 12·k, 25/25 read this lane): +0x00 vtable = 0x00db3a94 for all 25; +0x04 value bits and +0x08 name pointer → name bytes from .rdata — all 25 match the port statics exactly (table below).

## Specific re-verifications requested in the brief

- **f32/i32 interpretation**: port `value_as_i32` = bits as i32, `value_as_f32` = f32::from_bits(bits) (unchanged slice-1 code). 0x00ca0cf0 fFightDistanceMult bits 0xbba3d70a decoded from the bits this lane: f32 = −0.004999999888241291, i.e. the f32 nearest **−0.005** — implementation lane's corrected annotation CONFIRMED (−0.001 was wrong); port static carries bits 0xbba3_d70a and its test asserts value_as_f32() == −0.005. ✓
- **Two i32 rows**: 0x00ca0e70 iAIFriendlyHitMinDisposition bits 0x0000000f = i32 **15** ✓; 0x00ca1290 iFriendHitCombatAllowed bits 0x00000003 = i32 **3** ✓ (both read from exe .data this lane; port statics 0x0000_000f / 0x0000_0003 and test asserts 15 / 3). All other 23 rows are f-prefixed with f32-sensible bits, each decoded this lane and matching the implementation table (0.5, −10.0, 0.0, 5.0, 50.0, −1.0, −80.0, 1.0, 1.0, −0.005, −50.0, 1.0, 3.0, 10.0, 350.0, 0.0, −1.0, 0.0, −1.0, 50.0, −1.0, 10.0, 0.5).
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over the whole b039100→483afe1 diff (setting_collection.rs + lib.rs): **ZERO**. (lib.rs contains 15 pre-existing FUN_ mentions in older doc comments — identical count in the base file; the only lib.rs change is adding `SECOND_BLOCK_SETTINGS` to the pub-use list. setting_collection.rs itself: zero.)
- **Exclusions**: next initializer 0x00ca12f0 read this lane (object 0x00f5e55c, name iFriendHitNonCombatAllowed) — that name and VA 0x00ca12f0 appear NOWHERE in the new code ✓; module contains exactly 50 statics / 50 initializer fns (25 slice-1 + 25 slice-2). 0x00ca74f0 body re-read this lane = `mov ecx,0x01073230; jmp 0x008a8440` forwarding thunk （現代化層）, untouched and unimplemented by this slice ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4, object dereferenced unconditionally → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper: ensure → register → exit-cleanup registration), in address order in SECOND_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca0990 | 0x00f5e430 | fDispTargetFactionRankMult | 0x3f000000 | match | PASS |
| 0x00ca09f0 | 0x00f5e43c | fDispTargetWeaponBase | 0xc1200000 | match | PASS |
| 0x00ca0a50 | 0x00f5e448 | fDispTargetDiseaseBase | 0x00000000 | match | PASS |
| 0x00ca0ab0 | 0x00f5e454 | fDispTargetCharOffset | 0x40a00000 | match | PASS |
| 0x00ca0b10 | 0x00f5e460 | fFightDispBase | 0x42480000 | match | PASS |
| 0x00ca0b70 | 0x00f5e46c | fFightDispMult | 0xbf800000 | match | PASS |
| 0x00ca0bd0 | 0x00f5e478 | fFightAggrBase | 0xc2a00000 | match | PASS |
| 0x00ca0c30 | 0x00f5e484 | fFightAggrMult | 0x3f800000 | match | PASS |
| 0x00ca0c90 | 0x00f5e490 | fFightDistanceBase | 0x3f800000 | match | PASS |
| 0x00ca0cf0 | 0x00f5e49c | fFightDistanceMult | 0xbba3d70a (f32 −0.005) | match | PASS |
| 0x00ca0d50 | 0x00f5e4a8 | fFightFriendDispBase | 0xc2480000 | match | PASS |
| 0x00ca0db0 | 0x00f5e4b4 | fFightFriendDispMult | 0x3f800000 | match | PASS |
| 0x00ca0e10 | 0x00f5e4c0 | fFightAbleToDetectTimer | 0x40400000 | match | PASS |
| 0x00ca0e70 | 0x00f5e4cc | iAIFriendlyHitMinDisposition | 0x0000000f (i32 15) | match | PASS |
| 0x00ca0ed0 | 0x00f5e4d8 | fSearchPackageTimer | 0x41200000 | match | PASS |
| 0x00ca0f30 | 0x00f5e4e4 | fSearchPackageDistanceToTarget | 0x43af0000 | match | PASS |
| 0x00ca0f90 | 0x00f5e4f0 | fAiAcquireStealBase | 0x00000000 | match | PASS |
| 0x00ca0ff0 | 0x00f5e4fc | fAiAcquireStealMult | 0xbf800000 | match | PASS |
| 0x00ca1050 | 0x00f5e508 | fAiAcquirePickBase | 0x00000000 | match | PASS |
| 0x00ca10b0 | 0x00f5e514 | fAiAcquirePickMult | 0xbf800000 | match | PASS |
| 0x00ca1110 | 0x00f5e520 | fAiAcquireKillBase | 0x42480000 | match | PASS |
| 0x00ca1170 | 0x00f5e52c | fAiAcquireKillMult | 0xbf800000 | match | PASS |
| 0x00ca11d0 | 0x00f5e538 | fFriendHitTimer | 0x41200000 | match | PASS |
| 0x00ca1230 | 0x00f5e544 | fFriendMinimumLastHitTime | 0x3f000000 | match | PASS |
| 0x00ca1290 | 0x00f5e550 | iFriendHitCombatAllowed | 0x00000003 (i32 3) | match | PASS |

## Result

- **Flip-ready: 25 / 25** (all PASS, under the same four shared disclosed seams settled in slice 1 — verified reused unchanged by diff, none re-litigated, none unproven).
- NOT-PASS rows: none.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~07:20 JST.
