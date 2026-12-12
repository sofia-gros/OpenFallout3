# S2-RA-F4-1B — VM re-audit lane (READ-ONLY) — FINAL

Subject: commit 658edd3a0ac90f194a997601bcf7e8f43088b2b0 on branch port/s2-w69 (PC A:\Project\openfo3-s2-w69), base ef78ff4. 3 files, +579/-0. Family #4 slice F4-1b (21 rows): 4 implemented, 17 held.

## RESULT — 4 PASS / 0 FAIL / 17 HELD-CONFIRMED

## Method evidence
- Exe MD5 verified: cca1519163124089e768cfe336c416a5 (VM copy playercam-work/Fallout3.exe). ✓
- Independent capstone disassembly of the 4 implemented bodies (my scratch step2-scratch-ra-f4-1b/my_disasm.txt; the lane's disasm.txt was NOT used). Instruction counts match prep exactly: G020:25=26, G020:46=55, G021:42=47, G022:244=30.
- Diff fetched from PC worktree (git show 658edd3). Confined to the 3 named files, +579/-0. Per-file blob SHA-1s recomputed locally from `git cat-file blob` output and matched against PC `git ls-tree 658edd3`:
  - crates/fo3_combat/src/ai_process.rs = 5faeb6088062321ea98ea80ba197d215fe6335c5 ✓
  - crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs = 8547e6a18428c14f06ccac12d2896380a1108b64 ✓
  - crates/fo3_gamebryo_core/src/mobile_object.rs = 4c1465890993b90f644e2b944508e174e239cdd3 ✓

## Implemented rows — full element records

### G020:25 MiddleLowProcess (canon VA 0x007637f0) — PASS
Canon trace (SEH frame excluded per seam (c)):
1. `[this] = 0xe17124` (table reset).
2. thiscall 0x76b220 with ecx = this+0xb8 (trailing member destroy).
3. thiscall 0x752180 with ecx = this (base LowProcess teardown), last.
Port (`MiddleLowProcessState::destroy`): writes `own_vtable` as **u32** at offset 0 → hook `destroy_trailing_member(base+0xb8)` → hook `destroy_base(state)`. Order and positions exact. Seam (a): both external effects are single hooks at their exact canon positions; canon has no other effect interleaved between them, so nothing is swallowed. Width note: the port retains the canon 32-bit table word here (its doc states this explicitly) — equal-or-better than the disclosed widening.

### G020:46 MobileObject (canon VA 0x00764da0) — PASS
Canon trace:
1. `[this] = 0xe1799c`; then `[this+0x18] = 0xe17990` (both unconditional, this order).
2. flags = dword [this+0x08]; block runs only when bit 14 is CLEAR (`shr 0xe; test al,1; jne skip`):
   a. manager unregister: ecx = 0x107c0a0 (manager global), call 0x78f2d0(this).
   b. global-flag gate: ecx = [0x106cdcc]; if byte [ecx+0x5a9] == 0 → call 0x4f3150(this) (release of the +0x3c object).
   c. extra = [this+0x60]; if non-null → manager call 0x78bd00(this, dword [extra+0x28]).
3. extra re-read from [this+0x60]; if non-null → deleting destructor: call [[extra]+0] with arg 1. (Runs whether or not step 2 ran.)
4. If byte [this+0x79] != 0 → dword [this+0x3c] = 0.
5. Base teardown last: call 0x4f6570(this) (= TESObjectREFR dtor, ledger S006:399 VA 0x004f6570).
Port (`MobileObjectState::destroy`): writes own_vtable at +0x00 then secondary at +0x18 (pointer width, seam (b)); reads flags as u32 at +0x08, gate `(flags>>14)&1==0`; hook `unregister_from_manager`; if `global_object_flag_clear` (bool parameter standing for the canon byte==0 test — a pure flag read with no interleaved effect, so no ordering is swallowed) hook `release_field_0x3c_object`; extra read pointer-width at +0x60, if non-null reads **u32 at extra+0x28** and calls hook `unregister_extra_value(state, value)`; extra re-read (not cached across hooks — matches canon), hook `delete_extra`; byte +0x79 != 0 → **u32** 0 stored at +0x3c; hook `destroy_base` last. Every element — conditions, order, widths (flags/+0x3c/+0x79/extra+0x28 keep canon widths; table words and extra pointer widened 32→64 per disclosed seam (b)) — matches. Seam (a): 5 hooks, each invoked exactly once at its canon position.

### G021:42 two-array object (canon VA 0x007c36a0) — PASS
Canon trace, per header body (member header at +0x10 first, base header at +0x00 second):
1. Table reset: member `[+0x10] = 0xdb72c8` (BSSimpleArray<unsigned int> table); base `[+0x00] = 0xe1c2c0`.
2. If buffer (header+4) non-null: release via the just-installed table's slot +8 — call dword [0xdb72d0] / [0xe1c2c8] with the buffer pushed, ecx = header.
3. Zeroing in order: [header+4]=0 (buffer), [header+0xc]=0 (capacity), [header+8]=0 (size).
Member header is fully destroyed before the base header's table reset. No element destruction (trivial element types).
Port: `destroy_member_then_base_simple_array` calls member `destroy_buffer` then base `destroy_buffer`; `destroy_buffer` (pre-existing model, verified in the audited blob, lines 65–73 / 111–119): vtable reset unconditional → if buffer non-null { free(buffer); buffer=null; capacity=0; size=0 } — exact match including zeroing order. The release entry is the caller-supplied `free` per the established destroy_buffer precedent (disclosed seam (a)); exactly one call, correct position. The two-headers-as-references placement (canon +0x10/+0x00 documented on the function) is the disclosed layout seam, not a trace divergence.

### G022:244 BSSimpleArray<SpectatorThreatInfo,1024> (canon VA 0x007f2900) — PASS
Canon trace:
1. `[this] = 0xe1f910` — unconditional (the store executes before the buffer-null exit).
2. buffer = [this+4]; if null → return, nothing else written.
3. size = [this+8]; forward loop while size != 0: call 0x7f15d0(ecx = element ptr); element ptr += **0x34**; size--.
4. Release: edx = [[this]+8] (slot +8 of the just-reset table); call edx([this+4]).
5. Zeroing in order: [this+4]=0 (buffer), [this+0xc]=0 (capacity), [this+8]=0 (size).
Port (`destroy_simple_array_with_element_destructor`): `array.vtable = own_vtable` first, unconditional; if buffer non-null { for index in 0..size: destroy_element(buffer.add(index)) — forward, stride = size_of::<T>(), with the canon 0x34 pinned by test (`size_of::<RecordedElement>() == 0x34` asserted); free(buffer); buffer=null; capacity=0; size=0 }. Exact match, including the size==0 sub-case (loop skipped, release + zeroing still run) and the null-buffer sub-case (table word only). Seam (a): element destructor and release are single caller-supplied entries at their canon positions (destroy_buffer precedent).

## Seams judged
- (a) Hooks: every canon side effect in the 4 rows is either implemented inline (table resets, gates, zero stores, element walk) or represented by exactly one hook/entry call at the exact canon position and order. No hook swallows an ordering-relevant interleaving. The one parameterised input, MobileObject's global flag as a bool, replaces a pure flag read. ACCEPTED.
- (b) Widths: table words and the extra pointer are pointer-width in the port (32→64 modernization); flags dword +0x08, +0x3c dword, +0x79 byte, extra+0x28 dword retain canon widths and offsets — verified in code. MiddleLowProcess retains even its 32-bit table word. ACCEPTED as disclosed.
- (c) SEH frame mechanics: not ported, not judged (substrate). The canon bodies' SEH state stores were excluded from all traces above.

## Tests (10 new, mod fam4_1b_dtor_tests: 2 ai_process + 4 bs_simple_array_dtors + 4 mobile_object)
All pin trace-derived expectations, not self-consistency:
- MiddleLowProcess: event order [member, base]; member pointer == base+0xb8; table word already restored when the member hook runs; modelled fields untouched.
- Two-array: member buffer released before base buffer; per-header zeroing; null-buffer path resets tables only and preserves size/capacity.
- Element array: forward destruction order [0,1,2]; all element destructions precede the free; stride pin size_of == 0x34; null-buffer path writes table only.
- MobileObject: full order [unregister, release_0x3c, unregister_extra, delete_extra, base]; extra value read from extra+0x28; +0x79 zeroing of +0x3c; bit-14-set path skips the whole manager block but still deletes extra and runs base; global-flag-set path suppresses only the +0x3c release (both with and without extra).
Naming grep on added lines: no FUN_/DAT_/Cls_/GlobalObjectO2/?? mangled names (grep exit 1, zero hits). Diff confined to the 3 files (+579/-0). Lane-reported post-edit counts (392 gamebryo_core / 108 combat) are the lane's own PC runs; this RA verified the tests' expectations against canon statically, did not re-run them (VM read-only lane).

## Held rows — all 17 HELD-CONFIRMED
Repo-wide `git grep` at 658edd3 over crates/ (PC worktree):
- TESPackage family (6): `TESPackage` — zero hits anywhere. AlarmPackage, DialoguePackage, EscortActorPackageData, FleePackage, TrespassPackage — zero hits. SearchPackage — only GMST setting strings (fSearchPackageTimer / fSearchPackageDistanceToTarget) in fo3_ui/src/setting_collection.rs, not a package model. → G022:114, G022:136, G022:140, G022:153, G022:214, G022:254 HELD-CONFIRMED.
- NiMaterialLibrary (G022:379): zero hits repo-wide. HELD-CONFIRMED.
- bhk constraint rows (G027:136/149/155/171) + bhkExtraData (G027:72): the class names occur ONLY as RTTI descriptor statics in fo3_gamebryo_core/src/rtti_objects.rs (lines 901, 928, 934, 937, 943) — no state or teardown model. HELD-CONFIRMED.
- Remaining held rows also checked: LockFreeMap (G019:55), CombatProcedure/CombatProcedureMove (G021:288), NiTStringTemplateMap (G022:299), MoviePlayer (G022:313) — zero hits. ActorPathHandler (G022:14) — only DetailedActorPathHandlerState (fo3_navigation), a different class (ledger G022:53, VA 0x007e55c0 ≠ 0x007e1060). HELD-CONFIRMED.

## Per-row verdict list (21)
- G019:55 HELD-CONFIRMED
- G020:25 PASS
- G020:46 PASS
- G021:42 PASS
- G021:288 HELD-CONFIRMED
- G022:14 HELD-CONFIRMED
- G022:114 HELD-CONFIRMED
- G022:136 HELD-CONFIRMED
- G022:140 HELD-CONFIRMED
- G022:153 HELD-CONFIRMED
- G022:214 HELD-CONFIRMED
- G022:244 PASS
- G022:254 HELD-CONFIRMED
- G022:299 HELD-CONFIRMED
- G022:313 HELD-CONFIRMED
- G022:379 HELD-CONFIRMED
- G027:72 HELD-CONFIRMED
- G027:136 HELD-CONFIRMED
- G027:149 HELD-CONFIRMED
- G027:155 HELD-CONFIRMED
- G027:171 HELD-CONFIRMED

No FAIL elements found. No divergences to name.
