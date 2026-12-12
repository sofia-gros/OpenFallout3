# S2-RA-F3BLK-CA-4 status — independent re-audit, f3blk_00ca0000 fourth slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run; ledger NOT flipped by this lane.
- Target: commit 113e7781e59804b844baa33f5259bce1fc198db2 on port/s2-w05 (stacked on b4992d7).
- Code audited from the implementation lane's archive `step2-scratch-f3blk-ca-4/ca4_113e778.tar` (SHA-256 f504c4ce07816fbbe66cf5e93c10737ee0daebdb59ef3d393643563c33db4005 — verified this lane, matches implementation record). LF-normalized git blob hashes match the record exactly: setting_collection.rs = 4b480fc1320458afc180ff13f2ccf31bc2bb27ed, lib.rs = ebffb1838a49ca327739d0a74c042fc994906586.

## Own exe evidence (~/workspace/openfallout3/playercam-work/Fallout3.exe, capstone disassembly + section reads this lane; script/output in ~/workspace/openfallout3/ra-f3blk-ca-4-scratch/audit.py / audit_out.txt)

- All 25 initializers (0x00ca1c50 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). Only SEH handler, object, thunk vary. Full disassembly recorded for rows 0x00ca1c50 and 0x00ca2550; structured sequence verified for all 25.
- atexit thunks 0x00d8b010 + 0x10·k (25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — object matches the row's initializer push in every case.
- Shared seams re-checked (settled slices 1–2, NOT re-litigated): collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0 (Register +4), 0x00402ba0 (Remove +8)] ✓; setting vtable 0x00db3a94 slot+0 = 0x004031f0 ✓; ensure bucket arg dword [0x00f4d614] = 401 ✓. Port-side reuse by diff: b4992d7→113e778 diff to setting_collection.rs contains ONLY additions (25 statics, FOURTH_BLOCK_SETTINGS, 25 initializer fns, 2 new tests, global test extended) plus 3 changed lines (header doc 75→100 settings, initializer array 75→100, count assert 75→100). Ensure/Register/Remove machinery, shared `initialize_setting` helper and exit-cleanup byte-unchanged — the four shared seams carry over unchanged.
- Destructor 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → collection vtable +8 (Remove) → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi+8 name], 0x53` / jne skip. All 25 slice-4 names begin 'i' (0x69, 1 row) or 'f' (0x66, 24 rows) — first bytes read from .rdata this lane — so the 0x53-gate is binary-proven NEVER taken for these 25 rows. ✓
- Setting objects in .data (0x00f5e688 + 12·k, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison, port_match=True for 25/25).

## Specific re-verifications requested in the brief

- **Exe misspelling byte-for-byte**: 0x00ca1f50 name read from exe .rdata this lane = bytes `fAIEngergyLevelMult` ("Engergy", not "Energy"); port static carries exactly `"fAIEngergyLevelMult"` (bits 0x3f800000) and its test table asserts that spelling ✓. (Port's Rust identifier is AI_ENERGY_LEVEL_MULT — identifier only, not the setting name string.)
- **Single i32 row**: 0x00ca1c50 iChanceFleeDialog bits 0x00000019 = i32 **25** ✓ (port static 0x0000_0019, test asserts value_as_i32()==25). Other 24 rows f-prefixed with f32-sensible bits.
- **Negative / fractional f32 decoded from bits by this lane**: 0x00ca1dd0 fPickPocketTargetSkillMult 0xbf800000 = **−1.0** ✓; 0x00ca1e90 fPickPocketAmountMult 0xc0400000 = **−3.0** ✓ (port test asserts −3.0); 0x00ca2550 fLockLevelMult 0xbf800000 = **−1.0** ✓ (test asserts −1.0); 0x00ca2190 fPickNumMult 0x3dcccccd = f32 0.10000000149011612, i.e. nearest f32 to **0.1** ✓ (port static 0x3dcc_cccd, test asserts value_as_f32()==0.1).
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over the whole b4992d7→113e778 diff and over setting_collection.rs as a whole: **ZERO**. Only lib.rs change is adding `FOURTH_BLOCK_SETTINGS` to the pub-use list (1 line).
- **Exclusions**: next initializer 0x00ca25b0 read this lane (object 0x00f5e7b4, name fLockPickQualityBase, bits 0x3f800000) — VA 0x00ca25b0 and that name appear NOWHERE in the new code ✓; module contains exactly 100 statics / 100 initializer fns, FOURTH_BLOCK_SETTINGS holds exactly the 25 slice-4 statics in address order, and the 25 new initializer fns carry VA doc comments 0x00ca1c50–0x00ca2550 in address order ✓. 0x00ca74f0 body re-read this lane = `mov ecx,0x01073230; jmp 0x008a8440` forwarding thunk (現代化層), untouched ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in FOURTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca1c50 | 0x00f5e688 | iChanceFleeDialog | 0x00000019 (i32 25) | match | PASS |
| 0x00ca1cb0 | 0x00f5e694 | fPickPocketActorSkillBase | 0x00000000 (0.0) | match | PASS |
| 0x00ca1d10 | 0x00f5e6a0 | fPickPocketActorSkillMult | 0x3f800000 (1.0) | match | PASS |
| 0x00ca1d70 | 0x00f5e6ac | fPickPocketTargetSkillBase | 0x00000000 (0.0) | match | PASS |
| 0x00ca1dd0 | 0x00f5e6b8 | fPickPocketTargetSkillMult | 0xbf800000 (−1.0) | match | PASS |
| 0x00ca1e30 | 0x00f5e6c4 | fPickPocketAmountBase | 0x00000000 (0.0) | match | PASS |
| 0x00ca1e90 | 0x00f5e6d0 | fPickPocketAmountMult | 0xc0400000 (−3.0) | match | PASS |
| 0x00ca1ef0 | 0x00f5e6dc | fAIEnergyLevelBase | 0x00000000 (0.0) | match | PASS |
| 0x00ca1f50 | 0x00f5e6e8 | fAIEngergyLevelMult | 0x3f800000 (1.0) | match | PASS |
| 0x00ca1fb0 | 0x00f5e6f4 | fAIMaxWanderTime | 0x42c80000 (100.0) | match | PASS |
| 0x00ca2010 | 0x00f5e700 | fAIIdleWaitTime | 0x3f800000 (1.0) | match | PASS |
| 0x00ca2070 | 0x00f5e70c | fPickPocketMinChance | 0x40a00000 (5.0) | match | PASS |
| 0x00ca20d0 | 0x00f5e718 | fPickPocketMaxChance | 0x42960000 (75.0) | match | PASS |
| 0x00ca2130 | 0x00f5e724 | fPickNumBase | 0x3f800000 (1.0) | match | PASS |
| 0x00ca2190 | 0x00f5e730 | fPickNumMult | 0x3dcccccd (0.1) | match | PASS |
| 0x00ca21f0 | 0x00f5e73c | fPickSpring1 | 0x40a00000 (5.0) | match | PASS |
| 0x00ca2250 | 0x00f5e748 | fPickSpring2 | 0x40800000 (4.0) | match | PASS |
| 0x00ca22b0 | 0x00f5e754 | fPickSpring3 | 0x40400000 (3.0) | match | PASS |
| 0x00ca2310 | 0x00f5e760 | fPickSpring4 | 0x40000000 (2.0) | match | PASS |
| 0x00ca2370 | 0x00f5e76c | fPickSpring5 | 0x3f800000 (1.0) | match | PASS |
| 0x00ca23d0 | 0x00f5e778 | fPickLevelBase | 0x00000000 (0.0) | match | PASS |
| 0x00ca2430 | 0x00f5e784 | fPickLevelMult | 0x00000000 (0.0) | match | PASS |
| 0x00ca2490 | 0x00f5e790 | fLockSkillMult | 0x3f800000 (1.0) | match | PASS |
| 0x00ca24f0 | 0x00f5e79c | fLockLevelBase | 0x00000000 (0.0) | match | PASS |
| 0x00ca2550 | 0x00f5e7a8 | fLockLevelMult | 0xbf800000 (−1.0) | match | PASS |

## Result

- **Flip-ready: 25 / 25** (all PASS, under the same four shared disclosed seams settled in slice 1 — verified reused unchanged by diff, none re-litigated).
- NOT-PASS rows: none.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~07:35 JST.
