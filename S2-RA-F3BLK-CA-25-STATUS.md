# S2-RA-F3BLK-CA-25 status — independent re-audit, f3blk_00ca0000 twenty-fifth slice (25 rows)

- Lane: S2-RA-F3BLK-CA-25, VM element re-audit; NO PC builds/tests run by this lane; ledger NOT flipped; NO code edits, NO commits.
- Target: commit **57ce305c1bd447ae5d260134d4de58bd757fffbb** on port/s2-w05 (stacked on 78def22, CA-24).
- Code obtained independently: PC HEAD verified = 57ce305c1bd447ae5d260134d4de58bd757fffbb, branch port/s2-w05, tree clean; PC `git archive` tars scp'd with inline quoted options to ~/workspace/openfallout3/step2-scratch-ra-ca25/ — new tar SHA-256 **a990730740a0b2315b9a34fa0d9265216b60deba88bd506860b4bfead143d43b** (10,424,320 B) and base tar **6108c0c15f1dbae1a97ab413a80157d51f55f0c3c7ffdde2055bdf2a875373d4** (10,414,080 B), both matching PC Get-FileHash and sizes. Base hash equals RA-CA-24's independently verified 78def22 archive hash (chain continuity).
- Extraction: tarfile member-by-member with full-data length checks: 440 members, 377/377 files for BOTH trees.
- Hash chain: CR-normalized extracted setting_collection.rs / lib.rs = **0bdeddb9… / 64d2ae66…** — exactly the implementation record's recorded hashes; base extractions = e8ac2826… / 7b68d541… — exactly RA-CA-24's verified new-file hashes.
- Evidence basis: real-exe VAs — VM copy ~/workspace/openfallout3/playercam-work/Fallout3.exe, MD5 cca1519163124089e768cfe336c416a5 (matches brief, re-verified this lane). Scripts/output: step2-scratch-ra-ca25/audit.py / audit_out.txt / exe_rows.json, port_compare.py / port_compare.txt, diff_setting_collection.rs.txt. Ledger traces in audit/chunks/ledger-S026.tsv: rows for 0x00cae2e0 and 0x00caebe0 spot-checked present, classified 関数がない未実装, traces consistent with exe evidence (same objects, singleton, Register, atexit thunks).

## Own exe evidence (this lane)

- All 25 initializers (0x00cae2e0 + 0x60·k, k=0..24): identical **28-instruction** shape for 25/25 — one normalized signature shared by all 25 plus the frontier row (26/26, SIG_LEN=[28]) — calls in order: `call 0x00403080` (ensure); Register via `mov ecx,[0x010701a8]; mov eax,[ecx]; mov edx,[eax+4]; push <object>; call edx`; `push <thunk>; call 0x00c00d1f` (atexit). **Object VA = push immediately before `call edx`; thunk VA = push immediately before `call 0x00c00d1f`** — parsed per initializer, never stride-assumed.
- atexit thunks (VA read from each initializer, 0x00d8d0e0 + 0x10·k, 25/25 verified): `mov ecx, <object>; jmp 0x00403170` — thunk_ok=True for 25/25, thunk object matches initializer push in every case; measured thunk deltas uniformly 0x10, object deltas uniformly 0xc (objects run continuously 0x00f60044 → 0x00f60164, NO interruption).
- Setting objects in .data (at initializer-pushed VA, 25/25 read): +0 vtable = 0x00db3a94 for all 25; +4 value bits and +8 name pointer → name bytes from .rdata — all 25 match port statics exactly (programmatic: every name present exactly once with matching bits, ALL_STATICS_MATCH True). Port totals: exactly 625 statics; TWENTY_FIFTH_BLOCK_SETTINGS holds exactly the 25 slice-25 statics in exe VA order (verified programmatically); the 25 new initializer fns are in file order, each body = `initialize_setting(&<its static>)`, in exe order; aggregate initializer array `[fn(); 625]` ends with exactly these 25 fns in order; registered-count assert is 625.

## Diff scope vs 78def22 — additive twenty-fifth block only

- PC `git diff --stat 78def22 57ce305` = 2 files, 300 insertions / 5 deletions; full-tree `diff -rq` of the two independently extracted trees: ONLY setting_collection.rs and lib.rs differ. Local diffs: setting_collection.rs = 299 added / 4 deleted; lib.rs = 1 added / 1 deleted (totals 300/5, matching PC).
- Deleted lines are ONLY: lib.rs pub-use line (replaced, adding TWENTY_FIFTH_BLOCK_SETTINGS), header doc 600→625 settings / 24→25 blocks (2 lines), initializer array `[fn(); 600]`→`[625]`, registered-count assert 600→625. Added hunks are only: the 25 statics, TWENTY_FIFTH_BLOCK_SETTINGS array, 25 initializer fns, 2 new tests, aggregate-test extension. No earlier block's entries were altered; ensure/Register/Remove machinery, shared `initialize_setting` helper and exit-cleanup registry unchanged (no machinery lines in the diff). **Header counts 600→625 / 24→25 blocks CONFIRMED** (header text: 「625 件の初期化関数 (25 件ずつ 25 ブロック)」).

