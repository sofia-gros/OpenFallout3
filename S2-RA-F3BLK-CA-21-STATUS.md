# S2-RA-F3BLK-CA-21 status — independent re-audit, f3blk_00ca0000 twenty-first slice (25 rows)

- Lane: VM-side only; NO PC builds/tests run by this lane; ledger NOT flipped by this lane.
- Target: commit dff295c5f55bf242f6ee63b67f6d76ebeecb3d8d on port/s2-w05 (stacked on 6751532, CA-20).
- Code obtained independently: PC HEAD verified = dff295c5f55bf242f6ee63b67f6d76ebeecb3d8d, tree clean; PC `git archive` of dff295c → single tar scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca-21/ra_ca21_dff295c.tar, SHA-256 **f8a255664950a42838c38161de19d0100386fca3b87575eb63cd59ca4e25683d** verified on VM after transfer (matches PC Get-FileHash; size 10,373,120 bytes matches PC). Base archive of 6751532 obtained the same way: SHA-256 0aefab791cc46f9fc62141e8a31fd31b78d7d41b86db0a60f81e53f7f4c9cd5f (matches PC AND the RA-CA-20 lane's independently recorded hash for its own 6751532 archive; size 10,362,880 bytes). Both size AND hash verified BEFORE extraction; the implementation lane's own copies were NOT used as the audit source.
- Archive quirk: extraction was completed by iterating members with `tarfile.next()` and writing each file from `extractfile()` reads (every member's full data read and length-checked): 440 members, 377/377 files for BOTH trees. All port comparisons were run on the CR-normalized archive text, and the full-tree diff was run on the extracted trees.
- Hash chain: after CR normalization, the extracted setting_collection.rs / lib.rs hash to 35dd3f78… / 66238945… — exactly the implementation record's recorded hashes; the base extractions hash to e0050a79… / b838ec9b… — exactly RA-CA-20's verified new-file hashes (chain continuity).
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief). Scripts/output: step2-scratch-ra-ca-21/audit.py / audit_out.txt (exe), port_compare.py / port_compare.txt (port), diff_setting_collection.rs.txt / diff_lib.rs.txt (normalized file diffs vs 6751532).

## Own exe evidence (this lane)

- All 25 initializers (0x00cabd60 + 0x60·k, k=0..24): identical 28-instruction shape for 25/25 (normalized signature equal for all 25) — SEH prologue; `call 0x00403080` (ensure); `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx` (Register via collection vtable +4); `push <thunk>; call 0x00c00d1f` (atexit). **Object VA and thunk VA were parsed from each initializer's own pushes** (object = the push immediately before `call edx`; thunk = the push immediately before `call 0x00c00d1f`), never stride-assumed.
- atexit thunks (VA read from each initializer, 0x00d8caa0 + 0x10·k, 25/25 verified this lane): `mov ecx, <object>; jmp 0x00403170` — thunk object matches the row's initializer push in every case; thunk deltas uniformly 0x10 (measured).
- Setting objects in .data (address = the initializer-pushed VA, 25/25 read this lane): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic comparison: every name present exactly once with matching bits, ALL True). Port totals: exactly 525 statics and 525 `initialize_setting_*` fns parsed; TWENTY_FIRST_BLOCK_SETTINGS holds exactly the 25 slice-21 statics in exe VA order (array order == exe order verified programmatically); the 25 new initializer fns carry VA doc comments 0x00cabd60–0x00cac660 in ascending file order, each body = `initialize_setting(&<its static>)` (port_compare.txt: VA order and per-row static name both match for 25/25).

## No-stride-interruption claim — CONFIRMED independently

- Object VAs were read from each initializer's own push AND its thunk for all 25 rows. Measured object deltas: **0xc for all 24 consecutive pairs** — objects run continuously 0x00f5fb94 → 0x00f5fcb4 with NO interruption in this slice. The frontier continues at 0x00f5fcc0 (next row, below).

## Diff scope vs 6751532 — additive twenty-first block only

File-to-file diff of this lane's two independently obtained archives, corroborated by (a) PC `git diff --stat 6751532 dff295c` = 2 files, 290 insertions / 5 deletions, and (b) full-tree `diff -rq` of the two extracted trees: ONLY setting_collection.rs and lib.rs differ in the whole tree. Normalized local diffs: setting_collection.rs = 289 added / 4 deleted; lib.rs = 1 added / 1 deleted (totals 290/5, matching PC). Deleted lines are ONLY: lib.rs pub-use line (replaced, adding TWENTY_FIRST_BLOCK_SETTINGS), header doc 500→525 settings / 20→21 blocks (2 lines), initializer array `[fn(); 500]`→`[525]`, registered-count assert 500→525. Added hunks are only: the 25 statics, TWENTY_FIRST_BLOCK_SETTINGS array, the 25 initializer fns, 2 new tests, and the aggregate-test extension. Ensure/Register/Remove machinery, the shared `initialize_setting` helper, exit-cleanup registry and header machinery are unchanged (no machinery lines appear in the diff) — seams carry over as settled in slices 1–20, re-judged below for these 25 rows. Header counts 500→525 / 20→21 blocks confirmed in the new file (Japanese header text: 「525 件の初期化関数 (25 件ずつ 21 ブロック)」).

