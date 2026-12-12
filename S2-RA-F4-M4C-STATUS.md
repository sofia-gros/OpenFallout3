# S2-RA-F4-M4C — Re-audit of commit e9bd36b (F4-M4c, bs_simple_array_dtors.rs)

- Lane: S2-RA-F4-M4C (VM, READ-ONLY). No code/ledger edits made.
- Subject: e9bd36b231d5e58f1bc0a0c6eab7f22c981b1bc6 on port/s2-w80 (PC A:\Project\openfo3-s2-w80), base 185d1ec.
- File: crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs.

## Verdicts
- **G013 (ledger-G013 line 266, canon 0x005d8c80): PASS**
- **S013 (ledger-S013 line 341, canon 0x00613740): PASS**
- **S024 (ledger-S024 line 339, canon 0x00bf5510): PASS**

## Provenance / integrity
- Exe MD5 verified by me: cca1519163124089e768cfe336c416a5 ✓ (p12-3-scratch/Fallout3.exe). All disassembly below is my own (capstone over that exe).
- PC ls-tree at e9bd36b: blob 2548f55a5646184647f4660dc5dd8441b38909c8. Fetched file (scp, inline quoted options) `git hash-object` = 2548f55a5646184647f4660dc5dd8441b38909c8 ✓ exact match.
- Append-only confirmed three ways: `git diff 185d1ec e9bd36b --numstat` = 955/0; diff is a single insertion hunk @@ -2152,3 +2152,958 @@ at EOF; PC tree clean.
- Naming grep on all 955 added lines: no FUN_/DAT_/Cls_/GlobalObjectO2/?? names ✓.
- Flipped-row census: pure insertion, zero existing lines touched → no in-file regression possible; file now carries 37 #[test] total, the 9 new ones in mod fam4_m4c_dtor_tests (names below). Implementer's run claim 471/0 (= 462 baseline + 9) is consistent with the census; tests were not re-run by this read-only lane.

## G013 — 0x005d8c80 vs destroy_owned_pair_object — PASS
My disassembly:
1. `ecx=[edi+0x54]; cmp 0; je skip; push ebx(=0); call 0x5b84d0` — ptr @+0x54 gate ✓, second argument **0 verified** (push of xor-zeroed ebx; callee is stdcall ret 4 storing the arg). Port: `call_first_pointer(ptr, 0)` under the same gate ✓.
2. `esi=[edi+0x58]; if !=0: ecx=esi, call 0x5c3220; push esi; ecx=0x1090a78; call 0x86ba60` — dtor hook then memory-manager free ✓. Port: destroy_second_pointer then free, same gate/order ✓.
3. Header @+0x44: buffer [edi+0x48] read, `[esi]=0xdd8fd0` unconditional, if buffer: `call [0xdd8fd8]` (new table [+8]), zeros buffer/capacity/size (+4/+0xc/+8). Port: destroy_buffer(tables.header_0x44, free) ✓ (table [+8]→free-entry substitution is the disclosed M4a/M4b seam).
4. Header @+0x34: table 0xe00d68, release [0xe00d70] ✓ destroy_buffer in position 2 of the headers ✓.
5. Header @+0x24: table 0xe00d68, release [0xe00d70] ✓ position 3 ✓. Order 0x44→0x34→0x24 ✓.
Pointer slots never written in canon; port never writes them (asserted in tests) ✓. Prep A1 confirmed in full.

