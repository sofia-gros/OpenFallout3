# S2-RA-BESPOKE-8D2 — re-audit record

Lane: S2-RA-BESPOKE-8D2 (VM re-audit, READ-ONLY — no code/ledger edits made)
Subject: commit 08d671467a748a6c3888e5a8a9dc6a48e0da7c5a on port/s2-w72, base e93e54c, one file crates/fo3_gamebryo_core/src/extra_data.rs (+455/−2)
Rows: L430, L548, L549, L551, L560 (ledger-S001) + type-0x0A accessor arms

## Method / grounding
- Exe MD5 verified this lane: cca1519163124089e768cfe336c416a5 (~/workspace/openfallout3/playercam-work/Fallout3.exe) — matches brief.
- Own disassembly (capstone, this lane) of all 5 bodies, all ctors (0x4219b0, 0x409570, 0x409690, 0x4098a0), post helper 0x4223a0, assign 0x8e9650, grow 0x5e5350, remove 0x40ecb0, and getter 0x411790. Scratch: ~/workspace/openfallout3/step2-scratch-ra-bespoke8d2/ (per-VA .txt + ra8d2.diff + ra8d2_extra.rs).
- Port diff fetched from PC worktree A:\Project\openfo3-s2-w72 via ssh-pc.sh (git show) + scp (inline quoted options). Blob verification: PC `git ls-tree 08d6714` = c9b4bc1a3db9997a24ec660a5ae76097244a5036; locally computed git blob SHA-1 of the fetched file = c9b4bc1a3db9997a24ec660a5ae76097244a5036 — MATCH. Diff stat confirmed +455/−2, single file.

## Per-row verdicts

### L430 (0x40cf70, type 0x7C) — PASS
- Canon (own disasm): lookup 0x40a4c0(0x7C); absent → alloc 0x1C (0x86b930), ctor 0x4219b0, add 0x40a320; BOTH paths call post helper 0x4223a0(entry, arg).
- Ctor 0x4219b0: [+0]=0xdb732c, [+4]=0x7C, [+8]=0, [+0xC]=0xdb72c8 (array-object vtable), [+0x10]=0 buffer, [+0x14]=0 count, [+0x18]=0 capacity — entry created empty, array at +0xC.
- Helper 0x4223a0: value = dword [arg+0xC]; linear scan buffer[0..count] (count at entry+0x14, buffer at entry+0x10, dword elements); found → return; absent → grow via 0x5e5350 and store at buffer[grow-index]. Append-if-absent of the arg object's +0xC dword confirmed element-exact.
- Port `add_guarded_ref(value: u32)`: get-or-create `ExtraGuardedRefData { entries: Vec::new() }`, then `contains` check + `push` — matches both paths; fn takes the extracted dword (prep-sanctioned value convention, disclosed in doc).

### L548 (0x410d30, type 0x02) — PASS
- Canon: alloc 0x10 on create; ctor 0x409570 stores header + [+0xC]=0 only. Assign tail at 0x410dcb: old==arg → done; old!=0 → release ([0xd9b064] on old+4, vtable+4 dtor on zero); store [+0xC]=arg; arg!=0 → incref ([0xd9b068]).
- Four quadrants verified against body and port `set_cell_3d_node`:
  1. zero + absent: canon `test esi,esi / je` return — port returns. ✓
  2. zero + present + stored==0: canon cmp [+0xC],0 equal → remove 0x40ecb0 flag 1, return — port `remove_by_type(0x02)`. ✓
  3. zero + present + stored-nonzero: canon jumps (jne) to assign tail, stores 0, entry KEPT — port falls through and stores 0. ✓ (especially the stored==0 branch distinction is exactly as canon branches it)
  4. nonzero: absent → create (ctor default 0) then tail; present → tail store — port creates with 0 then stores / stores directly. ✓

### L549 (0x410e20, type 0x01) — PASS
- Canon: arg==0 → present ? remove (0x40ecb0, flag 1) : return. Arg!=0 → absent ? alloc 0x14 + ctor 0x409690(arg) + add : assign into +0xC via 0x8e9650 on entry+0xC (0x410eb5).
- Ctor 0x409690 (own disasm): [+0]=0xdb57fc, [+4]=1, [+8]=0; zeroes +0xC and +0x10, then smart-assigns its argument into +0xC (release/store/incref), then release-and-zero on +0x10 — net: +0xC = arg (increfed), +0x10 = 0. Ctor arg seeds +0xC confirmed.
- Port `set_havok_first_ref`: null removes / absent-null no-op; present stores first_ref; absent creates `ExtraHavok::new(value, 0)` — exact.

### L551 (0x410f60, type 0x01) — PASS
- Canon: arg!=0 + absent → alloc 0x14, ctor called with the (zero) lookup result — ctor(0) — + add; then EVERY reached path runs the inline assign tail on [entry+0x10] (release/store/incref). Null into a PRESENT entry stores 0 at +0x10 (tail stores ebx=0).
- Absent + null: canon jumps straight to the tail with esi = NULL entry and dereferences [NULL+0x10] — canon UB null-entry dereference, confirmed from own disasm (0x410f94 je 0x410fd0 with esi=0). Port models it as a no-op under the owner UB exclusion; wrapper doc states this without decompiler identifiers. Judged correct handling: defined paths are modelled exactly, UB path excluded per standing owner ruling.
- Port `set_havok_second_ref`: absent+nonzero creates (0,0) then stores second_ref; present stores (incl. 0); absent+null returns unchanged — exact on all defined paths.