## Standing seams — re-judged for THESE 25 rows

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data at their initializer-pushed addresses this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every one of the 25 initializers calls ensure first; bucket dword [0x00f4d614] = 401 re-read this lane; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. The exe's TLS heap-context inside ensure/allocation is part of the shared machinery, unchanged by this slice's diff; the port's Mutex-guarded singleton models the game-visible result identically for these rows. Seam stands as settled (S001 現代化層 shell). ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 initializers dispatch through `[eax+4]` on the singleton at [0x010701a8] with exactly their own (push-read) object; port machinery unchanged by the diff. ✓
4. **atexit → LIFO registry** — each of the 25 initializers registers exactly its own thunk via `call 0x00c00d1f`; the port's SETTING_EXIT_CLEANUPS registry runs cleanups in reverse registration order, machinery unchanged by the diff. The 25 new rows enter the registry in address order like the exe's initializer order. Seam stands as settled. ✓
5. **Alloc-failure expect** — shared machinery, unchanged by the diff; all 25 new initializer fns call ensure (via the shared helper) before access, exactly as the exe calls 0x00403080 before dereferencing [0x010701a8], so the expect is unreachable-by-construction for these rows in the same way the exe's null-deref is. Seam stands as settled. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled this lane: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **The 0x53-gate cleanup branch can NEVER be taken for any of these 25 names**: first bytes read from .rdata this lane are 'f' = 0x66 for ALL 25 rows (verified individually from each row's name pointer). None equals 0x53, so the cleanup call is binary-proven unreachable for all 25 rows. ✓

