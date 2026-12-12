# S2-RA-F3BLK-CA-12 status — independent re-audit, f3blk_00ca0000 twelfth slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run by this lane; ledger NOT flipped by this lane.
- Target: commit 81238ee50cb93005709349b121558bf6726da867 on port/s2-w05 (stacked on 5094afb, CA-11).
- Code obtained independently: PC HEAD verified = 81238ee50cb93005709349b121558bf6726da867, tree clean; PC `git archive` of 81238ee → single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-12/ra_ca12_81238ee.tar, SHA-256 **0f98e94e00b9409a3bcb601899e8df0752adfea76970e8f2767691a2b7564eac** verified on VM after transfer (matches PC Get-FileHash; size 10,229,760 bytes matches PC). Extracted to step2-scratch-ra-ca-12/tree2/ (GNU tar reported an EOF warning on this git-archive tar; Python tarfile read all 440 members cleanly and the two key files are byte-identical between both extraction methods — extraction used the complete tarfile tree). The implementation lane's own copies were NOT used.
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output: step2-scratch-ra-ca-12/audit.py / audit_out.txt (exe), port_compare.py / port_compare.txt (port), local_diff.txt + diff_sc.txt (tree-to-tree diff vs the RA-CA-11 lane's independently obtained 5094afb archive).

## Own exe evidence (this lane)

- All 25 initializers (0x00ca6750 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 (normalized signature equal for all 25) — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). **Object VA and thunk VA were parsed from each initializer's own pushes** (push immediately before `call edx` / before `call 0x00c00d1f`), never stride-assumed.
- atexit thunks (VA read from each initializer, 0x00d8bc90 + 0x10·k, 25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — thunk object matches the row's initializer push in every case; thunk chain itself is unbroken.
- Setting objects in .data (address = the initializer-pushed VA, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison, ALL_MATCH=True for 25/25). Port totals: exactly 300 statics and 300 `initialize_setting_*` fns parsed; TWELFTH_BLOCK_SETTINGS holds exactly the 25 slice-12 statics in address order; the 25 new initializer fns carry VA doc comments 0x00ca6750–0x00ca7050 in address order, each body = `initialize_setting(&<its static>)`, targets == array order.

## Stride check — NO new interruption in this slice (verified per-row, not assumed)

- CA-11 proved a stride interruption exists earlier in the array (at 0x00f5ef58). For THESE 25 rows every object VA was read from its own initializer push AND its thunk: the resulting object deltas are 0xc for all 24 consecutive pairs (0x00f5f028 → 0x00f5f148), and thunk deltas are 0x10 throughout. The regularity is a *measured result* of the per-row reads, not an assumption — each of the 25 objects independently starts with vtable 0x00db3a94 at its push-read address. The implementation lane's per-row object VAs are correct in every row.

## Diff scope — additive twelfth block only

Tree-to-tree diff of this lane's two independently obtained archives (5094afb → 81238ee), corroborated by PC `git diff --stat` (2 files, 288 insertions / 5 deletions): setting_collection.rs local diff = 287 added / 4 deleted; lib.rs = 1 added / 1 deleted. Deleted lines are ONLY: lib.rs pub-use line (replaced, adding TWELFTH_BLOCK_SETTINGS), header doc 275→300 settings / 11→12 blocks (2 lines), initializer array `[fn(); 275]`→`[300]`, registered-count assert 275→300. Added hunks are only: the 25 statics, TWELFTH_BLOCK_SETTINGS array, the 25 initializer fns, 2 new tests, and the aggregate-test extension. Ensure/Register/Remove machinery, the shared `initialize_setting` helper, exit-cleanup registry and header machinery are byte-unchanged — seams carry over as settled in slices 1–11, re-judged below for these 25 rows. Header counts 275→300 / 11→12 blocks confirmed in the new file.

## Standing seams — re-judged for THESE 25 rows

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data at their initializer-pushed addresses this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every one of the 25 initializers calls ensure first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. The exe's TLS heap-context inside ensure/allocation is part of the shared machinery, unchanged by this slice's diff; the port's Mutex-guarded singleton models the game-visible result identically for these rows. Seam stands as settled. ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own (push-read) object; port machinery unchanged by the diff. ✓
4. **atexit → LIFO registry** — each of the 25 initializers registers exactly its own thunk via `call 0x00c00d1f`; the port's SETTING_EXIT_CLEANUPS registry runs cleanups in reverse registration order, machinery unchanged by the diff. The 25 new rows enter the registry in address order like the exe's initializer order. Seam stands as settled. ✓
5. **Alloc-failure expect** — shared machinery, unchanged by the diff; all 25 new initializer fns call ensure (via the shared helper) before access, exactly as the exe calls 0x00403080 before dereferencing [0x010701a8], so the expect is unreachable-by-construction for these rows in the same way the exe's null-deref is. Seam stands as settled. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 for **all 25 rows** (verified individually from each row's name pointer, not assumed from the brief). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **Negative-float row decoded by this lane**: fAVDMeleeDamageStrengthOffset (0x00ca6a50) bits 0xc0c00000 = **−6.0** ✓ — matches port bits exactly.
- **Zero rows decoded by this lane**: fAVDCritLuckBase (0x00ca6990), fAVDSkillBigGunsBase (0x00ca6bd0), fAVDSkillEnergyWeaponsBase (0x00ca6c30) — bits 0x00000000 = **0.0** in all three ✓ — match port bits exactly (exact zero, not a denormal/negative-zero reading).
- **Remaining f32 rows decoded from bits by this lane**: 100.0 / 1.0 / 1.0 / 1.0 / 2.0 / 2.0 / 1.0 / 1.0 / 0.5 / 3.0 / 3.0 / 3.0 / 4.0 / 12.0 / 3.0 / 4.0 / 7.0 / 4.0 / 4.0 / 15.0 / 2.0 — all match port bits exactly (programmatic). No i-prefixed rows in this slice (25/25 f-prefixed, confirmed from .rdata bytes). ✓
- **Canon spelling**: the HealRate series in this range starts at Endurance**6**Bonus (no 1–5 rows here) and "fAVDSkillBigGunsBase" / "fAVDSkillEnergyWeaponsBase" spellings are preserved verbatim in the port, NOT normalized. ✓
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files: **ZERO**; over the whole port setting_collection.rs: **ZERO**. (lib.rs carries 26 such identifiers in its pre-existing module-header comments — identical count and lines in the 5094afb base; none are in this slice's added lines.)
- **Exclusions**: next row 0x00ca70b0 read this lane (initializer pushes object 0x00f5f154, thunk 0x00d8be20, bits 0x41200000 = 10.0, name fAVDTagSkillBonus) — that VA and that name appear NOWHERE in the new code ✓; 0x00ca74f0 body re-read = `mov ecx,0x01073230; jmp 0x008a8440` forwarding thunk (現代化層), absent from the port code, untouched ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object at the initializer-pushed VA in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in TWELFTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00ca6750 | 0x00f5f028 | fAVDDefaultBodyPartCondition | 0x42c80000 (100.0) | match | PASS |
| 0x00ca67b0 | 0x00f5f034 | fAVDHealRateEndurance6Bonus | 0x3f800000 (1.0) | match | PASS |
| 0x00ca6810 | 0x00f5f040 | fAVDHealRateEndurance7Bonus | 0x3f800000 (1.0) | match | PASS |
| 0x00ca6870 | 0x00f5f04c | fAVDHealRateEndurance8Bonus | 0x3f800000 (1.0) | match | PASS |
| 0x00ca68d0 | 0x00f5f058 | fAVDHealRateEndurance9Bonus | 0x40000000 (2.0) | match | PASS |
| 0x00ca6930 | 0x00f5f064 | fAVDHealRateEndurance10Bonus | 0x40000000 (2.0) | match | PASS |
| 0x00ca6990 | 0x00f5f070 | fAVDCritLuckBase | 0x00000000 (0.0) | match | PASS |
| 0x00ca69f0 | 0x00f5f07c | fAVDCritLuckMult | 0x3f800000 (1.0) | match | PASS |
| 0x00ca6a50 | 0x00f5f088 | fAVDMeleeDamageStrengthOffset | 0xc0c00000 (−6.0) | match | PASS |
| 0x00ca6ab0 | 0x00f5f094 | fAVDMeleeDamageStrengthMult | 0x3f800000 (1.0) | match | PASS |
| 0x00ca6b10 | 0x00f5f0a0 | fAVDSkillLuckBonusMult | 0x3f000000 (0.5) | match | PASS |
| 0x00ca6b70 | 0x00f5f0ac | fAVDSkillBarterBase | 0x40400000 (3.0) | match | PASS |
| 0x00ca6bd0 | 0x00f5f0b8 | fAVDSkillBigGunsBase | 0x00000000 (0.0) | match | PASS |
| 0x00ca6c30 | 0x00f5f0c4 | fAVDSkillEnergyWeaponsBase | 0x00000000 (0.0) | match | PASS |
| 0x00ca6c90 | 0x00f5f0d0 | fAVDSkillExplosivesBase | 0x40400000 (3.0) | match | PASS |
| 0x00ca6cf0 | 0x00f5f0dc | fAVDSkillLockpickBase | 0x40400000 (3.0) | match | PASS |
| 0x00ca6d50 | 0x00f5f0e8 | fAVDSkillMedicineBase | 0x40800000 (4.0) | match | PASS |
| 0x00ca6db0 | 0x00f5f0f4 | fAVDSkillMeleeWeaponsBase | 0x41400000 (12.0) | match | PASS |
| 0x00ca6e10 | 0x00f5f100 | fAVDSkillRepairBase | 0x40400000 (3.0) | match | PASS |
| 0x00ca6e70 | 0x00f5f10c | fAVDSkillScienceBase | 0x40800000 (4.0) | match | PASS |
| 0x00ca6ed0 | 0x00f5f118 | fAVDSkillSmallGunsBase | 0x40e00000 (7.0) | match | PASS |
| 0x00ca6f30 | 0x00f5f124 | fAVDSkillSneakBase | 0x40800000 (4.0) | match | PASS |
| 0x00ca6f90 | 0x00f5f130 | fAVDSkillSpeechBase | 0x40800000 (4.0) | match | PASS |
| 0x00ca6ff0 | 0x00f5f13c | fAVDSkillUnarmedBase | 0x41700000 (15.0) | match | PASS |
| 0x00ca7050 | 0x00f5f148 | fAVDSkillPrimaryBonusMult | 0x40000000 (2.0) | match | PASS |

## Result

- **Flip-ready: 25 / 25** — VAs 0x00ca6750, 0x00ca67b0, 0x00ca6810, 0x00ca6870, 0x00ca68d0, 0x00ca6930, 0x00ca6990, 0x00ca69f0, 0x00ca6a50, 0x00ca6ab0, 0x00ca6b10, 0x00ca6b70, 0x00ca6bd0, 0x00ca6c30, 0x00ca6c90, 0x00ca6cf0, 0x00ca6d50, 0x00ca6db0, 0x00ca6e10, 0x00ca6e70, 0x00ca6ed0, 0x00ca6f30, 0x00ca6f90, 0x00ca6ff0, 0x00ca7050 (all PASS, under the same shared disclosed seams settled in slices 1–11 — verified reused unchanged by diff, re-judged above for these rows, none re-litigated).
- NOT-PASS rows: none.
- No stride interruption in this slice: every object VA was read from its initializer push / thunk individually; the measured deltas happen to be uniformly 0xc here, and the implementation's addresses are all correct.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~08:5x JST.