### L560 (0x4116c0, type 0x0A) — PASS
- Canon: state (first arg) == 0 → present ? remove (0x40ecb0 flag 1) : nothing; returns WITHOUT writing *out_rect (0x4116f6 path exits at ret 0xC before the out write at 0x41176c). State != 0 → absent ? alloc 0x1C + ctor 0x4098a0(state, texture) + add : plain store [entry+0xC]=state + texture assign via 0x8e9650 on entry+0x10; both sub-paths write *out = entry+0x14.
- Ctor 0x4098a0: [+0]=0xdb5808, [+4]=0x0A, [+8]=0, [+0xC]=state (plain store), [+0x10]=texture via release/store/incref, [+0x18]=0 stored. It NEVER stores +0x14 — gap G1 confirmed from own disasm.
- Port `set_cell_canopy_shadow_mask(state: i32, texture: u32) -> Option<&[u32; 2]>`: state==0 removes and returns None (rect-unwritten pinned by the None return); nonzero creates (state, texture, [0,0]) or updates state/texture in place (rect untouched on present path, as canon), returns Some(&rect) = &rect at +0x14. ✓
- G1 labelling: struct doc, wrapper doc AND the creation test all state rect[0]'s zero is a modelling choice, explicitly "not a proven default" / "not defined by the original code"; rect[1]'s zero is stated as ctor-stored/proven. The port claims rect[0] ONLY as a modelling choice — never as proven. ✓

### Type-0x0A accessor arms — PASS
- Getter 0x411790 trace (own disasm): lookup 0x0A; outs zeroed first; present → *out1 = [entry+0x10] (texture), *out2 = entry+0x14 (address), return value = [entry+0xC] (state).
- Port arms match this shape exactly: `payload_dword_at` 0x0A at 0xC → `state as u32`, at 0x10 → `texture`, and NO dword arm at 0x14 (test asserts `payload_dword_at(0x14) == None`); `payload_dword_ref` at 0x14 → `&rect[0]` (test asserts Some(&0) there, None at 0xC/0x10).
- Getter function itself NOT rehomed by this commit: own grep of the full file at 08d6714 finds no `linked_outputs` symbol; the commit adds only the accessor arms. Its ledger flip state was not touched (no ledger edits in the diff — single source file only).

## Disclosed seams — judged
1. Handle-value convention (L548/L549/L551/L560): canon incref/release/destructor effects on replaced/removed handles are modelled as value replacement. Consistent with the file's established convention (same wording pattern in the new structs'/wrappers' docs as in pre-existing flipped rows). None of the 5 rows' DEFINED entry-observable behaviour (stored values, entry presence/removal, rect handout, return values) depends on the refcount effects themselves — those effects act on the referenced objects, outside these entries' payload state. Seam accepted.
2. is_not_equal arms: added for the four new variants in the file's universal `(a, b) => a != b` form (diff-verified). Own grep of the full file at 08d6714: `get_by_type`/`get_by_type_mut` uses for 0x7C/0x02/0x01/0x0A occur ONLY in the four new typed getters (plus the new tests' type_id assertions) — no flipped row reads these types, so no existing behaviour changes. Census claim holds at 08d6714.
3. The −2 diff lines: exactly the `payload_dword_ref` doc sentence — "(all at offset 0x0C)" reworded to "(at offset 0x0C, except the canopy shadow mask, whose handed-out address is its rectangle region at 0x14)". Wording-only; no code line removed. ✓

## Tests — judged
- 17 tests in `bespoke8d2_tests` (counted in the diff: 17 `#[test]`), names match the impl report's pre-stated list.
- Canon-derived expectations: L548's four quadrants each pinned (creates/stores; present replace; zero-on-nonzero-stored stores 0 and keeps, then zero-on-zero-stored removes — both halves in `cell3d_zero_on_zero_stored_removes_entry`; zero-without-entry no-op). L430 create + append-if-absent (dup suppressed, order preserved). L549 seed/second-zero/present-keeps-second/null-removes/null-absent-noop. L551 create-seeds-second-only (first stays 0 = ctor(0)), present null store keeps first word, absent+null creates nothing (UB path labelled in test comment). L560 state==0 pinned via None return + removal + absent-state-0 creates nothing; rect[0] default explicitly labelled modelling choice in the creation test; accessor-arm test pins dword_at 0xC/0x10, None at 0x14, dword_ref only at 0x14.
- Naming grep on added lines: no FUN_/DAT_/Cls_/GlobalObjectO2/?? or other mangled/decompiler names. `ExtraDataValue10` (type 0x10) untouched: zero +/− lines in the diff mention it (its block appears only as context above the new structs).

## Summary
L430 PASS · L548 PASS · L549 PASS · L551 PASS (UB absent+null correctly excluded, defined paths exact) · L560 PASS (G1 labelled as modelling choice only) · accessor arms PASS · seams accepted · tests canon-derived.
**Overall: PASS — all 5 rows and the type-0x0A accessor arms match the binary element-by-element at 08d6714.**
READ-ONLY lane: no code or ledger edits; scratch only under ~/workspace/openfallout3/step2-scratch-ra-bespoke8d2/ and A:\tmp on the PC.

## Status: COMPLETE