## S013 — 0x00613740 vs destroy_parent_linked_object — PASS
My disassembly, element by element:
1. `0061376b: sub dword ptr [0x10757a8], 1` — the counter decrement is **INLINE in canon** (no call), unconditional, first. Port models it as the `decrement_global_counter` hook invoked first and unconditionally. Judgement: **sound model** — position, unconditionality and single-effect count preserved; the hook is the only possible port shape for a global-word instruction.
2. `call 0x613220` with ecx=this ✓ port run_helper(owner) at position 2 ✓.
3. Header @+0x34 first pass: `eax=[edi+0x38]; if !=0: edx=[esi] (CURRENT table); call [edx+8](header, buffer); zeros +4/+0xc/+8`. **No table reset** ✓. Port: release_header_buffer_through_table (helper verified in the base file: reads entry from current vtable [+8], gated call, zeros buffer/capacity/size, no reset) ✓.
4. Parent @+0x00: `eax=[edi]; if !=0: ecx=[0x116d138]; push 0; push eax; call 0x427340` — unregister shape (parent, 0) ✓. Re-read `ebp=[edi]; if !=0: InterlockedDecrement(ebp+8) via [0xd9b064]; if result==0: call [ebp->vtable+0x00](ebp, 1)`; then `mov [edi], 0` — the zero store sits inside the non-null branch (skipped when ebp==0) ✓. Port: ONE caller entry `release_parent` carrying the whole decref pattern (documented on ParentRefCountReleaseFn: refcount at parent+0x08, deleting call via vtable[+0x00] arg 1) + unregister hook + the destroy's own zero store, all under one non-null check ✓.
   - Two-read collapse claim **VERIFIED from the binary**: between the first read (0x61379e) and the re-read (0x6137b1) the only instructions are the gate and the 0x427340 call setup/call; no store to [edi] exists, and 0x427340 receives the parent and the manager ([0x116d138] in ecx), never `this` — nothing writes the slot between the reads.
5. Header @+0x34 second pass: `[esi]=0xdb72c8` unconditional; buffer re-read (always 0 after step 3) → conditional release via [0xdb72d0] never fires; zeros repeat under the same gate. Port: vtable reset + release_header_buffer_through_table with the caller-supplied (real-entry-shaped) table ✓. **No memory-manager free (0x86ba60) exists anywhere in this canon body — verified; the port destroy correctly takes NO free entry** ✓.
6. `lea ecx,[edi+0x24]; call 0x611fe0` ✓ port destroy_member_0x24(member addr) ✓.
7. `lea ecx,[edi+0x14]; call 0x611f70` ✓ port destroy_member_0x14 ✓ (order 0x24 before 0x14 ✓).
8. Header @+0x04: `[esi]=0xe02d2c`; if buffer [edi+0x08]: `call [0xe02d34]`; zeros ✓ port reset + through-table release ✓.
9. Trailing: `edi=[edi]` re-read (slot now 0) → decref pattern skipped entirely; **no zero store in this block** ✓. Port keeps the position as an explicit release-only check that never fires (test asserts exactly one release_parent event) ✓.
Prep A4 confirmed, including its conditional-zero nuance.

## S024 — 0x00bf5510 vs destroy_icon_set_object — PASS
My disassembly:
1. `eax=[0x11796fc]; push eax; ecx=0x1090a78; call 0x86ba60` — global buffer free **UNCONDITIONAL** (no null test) ✓. Then zeros: `[0x1179700]=0` at 0xbf5556 **first**, `[0x11796fc]=0` at 0xbf555c second. Port: global value passed in as a parameter, freed via the free entry unconditionally (test records free:0 on null), both zero stores as the single `zero_global_words` hook whose doc records the canon internal order (second word first, buffer word second) ✓. Judgement: **sound model** — position, unconditionality and internal store order all preserved/documented.
2. `ecx=esi; call 0xbf3cf0` ✓ run_helper at position 2 ✓.
3. `eax=[esi+4]; push; call 0x86ba60` — file ptr free **UNCONDITIONAL**; no store to +0x04 anywhere in the body ✓ port identical, slot never written (asserted) ✓.
4. Header @+0x44: `[edi]=0xeaa428`; if buffer [esi+0x48]: `call [0xeaa430]`; zeros +0x48/+0x50/+0x4c ✓ port destroy_buffer (same disclosed seam as G013) ✓.
5. `eax=[esi+0x3c] (dword); if !=0: free via 0x86ba60`. Stores follow **outside** the gate (unconditional).
   ### ADJUDICATION — S024 zero-store order
   From my own disassembly: `00bf55b9: mov dword ptr [esi+0x3c], ebx` → `00bf55bc: mov word ptr [esi+0x42], bx` → `00bf55c0: mov word ptr [esi+0x40], bx`. **Binary order is +0x3c (dword), +0x42 (word), +0x40 (word). The implementer is CORRECT; the prep A8 listing (+0x3c, +0x40, +0x42) is WRONG.** The port stores in binary order (ptr_0x3c=0; field_0x42=0; field_0x40=0) ✓. Both word stores are 16-bit `mov word ptr` — exactly 2 bytes each, neighbour bytes preserved ✓ (port u16 stores; neighbour preservation asserted in tests via the reserved byte before +0x3c and the header after +0x44).
   (The iterator argument pushes 0x424aa0/8 are interleaved before the stores in the instruction stream; pushes have no observable effect and the stores still precede the iterator call, as in the port.)
