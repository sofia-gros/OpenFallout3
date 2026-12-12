# S2-RA-F3BLK-CA-10 status — independent re-audit, f3blk_00ca0000 tenth slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run by this lane; ledger NOT flipped by this lane.
- Target: commit 7959db21f153b07481996deece8d01f2f1eb4dac on port/s2-w05 (stacked on eac3d59, CA-9; lineage a47733a CA-8 → eac3d59 → 7959db2).
- Code obtained independently: PC HEAD verified = 7959db21f153b07481996deece8d01f2f1eb4dac, tree clean; PC `git archive` of 7959db2 → single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-10/ra_ca10_7959db2.tar, SHA-256 **b001f6f8de08339937a8192309d4b23c281e3a2cc81e84a83bc2166335a2bc59** verified on VM after transfer (matches PC Get-FileHash and the implementation lane's recorded hash). Extracted to step2-scratch-ra-ca-10/tree/. The implementation lane's own copies were NOT used.
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output: step2-scratch-ra-ca-10/audit.py / audit_out.txt (exe), port_compare.py / port_compare.txt (port), diff_ca9_ca10_utf8.txt + diff_ca8_ca10_utf8.txt (PC git diffs eac3d59→7959db2 and a47733a→7959db2; PC-side PowerShell redirect arrived UTF-16LE, converted on VM).

## Own exe evidence (this lane)

- All 25 initializers (0x00ca5490 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 (normalized signature equal for all 25) — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). Full disassembly recorded for 0x00ca5490, 0x00ca5c10, 0x00ca5d90.
- atexit thunks 0x00d8b970 + 0x10·k (25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — object matches the row's initializer push in every case.
- Setting objects in .data (0x00f5ed90 + 12·k, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison of both exe-vs-expected and port-vs-expected, ALL_MATCH=True for 25/25). Port totals: exactly 250 statics and 250 `initialize_setting_*` fns parsed; TENTH_BLOCK_SETTINGS holds exactly the 25 slice-10 statics in address order; the 25 new initializer fns carry VA doc comments 0x00ca5490–0x00ca5d90 in address order, each body = `initialize_setting(&<its static>)`.
- Ledger traces (audit/chunks/ledger-S026.tsv, spot-read this lane for 0x00ca5490 / 0x00ca5c10 / 0x00ca5d90): objects DAT_00f5ed90 / DAT_00f5ee80 / DAT_00f5eeb0 and thunks FUN_00d8b970 / FUN_00d8bab0 / FUN_00d8baf0 match the exe exactly; all 25 ledger verdicts are 関数がない未実装 (pre-implementation state). (The 0x00ca5d90 ledger row's BASEDTOR wording differs from its siblings, but the exe thunk at 0x00d8baf0 disassembles directly to `mov ecx,0x00f5eeb0; jmp 0x00403170` this lane — the binary arbitrates.)

## Diff scope — additive tenth block only

PC `git diff eac3d59 7959db2` (this lane): 2 files, 286 insertions / 5 deletions. Deleted lines are ONLY: lib.rs pub-use line (replaced, adding TENTH_BLOCK_SETTINGS), header doc 225→250 settings / 9→10 blocks, initializer array `[fn(); 225]`→`[250]`, registered-count assert 225→250. Added hunks are only: the 25 statics, TENTH_BLOCK_SETTINGS array, the 25 initializer fns, 2 new tests, and the aggregate-test extension. The a47733a→7959db2 diff (571 ins / 5 del) is exactly the CA-9 + CA-10 additive blocks composed — its deleted lines are the same header/lib/array/count lines at their 200-era values. Ensure/Register/Remove machinery, the shared `initialize_setting` helper, exit-cleanup registry and header machinery are byte-unchanged — seams carry over as settled in slices 1–9, re-judged below for these 25 rows.

## Standing seams — re-judged for THESE 25 rows

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every one of the 25 initializers calls ensure first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. The exe's TLS heap-context inside ensure/allocation is part of the shared machinery, unchanged by this slice's diff; the port's Mutex-guarded singleton models the game-visible result identically for these rows. Seam stands as settled. ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own object pushed; port machinery unchanged by the diff. ✓
4. **atexit → LIFO registry** — each of the 25 initializers registers exactly its own thunk via `call 0x00c00d1f`; the port's SETTING_EXIT_CLEANUPS registry runs cleanups in reverse registration order (`.iter().rev()`), machinery unchanged by the diff. The 25 new rows enter the registry in address order like the exe's initializer order. Seam stands as settled. ✓
5. **Alloc-failure expect** — `with_setting_collection`'s `.expect("setting collection must exist after ensure")` is shared machinery, unchanged by the diff; all 25 new initializer fns call ensure (via the shared helper) before access, exactly as the exe calls 0x00403080 before dereferencing [0x010701a8], so the expect is unreachable-by-construction for these rows in the same way the exe's null-deref is. Seam stands as settled. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 (24 rows) and 'i' = 0x69 (1 row, iSkillPointsTagSkillMult). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **i32 row decoded by this lane**: 0x00ca5c10 iSkillPointsTagSkillMult = **1** ✓ (the slice's only i-prefixed row; port bits 0x00000001 identical).
- **Negative-float rows decoded by this lane**: fSandboxEnergyMultFurniture 0xbdcccccd = −0.1 ✓; fSandboxEnergyMultEating 0xbd4ccccd = −0.05 ✓; fKarmaModMurderingNonEvilNPC 0xc2c80000 = −100.0 ✓; fKarmaModMurderingNonEvilCreature 0xc1c80000 = −25.0 ✓; fKarmaModStealing 0xc0a00000 = −5.0 ✓ — all match port bits exactly (programmatic).
- **Remaining f32 rows decoded from bits by this lane**: 6.0 / 9.0 / 11.0 / 14.0 / 17.0 / 20.0 / 0.5 / 2.0 / 10.0 / 2.0 / 1.0 / 0.75 / 0.5 / 0.05 / 0.05 / 0.2 / 0.25 / 10.0 / 1.0 — all match port bits exactly (programmatic). ✓
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files (and the whole port file): **ZERO**.
- **Exclusions**: next row 0x00ca5df0 read this lane (object 0x00f5eebc, name iKarmaMin, bits 0xfffffc18 = i32 −1000, thunk 0x00d8bb00 = `mov ecx,0x00f5eebc; jmp 0x00403170`) — that VA and name appear NOWHERE in the new code ✓; 0x00ca74f0 body re-read = `mov ecx,0x01073230; jmp 0x008a8440` forwarding thunk (現代化層), absent from the port code, untouched ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in TENTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca5490 | 0x00f5ed90 | fSandboxBreakfastMin | 0x40c00000 (6.0) | match | PASS |
| 0x00ca54f0 | 0x00f5ed9c | fSandboxBreakfastMax | 0x41100000 (9.0) | match | PASS |
| 0x00ca5550 | 0x00f5eda8 | fSandboxLunchMin | 0x41300000 (11.0) | match | PASS |
| 0x00ca55b0 | 0x00f5edb4 | fSandboxLunchMax | 0x41600000 (14.0) | match | PASS |
| 0x00ca5610 | 0x00f5edc0 | fSandboxDinnerMin | 0x41880000 (17.0) | match | PASS |
| 0x00ca5670 | 0x00f5edcc | fSandboxDinnerMax | 0x41a00000 (20.0) | match | PASS |
| 0x00ca56d0 | 0x00f5edd8 | fSandboxMealDurationMin | 0x3f000000 (0.5) | match | PASS |
| 0x00ca5730 | 0x00f5ede4 | fSandboxMealDurationMax | 0x40000000 (2.0) | match | PASS |
| 0x00ca5790 | 0x00f5edf0 | fSandboxDurationBase | 0x41200000 (10.0) | match | PASS |
| 0x00ca57f0 | 0x00f5edfc | fSandboxDurationMultFurniture | 0x40000000 (2.0) | match | PASS |
| 0x00ca5850 | 0x00f5ee08 | fSandboxDurationMultIdleMarker | 0x3f800000 (1.0) | match | PASS |
| 0x00ca58b0 | 0x00f5ee14 | fSandboxDurationMultEating | 0x3f400000 (0.75) | match | PASS |
| 0x00ca5910 | 0x00f5ee20 | fSandboxDurationMultWandering | 0x3f000000 (0.5) | match | PASS |
| 0x00ca5970 | 0x00f5ee2c | fSandboxEnergyMult | 0x3d4ccccd (0.05) | match | PASS |
| 0x00ca59d0 | 0x00f5ee38 | fSandboxEnergyMultFurniture | 0xbdcccccd (−0.1) | match | PASS |
| 0x00ca5a30 | 0x00f5ee44 | fSandboxEnergyMultIdleMarker | 0x3d4ccccd (0.05) | match | PASS |
| 0x00ca5a90 | 0x00f5ee50 | fSandboxEnergyMultEating | 0xbd4ccccd (−0.05) | match | PASS |
| 0x00ca5af0 | 0x00f5ee5c | fSandboxEnergyMultWandering | 0x3e4ccccd (0.2) | match | PASS |
| 0x00ca5b50 | 0x00f5ee68 | fSandboxDurationRangeMult | 0x3e800000 (0.25) | match | PASS |
| 0x00ca5bb0 | 0x00f5ee74 | fRadiationResistanceAvoidLevel | 0x41200000 (10.0) | match | PASS |
| 0x00ca5c10 | 0x00f5ee80 | iSkillPointsTagSkillMult | 0x00000001 (i32 1) | match | PASS |
| 0x00ca5c70 | 0x00f5ee8c | fKarmaModKillingEvilActor | 0x3f800000 (1.0) | match | PASS |
| 0x00ca5cd0 | 0x00f5ee98 | fKarmaModMurderingNonEvilNPC | 0xc2c80000 (−100.0) | match | PASS |
| 0x00ca5d30 | 0x00f5eea4 | fKarmaModMurderingNonEvilCreature | 0xc1c80000 (−25.0) | match | PASS |
| 0x00ca5d90 | 0x00f5eeb0 | fKarmaModStealing | 0xc0a00000 (−5.0) | match | PASS |

## Result

- **Flip-ready: 25 / 25** — VAs 0x00ca5490, 0x00ca54f0, 0x00ca5550, 0x00ca55b0, 0x00ca5610, 0x00ca5670, 0x00ca56d0, 0x00ca5730, 0x00ca5790, 0x00ca57f0, 0x00ca5850, 0x00ca58b0, 0x00ca5910, 0x00ca5970, 0x00ca59d0, 0x00ca5a30, 0x00ca5a90, 0x00ca5af0, 0x00ca5b50, 0x00ca5bb0, 0x00ca5c10, 0x00ca5c70, 0x00ca5cd0, 0x00ca5d30, 0x00ca5d90 (all PASS, under the same shared disclosed seams settled in slices 1–9 — verified reused unchanged by diff, re-judged above for these rows, none re-litigated).
- NOT-PASS rows: none.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~08:3x JST.