## Standing seams — re-judged for THESE 25 rows

Relied on explicitly, as settled NON-BLOCKING in prior RA records (CA-1..CA-24) and re-verified unchanged-by-diff for this slice:

1. **12-byte Setting object (vtable 0x00db3a94, value-bits union, name pointer)** — holds for 25/25 objects read from .data this lane. ✓
2. **Ensure singleton (0x00403080, 401 buckets) + TLS heap-context** — every initializer calls ensure first; bucket dword [0x00f4d614] = 401 re-read; collection vtable 0x00db3a64 slots = [0x00403060, 0x00402ef0, 0x00402ba0] re-read. TLS heap-context is shared machinery unchanged by this diff; port's Mutex-guarded singleton models the game-visible result identically. ✓
3. **Register via collection vtable +4 = 0x00402ef0, pointer-identity keying, verbatim duplicate log** — all 25 dispatch through `[eax+4]` on singleton at [0x010701a8] with exactly their own push-read object; port machinery unchanged by diff. ✓
4. **atexit → LIFO registry** — each initializer registers exactly its own thunk via `call 0x00c00d1f`; port SETTING_EXIT_CLEANUPS runs reverse order, unchanged by diff. ✓
5. **Alloc-failure expect** — shared machinery unchanged; all 25 port fns call ensure via shared helper before access, as exe calls 0x00403080 before dereferencing [0x010701a8]. ✓
6. **Destructor vtable shell + 0x53-gate** — thunk target 0x00403170 re-disassembled: sets [esi]=0x00db3a94 → ensure → Remove via vtable +8 → restores [esi]=0x00db389c → name cleanup gated on `cmp byte ptr [esi name], 0x53` / jne skip (cleanup call at 0x004031d9, ecx=0x01090a78, call 0x0086ba60). **First bytes read individually from .rdata this lane: 'f' = 0x66 for rows 0–21, 'i' = 0x69 for rows 22–24 — none equals 0x53, so the gate branch is binary-proven never taken for all 25 rows.** ✓

- **f32-vs-i32 per row, decoded by this lane**: 22 f32 rows (f-prefixed, first byte 0x66) + **3 i32 rows verified exactly: iArmorDamageCuirassChance bits 0x00000019 = 25, iArmorDamageGreavesChance 0x0000000f = 15, iArmorDamageHelmChance 0x0000000a = 10**. Port block-25 test reads: 22× `value_as_f32()`, 3× `value_as_i32()` — matches.
- **Naming grep**: `FUN_|DAT_|Cls_|GlobalObjectO2` over all added lines of both changed files: **ZERO**; over whole port setting_collection.rs: **ZERO**; canon addresses in added lines: **ZERO** (grep rc=1, no hits). (lib.rs FUN_ count 26 in BOTH base and new — pre-existing unrelated module docs, unchanged, not in any added line.)
- **Exclusions**: frontier row 0x00caec40 read this lane (pushes object 0x00f60170, thunk 0x00d8d270 = `mov ecx,0x00f60170; jmp 0x00403170`, vt 0x00db3a94, bits 0x0000000a i32 10, name iArmorDamageGauntletsChance, same 28-instruction shape) — that name appears NOWHERE in the new code ✓.
- **UNPROVEN-MARKER GATE**: this record was grepped before verdict — every row below has every element (a)–(e) proven for THAT row from this lane's own exe disassembly + programmatic port comparison; no row rests on an unproven/modelled element beyond the disclosed settled seams above.

## Per-row verdicts (25)

Common trace per row (all elements verified this lane): object at initializer-pushed VA in .data with vtable 0x00db3a94, value bits and name as listed; initializer = ensure(401-bucket singleton) → Register via collection vtable +4 → atexit(thunk = mov ecx,object; jmp dtor(ensure+Remove, 0x53-gate never taken for these names)). Port: one `GameSetting::new(bits, name)` static + one initializer fn (shared helper), in address order in TWENTY_FIFTH_BLOCK_SETTINGS[25].