6. Iterator: pushes (dtor=0x424aa0, size=8, count=4, array=esi+0x0c), `call 0xc00799`. My disassembly of 0xc00799: ptr = array + size*count; loop { count--; if count<0 stop; ptr -= size; call dtor(ptr) } — **REVERSE, elements 3,2,1,0** ✓ implementer correct. Port: `(0..4).rev()` with 8-byte stride ✓ (test pins addresses base+24/+16/+8/+0).

## Width audit (Window 60 gate) — PASS
Implementer's slot-width table verified against the code:
- S024 ptr @+0x3c = **u32** field (not pointer-typed, not widened), freed via the free entry as a value when non-zero; field_0x40/field_0x42 at **exactly u16**; reserved byte @+0x3b and header @+0x44 are live neighbours and are preserved.
- Headers everywhere use the established BsSimpleArrayHeader model widths (vtable usize, buffer pointer, size u32, capacity u32).
- G013 owned ptrs @+0x54/+0x58 and S013 parent @+0x00 are pointer fields carrying dword-loaded values with no narrower live neighbours; S013 members @+0x14/+0x24 are [u8; 0x10] opaque, address-only; S024 elements [u8; 0x20] (4×8B), file ptr pointer field value-only.
- No F4-M1 widening shape anywhere in the added code (no usize/u64 storage for any canon dword/word slot).

## Tests — PASS
9 new tests, all present by name in fam4_m4c_dtor_tests:
- OwnedPair ×3: owned_pair_runs_full_teardown_in_trace_order (full-order log incl. arg-0 pin and header order 0x44/0x34/0x24; slots never written), owned_pair_with_null_pointers_and_buffers_only_resets_tables, owned_pair_skips_first_pointer_call_when_null.
- ParentLinked ×3: parent_linked_runs_full_teardown_in_trace_order (counter→helper→current-table release→unregister(arg 0)→release→members 0x24/0x14→0x04 release; new-table 0x34 entry never fires; release_parent exactly once), parent_linked_with_null_parent_and_buffers_records_hooks_only, parent_linked_parent_block_unregisters_releases_and_clears_slot.
- IconSet ×3: icon_set_runs_full_teardown_in_trace_order (global free→zero hook→helper→file free→header→0x3c free→elements reverse by address; widths/neighbour byte asserted), icon_set_releases_globals_and_file_even_when_null (free:0 twice, unconditional stores still land), icon_set_word_stores_keep_neighbouring_fields.
All pin trace-derived behaviour incl. full-order event logs and null variants, matching my binary traces.

## Notes for the coordinator
- One prep error confirmed in this slice: S024 zero-store order in A8 (see adjudication). Implementer caught it from the binary; no repair needed in code. A ledger/prep repair-pass entry for A8's step-5 order is the only follow-up.
- Disclosed seams (all accepted family precedents, re-verified here): G013/S024 header releases via destroy_buffer's free entry instead of each new table's [+8]; S013 counter decrement and S024 global zeroing as position-exact hooks; S013 parent release as one caller entry; S024 global buffer passed in as a parameter.