- **i32-vs-f32 per row, decoded by this lane**: ALL 25 rows are f-prefixed f32 — every name's first byte is 'f' (0x66) and every value decodes as the listed f32 from the exe .data bits; there is NO i-prefixed row in this slice. The lane's "all 25 are f32" claim is VERIFIED. Spot-anchored bits: fAIPowerAttackFatigueMult = **0xc1700000** (−15.0, negative value present and exact) and the two 0.0 rows fDamageGunWeapCondBase / fDamageMeleeWeapCondBase = **0x00000000**, all read from .data this lane and matched exactly in the port statics. The exe's own "Weap" spellings in fDamageGunWeapCondBase/Mult and fDamageMeleeWeapCondBase/Mult are preserved byte-exact in the port names (programmatic name comparison). f32 values decoded from bits for all 25 (all match port bits exactly, programmatic): 15.0 / −15.0 / 1.0 / 0.2 / 1.8 / 0.0 / 1.0 / 0.0 / 1.0 / 0.5 / 1.0 / 0.5 / 3.0 / 4.0 / 3.0 / 3.0 / 3.0 / 4.0 / 1024.0 / 3.0 / 10.0 / 10.0 / 15.0 / 90.0 / 3.0. ✓
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files: **ZERO**; over the whole port setting_collection.rs: **ZERO**.
- **Exclusions**: next row 0x00cac6c0 read this lane (initializer pushes object 0x00f5fcc0, thunk 0x00d8cc30 = `mov ecx,0x00f5fcc0; jmp 0x00403170`, vt 0x00db3a94, bits 0x3f800000 = 1.0, name fAutoAimMeleeChaseMult, same 28-instruction shape) — that VA and that name appear NOWHERE in the new code ✓.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object at the initializer-pushed VA in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one `initialize_setting_*` fn (shared helper), in address order in TWENTY_FIRST_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | port bits/name | verdict |
|---|---|---|---|---|---|
| 0x00cabd60 | 0x00f5fb94 | fAIPowerAttackFatigueBase | 0x41700000 (15.0) | match | PASS |
| 0x00cabdc0 | 0x00f5fba0 | fAIPowerAttackFatigueMult | 0xc1700000 (-15.0) | match | PASS |
| 0x00cabe20 | 0x00f5fbac | fDamageWeaponMult | 0x3f800000 (1.0) | match | PASS |
| 0x00cabe80 | 0x00f5fbb8 | fDamageSkillBase | 0x3e4ccccd (0.2) | match | PASS |
| 0x00cabee0 | 0x00f5fbc4 | fDamageSkillMult | 0x3fe66666 (1.8) | match | PASS |
| 0x00cabf40 | 0x00f5fbd0 | fDamageGunWeapCondBase | 0x00000000 (0.0) | match | PASS |
| 0x00cabfa0 | 0x00f5fbdc | fDamageGunWeapCondMult | 0x3f800000 (1.0) | match | PASS |
| 0x00cac000 | 0x00f5fbe8 | fDamageMeleeWeapCondBase | 0x00000000 (0.0) | match | PASS |
| 0x00cac060 | 0x00f5fbf4 | fDamageMeleeWeapCondMult | 0x3f800000 (1.0) | match | PASS |
| 0x00cac0c0 | 0x00f5fc00 | fDamageStrengthBase | 0x3f000000 (0.5) | match | PASS |
| 0x00cac120 | 0x00f5fc0c | fDamageStrengthMult | 0x3f800000 (1.0) | match | PASS |
| 0x00cac180 | 0x00f5fc18 | fDamageToArmorPercentage | 0x3f000000 (0.5) | match | PASS |
| 0x00cac1e0 | 0x00f5fc24 | fDamagePowerAttackBonus | 0x40400000 (3.0) | match | PASS |
| 0x00cac240 | 0x00f5fc30 | fDamagePowerAttackStandBonus | 0x40800000 (4.0) | match | PASS |
| 0x00cac2a0 | 0x00f5fc3c | fDamagePowerAttackSideBonus | 0x40400000 (3.0) | match | PASS |
| 0x00cac300 | 0x00f5fc48 | fDamagePowerAttackBackBonus | 0x40400000 (3.0) | match | PASS |
| 0x00cac360 | 0x00f5fc54 | fDamagePowerAttackForwardBonus | 0x40400000 (3.0) | match | PASS |
| 0x00cac3c0 | 0x00f5fc60 | fDamageSneakAttackMult | 0x40800000 (4.0) | match | PASS |
| 0x00cac420 | 0x00f5fc6c | fAutoAimMaxDistance | 0x44800000 (1024.0) | match | PASS |
| 0x00cac480 | 0x00f5fc78 | fAutoAimScreenPercentage | 0x40400000 (3.0) | match | PASS |
| 0x00cac4e0 | 0x00f5fc84 | fAutoAimMaxDegrees | 0x41200000 (10.0) | match | PASS |
| 0x00cac540 | 0x00f5fc90 | fAutoAimMaxDegrees3rdPerson | 0x41200000 (10.0) | match | PASS |
| 0x00cac5a0 | 0x00f5fc9c | fAutoAimMaxDegreesVATS | 0x41700000 (15.0) | match | PASS |
| 0x00cac600 | 0x00f5fca8 | fAutoAimMaxDegreesMelee | 0x42b40000 (90.0) | match | PASS |
| 0x00cac660 | 0x00f5fcb4 | fAutoAimMaxDegreesMiss | 0x40400000 (3.0) | match | PASS |

## Result

- **Flip-ready: 25 / 25** — VAs 0x00cabd60, 0x00cabdc0, 0x00cabe20, 0x00cabe80, 0x00cabee0, 0x00cabf40, 0x00cabfa0, 0x00cac000, 0x00cac060, 0x00cac0c0, 0x00cac120, 0x00cac180, 0x00cac1e0, 0x00cac240, 0x00cac2a0, 0x00cac300, 0x00cac360, 0x00cac3c0, 0x00cac420, 0x00cac480, 0x00cac4e0, 0x00cac540, 0x00cac5a0, 0x00cac600, 0x00cac660 (all PASS, under the same shared disclosed seams settled in slices 1–20 — verified reused unchanged by diff, re-judged above for these rows, none re-litigated).
- NOT-PASS rows: none.
- No-stride-interruption claim CONFIRMED independently: all 24 measured object deltas = 0xc (0x00f5fb94→0x00f5fcb4, push- and thunk-verified per row); frontier continues at 0x00f5fcc0.
- All-f32 claim CONFIRMED: all 25 rows are f-prefixed f32 (first byte 0x66 for 25/25); no i32 row in this slice; fAIPowerAttackFatigueMult bits 0xc1700000 (−15.0) and both 0.0 rows (bits 0x00000000) verified exactly; exe "Weap" spellings preserved byte-exact.
- Next row 0x00cac6c0 (fAutoAimMeleeChaseMult, object 0x00f5fcc0, bits 0x3f800000 = 1.0, thunk 0x00d8cc30) verified in the exe this lane and confirmed ABSENT from the port code.
- Ledger NOT flipped by this lane (coordinator's queue). No PC builds/tests run by this lane (implementation lane's VM check/test results stand as recorded in its status file; this lane's verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~09:45 JST.