| VA | object | name (exe .rdata bytes) | value bits (exe .data) | thunk | first byte | verdict |
|---|---|---|---|---|---|---|
| 0x00cae2e0 | 0x00f60044 | fWeaponConditionReloadJam9 | 0x00000000 (0.0) | 0x00d8d0e0 | 0x66 'f' | PASS |
| 0x00cae340 | 0x00f60050 | fWeaponConditionReloadJam10 | 0x00000000 (0.0) | 0x00d8d0f0 | 0x66 'f' | PASS |
| 0x00cae3a0 | 0x00f6005c | fWeaponConditionCriticalChanceMult | 0x3dcccccd (0.1) | 0x00d8d100 | 0x66 'f' | PASS |
| 0x00cae400 | 0x00f60068 | fWeaponConditionSpread1 | 0x3f800000 (1.0) | 0x00d8d110 | 0x66 'f' | PASS |
| 0x00cae460 | 0x00f60074 | fWeaponConditionSpread2 | 0x3f4ccccd (0.8) | 0x00d8d120 | 0x66 'f' | PASS |
| 0x00cae4c0 | 0x00f60080 | fWeaponConditionSpread3 | 0x3f333333 (0.7) | 0x00d8d130 | 0x66 'f' | PASS |
| 0x00cae520 | 0x00f6008c | fWeaponConditionSpread4 | 0x3f19999a (0.6) | 0x00d8d140 | 0x66 'f' | PASS |
| 0x00cae580 | 0x00f60098 | fWeaponConditionSpread5 | 0x3f000000 (0.5) | 0x00d8d150 | 0x66 'f' | PASS |
| 0x00cae5e0 | 0x00f600a4 | fWeaponConditionSpread6 | 0x3ecccccd (0.4) | 0x00d8d160 | 0x66 'f' | PASS |
| 0x00cae640 | 0x00f600b0 | fWeaponConditionSpread7 | 0x3e99999a (0.3) | 0x00d8d170 | 0x66 'f' | PASS |
| 0x00cae6a0 | 0x00f600bc | fWeaponConditionSpread8 | 0x3e4ccccd (0.2) | 0x00d8d180 | 0x66 'f' | PASS |
| 0x00cae700 | 0x00f600c8 | fWeaponConditionSpread9 | 0x3dcccccd (0.1) | 0x00d8d190 | 0x66 'f' | PASS |
| 0x00cae760 | 0x00f600d4 | fWeaponConditionSpread10 | 0x00000000 (0.0) | 0x00d8d1a0 | 0x66 'f' | PASS |
| 0x00cae7c0 | 0x00f600e0 | fHandDamageSkillBase | 0x00000000 (0.0) | 0x00d8d1b0 | 0x66 'f' | PASS |
| 0x00cae820 | 0x00f600ec | fHandDamageSkillMult | 0x3f800000 (1.0) | 0x00d8d1c0 | 0x66 'f' | PASS |
| 0x00cae880 | 0x00f600f8 | fHandDamageStrengthBase | 0x00000000 (0.0) | 0x00d8d1d0 | 0x66 'f' | PASS |
| 0x00cae8e0 | 0x00f60104 | fHandDamageStrengthMult | 0x3f400000 (0.75) | 0x00d8d1e0 | 0x66 'f' | PASS |
| 0x00cae940 | 0x00f60110 | fHandHealthMin | 0x3f800000 (1.0) | 0x00d8d1f0 | 0x66 'f' | PASS |
| 0x00cae9a0 | 0x00f6011c | fHandHealthMax | 0x41a00000 (20.0) | 0x00d8d200 | 0x66 'f' | PASS |
| 0x00caea00 | 0x00f60128 | fHandFatigueDamageMult | 0x40a00000 (5.0) | 0x00d8d210 | 0x66 'f' | PASS |
| 0x00caea60 | 0x00f60134 | fHandFatigueDamageBase | 0x00000000 (0.0) | 0x00d8d220 | 0x66 'f' | PASS |
| 0x00caeac0 | 0x00f60140 | fHandReachMult | 0x3f000000 (0.5) | 0x00d8d230 | 0x66 'f' | PASS |
| 0x00caeb20 | 0x00f6014c | iArmorDamageCuirassChance | 0x00000019 (i32 25) | 0x00d8d240 | 0x69 'i' | PASS |
| 0x00caeb80 | 0x00f60158 | iArmorDamageGreavesChance | 0x0000000f (i32 15) | 0x00d8d250 | 0x69 'i' | PASS |
| 0x00caebe0 | 0x00f60164 | iArmorDamageHelmChance | 0x0000000a (i32 10) | 0x00d8d260 | 0x69 'i' | PASS |

## Result

- **RA PASS (25/25)** — commit 57ce305c1bd447ae5d260134d4de58bd757fffbb, VAs 0x00cae2e0–0x00caebe0, under the disclosed shared seams settled in CA-1..CA-24 (re-judged above for these rows, relied on explicitly, none re-litigated).
- HELD/FAIL rows: none.
- Aggregate invariants CONFIRMED: header counts 600→625, blocks 24→25, no earlier block altered (full-tree diff = only the 2 intended files; deletions only the 5 count/export lines).
- Naming grep: ZERO decompiler identifiers and ZERO canon addresses in added lines / new block.
- Next row 0x00caec40 (iArmorDamageGauntletsChance, object 0x00f60170, bits 0x0000000a i32 10, thunk 0x00d8d270) verified in exe this lane and confirmed ABSENT from port code.
- Ledger NOT flipped by this lane. No PC builds/tests run by this lane (implementation lane's VM suite 91/0 stands as recorded in its status file; this verdict rests on exe-vs-code element comparison only).
- Lane DONE 2026-12-05 ~10:25 JST.
