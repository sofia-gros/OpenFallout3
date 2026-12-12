# S2-RA-F3BLK-CA-9 status — independent re-audit, f3blk_00ca0000 ninth slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run by this lane; ledger NOT flipped by this lane.
- Target: commit eac3d599a3fe6dbec252a0f074c951748f942782 on port/s2-w05 (stacked on a47733a, CA-8).
- Code obtained independently: PC HEAD verified = eac3d599a3fe6dbec252a0f074c951748f942782, tree clean; PC `git archive` of eac3d59 → single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-9/ra_ca9_eac3d59.tar, SHA-256 **16cce84611215e33511b0afea6e4f40cc71677a4cb8855ce7e74a874b82b3cb5** verified on VM after transfer (matches PC Get-FileHash and the implementation lane's recorded hash). Extracted to step2-scratch-ra-ca-9/tree/. The implementation lane's own copies were NOT used.
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output: step2-scratch-ra-ca-9/audit.py / audit_out.txt (exe), port_compare.py / port_compare.txt (port), diff_ca8_ca9.txt (PC git diff a47733a→eac3d59).

## Own exe evidence (this lane)

- All 25 initializers (0x00ca4b30 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 (normalized signature equal for all 25) — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). Full disassembly recorded for 0x00ca4b30, 0x00ca5010, 0x00ca5430.
- atexit thunks 0x00d8b7e0 + 0x10·k (25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — object matches the row's initializer push in every case.
- Setting objects in .data (0x00f5ec64 + 12·k, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison of both exe-vs-expected and port-vs-expected, ALL_MATCH=True for 25/25). Port totals: exactly 225 statics and 225 `initialize_setting_*` fns parsed; NINTH_BLOCK_SETTINGS holds exactly the 25 slice-9 statics in address order; the 25 new initializer fns carry VA doc comments 0x00ca4b30–0x00ca5430 in address order, each body = `initialize_setting(&<its static>)`.
- Ledger traces (audit/chunks/ledger-S026.tsv, spot-read this lane for 0x00ca4b30 / 0x00ca50d0 / 0x00ca5430): objects DAT_00f5ec64 / DAT_00f5ed18 / DAT_00f5ed84 and thunks FUN_00d8b7e0 / FUN_00d8b8d0 / FUN_00d8b960 match the exe exactly; all 25 ledger verdicts are 関数がない未実装 (pre-implementation state).

## Spelling rows — explicit verdicts (name bytes read from .rdata this lane)

- **0x00ca4d70 iDispKaramMax** (nameptr 0x00de9724): exe bytes spell "Karam", not "Karma". Port reproduces it exactly (static DISP_KARAM_MAX, bits 0x00000014). **PASS.**
- **0x00ca50d0 fAmbushOverRideRadiusforPlayerDetection** (nameptr 0x00de97d8): exe bytes have capital R in "OverRide" and lowercase "for". Port reproduces it exactly (bits 0x447a0000). **PASS.**

## Diff scope — additive block only

PC `git diff a47733a eac3d59` (this lane): 2 files, 290 insertions / 5 deletions. Deleted lines are ONLY: lib.rs pub-use line (replaced, adding NINTH_BLOCK_SETTINGS), header doc 200→225 settings / 8→9 blocks, initializer array `[fn(); 200]`→`[225]`, registered-count assert 200→225. Added hunks are only: the 25 statics, NINTH_BLOCK_SETTINGS array, the 25 initializer fns, 2 new tests, and the aggregate-test extension. Ensure/Register/Remove machinery, the shared `initialize_setting` helper, exit-cleanup registry and header machinery are byte-unchanged — seams carry over as settled in slices 1–8, re-judged below for these 25 rows.

## Standing seams — re-judged for THESE 25 rows

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every one of the 25 initializers calls ensure first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. The exe's TLS heap-context inside ensure/allocation is part of the shared machinery, unchanged by this slice's diff; the port's Mutex-guarded singleton models the game-visible result identically for these rows. Seam stands as settled. ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own object pushed; port machinery unchanged by the diff. ✓
4. **atexit → LIFO registry** — each of the 25 initializers registers exactly its own thunk via `call 0x00c00d1f`; the port's SETTING_EXIT_CLEANUPS registry runs cleanups in reverse registration order (`.iter().rev()`), machinery unchanged by the diff. The 25 new rows enter the registry in address order like the exe's initializer order. Seam stands as settled. ✓
5. **Alloc-failure expect** — `with_setting_collection`'s `.expect("setting collection must exist after ensure")` is shared machinery, unchanged by the diff; all 25 new initializer fns call ensure (via the shared helper) before access, exactly as the exe calls 0x00403080 before dereferencing [0x010701a8], so the expect is unreachable-by-construction for these rows in the same way the exe's null-deref is. Seam stands as settled. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 (16 rows) and 'i' = 0x69 (9 rows). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **i32 rows decoded by this lane**: 0x00ca4c50 = **20** ✓; 0x00ca4d70 = **20** ✓; 0x00ca4dd0 / 0x00ca4e30 / 0x00ca4e90 = **2** ✓; 0x00ca4fb0 = **3** ✓; 0x00ca51f0 = **30** ✓; 0x00ca5250 = **3** ✓; 0x00ca52b0 = **6** ✓ (9 i-prefixed rows, port bits identical).
- **f32 rows decoded from bits by this lane**: 20.0 / 2000.0 / 5000.0 / 3000.0 / 3.0 / 5.0 / 20.0 / 400.0 / 0.25 / 1000.0 / 6000.0 / 384.0 / 19.0 / 1.0 / 6.0 / 10.0 — all match port bits exactly (programmatic). ✓
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files (and the whole port file): **ZERO**.
- **Exclusions**: next row 0x00ca5490 read this lane (object 0x00f5ed90, name fSandboxBreakfastMin, bits 0x40c00000) — that VA and name appear NOWHERE in the new code ✓; 0x00ca74f0 body re-read = `mov ecx,0x01073230; jmp 0x008a8440` forwarding thunk (現代化層), absent from the port code, untouched ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in NINTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca4b30 | 0x00f5ec64 | fCheckDeadBodyTimer | 0x41a00000 (20.0) | match | PASS |
| 0x00ca4b90 | 0x00f5ec70 | fAIIdleAnimationDistance | 0x44fa0000 (2000.0) | match | PASS |
| 0x00ca4bf0 | 0x00f5ec7c | fAIUseWeaponDistance | 0x459c4000 (5000.0) | match | PASS |
| 0x00ca4c50 | 0x00f5ec88 | iAINumberActorsComplexScene | 0x00000014 (i32 20) | match | PASS |
| 0x00ca4cb0 | 0x00f5ec94 | fShaderShadowUpdateDistance | 0x453b8000 (3000.0) | match | PASS |
| 0x00ca4d10 | 0x00f5eca0 | fSortActorDistanceListTimer | 0x40400000 (3.0) | match | PASS |
| 0x00ca4d70 | 0x00f5ecac | iDispKaramMax (exe misspelling) | 0x00000014 (i32 20) | match | PASS |
| 0x00ca4dd0 | 0x00f5ecb8 | iStealWarnings | 0x00000002 (i32 2) | match | PASS |
| 0x00ca4e30 | 0x00f5ecc4 | iPickPocketWarnings | 0x00000002 (i32 2) | match | PASS |
| 0x00ca4e90 | 0x00f5ecd0 | iGuardWarnings | 0x00000002 (i32 2) | match | PASS |
| 0x00ca4ef0 | 0x00f5ecdc | fWarningTimer | 0x40a00000 (5.0) | match | PASS |
| 0x00ca4f50 | 0x00f5ece8 | fTakeBackTimerSetting | 0x41a00000 (20.0) | match | PASS |
| 0x00ca4fb0 | 0x00f5ecf4 | iCoolDownTimerSetting | 0x00000003 (i32 3) | match | PASS |
| 0x00ca5010 | 0x00f5ed00 | fPerceptionMult | 0x43c80000 (400.0) | match | PASS |
| 0x00ca5070 | 0x00f5ed0c | fGuardPackageAttackRadiusMult | 0x3e800000 (0.25) | match | PASS |
| 0x00ca50d0 | 0x00f5ed18 | fAmbushOverRideRadiusforPlayerDetection (exe spelling) | 0x447a0000 (1000.0) | match | PASS |
| 0x00ca5130 | 0x00f5ed24 | fSandBoxSearchRadius | 0x45bb8000 (6000.0) | match | PASS |
| 0x00ca5190 | 0x00f5ed30 | fSandBoxExtraDialogueRange | 0x43c00000 (384.0) | match | PASS |
| 0x00ca51f0 | 0x00f5ed3c | iSandBoxPreventRepeatedActionTime | 0x0000001e (i32 30) | match | PASS |
| 0x00ca5250 | 0x00f5ed48 | iMinSandboxRescanSeconds | 0x00000003 (i32 3) | match | PASS |
| 0x00ca52b0 | 0x00f5ed54 | iMaxSandboxRescanSeconds | 0x00000006 (i32 6) | match | PASS |
| 0x00ca5310 | 0x00f5ed60 | fSandboxSleepStartMin | 0x41980000 (19.0) | match | PASS |
| 0x00ca5370 | 0x00f5ed6c | fSandboxSleepStartMax | 0x3f800000 (1.0) | match | PASS |
| 0x00ca53d0 | 0x00f5ed78 | fSandboxSleepDurationMin | 0x40c00000 (6.0) | match | PASS |
| 0x00ca5430 | 0x00f5ed84 | fSandboxSleepDurationMax | 0x41200000 (10.0) | match | PASS |

## Result

- **Flip-ready: 25 / 25** — VAs 0x00ca4b30, 0x00ca4b90, 0x00ca4bf0, 0x00ca4c50, 0x00ca4cb0, 0x00ca4d10, 0x00ca4d70, 0x00ca4dd0, 0x00ca4e30, 0x00ca4e90, 0x00ca4ef0, 0x00ca4f50, 0x00ca4fb0, 0x00ca5010, 0x00ca5070, 0x00ca50d0, 0x00ca5130, 0x00ca5190, 0x00ca51f0, 0x00ca5250, 0x00ca52b0, 0x00ca5310, 0x00ca5370, 0x00ca53d0, 0x00ca5430 (all PASS, under the same shared disclosed seams settled in slices 1–8 — verified reused unchanged by diff, re-judged above for these rows, none re-litigated).
- NOT-PASS rows: none.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~08:1x JST.
