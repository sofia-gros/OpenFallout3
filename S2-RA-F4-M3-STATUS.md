# S2-RA-F4-M3 — Re-audit of 4864ea6 (TESNPC dtor, ledger-S009 line 520)

Lane: S2-RA-F4-M3 (VM, READ-ONLY re-audit)
Subject: commit 4864ea6f24fe8b5636d8cecf2c0f898c520c5429, branch port/s2-w77, base e72a558
File: crates/fo3_esm/src/form_accessors.rs

## VERDICT: PASS

## Provenance / verification performed by this lane (self)
- exe MD5: cca1519163124089e768cfe336c416a5 ✓ (~/workspace/openfallout3/playercam-work/Fallout3.exe, matches required value)
- Canon dtor 0x00559e50 disassembled by this lane (objdump, saved ra-f4-m3-scratch/dtor_559e50.txt)
- Iterator 0x00c00799 disassembled by this lane (ra-f4-m3-scratch/iter_c00799.txt)
- PC ls-tree at 4864ea6: blob cdeb8cdea2505b6386db515ec3b55984f7289582 for form_accessors.rs
- File content fetched via PC `git cat-file blob`; local `git hash-object` = cdeb8cdea2505b6386db515ec3b55984f7289582 — EXACT match with ls-tree ✓ (audited text is the committed blob)
- Diff fetched via PC `git show 4864ea6`: 1 file changed, 430 insertions(+), 3 deletions(-) — confined to the 1 named file ✓

## Element-by-element record (canon binary vs port destroy)

1. FIFTEEN vtable resets — PASS. Canon: 15 `movl` (32-bit) stores in order +0x00=0xde4de4, +0x30=0xde4d74, +0x64=0xde4d5c, +0x70=0xde4d48, +0x7c=0xde4d28, +0x90=0xde4d08, +0xb0=0xde4cf0, +0xb8=0xde4cdc, +0xc4=0xde4cc8, +0xd0=0xde4cb4, +0xdc=0xde4c90, +0xf4=0xde4c7c, +0x100=0xde4c4c, +0x104=0xde4c38, +0x10c=0xde4c24 (verified at 0x559e7c–0x559eff). Port: TABLE_WORD_OFFSETS lists exactly these 15 offsets in this order; destroy writes caller-supplied table_words[index] via `(base.add(offset) as *mut u32).write(...)` — u32 width, before any hook.
2. Helper hook (0x559ba0 position) — PASS. Canon: `call 0x559ba0` at 0x559f0a immediately after resets (state-byte store to stack is SEH bookkeeping, not an object effect). Port: `(hooks.helper)(state)` is the first hook, immediately after the table writes.
3. Remove-self gate — PASS. Canon: `mov eax,[esi+0x34]; shr eax,2; test al,1; je skip`; if set, ecx = word 0x1072254 (global list), stack arg = slot holding `this`, `call 0x421610`. Port: `if (self.flags >> 2) & 1 == 1 { (hooks.remove_from_global_list)(global_list, state) }` with caller-supplied global_list (u32) — gate formula, position (after helper, before header), and skip-when-clear all match.
4. Header teardown — PASS. Canon: `mov eax,[esi+0x1e0]; push eax` FIRST and UNCONDITIONALLY (no test on the buffer anywhere), then `movl $0xde4908,[esi+0x1dc]`, then `call 0x89e890` (NiFree); NO zero stores after (next op is the list-head lea). Port: `let buffer = self.array_header_buffer; self.array_header_table = header_table_word; (hooks.ni_free)(buffer);` — buffer read before the store, NO null test (a zero buffer is passed), ni_free is its own hook field distinct from any memory-manager free, and destroy performs no further writes to +0x1dc/+0x1e0/+0x1e4/+0x1e8 (indeed no slot writes at all after this point except none). Caller supplies the header table word, per the caller-supplied-table-word design.
5. List-head drain — PASS. Canon: `lea ecx,[esi+0x1bc]; call 0x6c8220` after header teardown, before refcounts. Port: `(hooks.drain_list_head)(base.add(0x1bc))` at exactly that position.
6. Refcount decrefs — PASS, including the zero-slot question. Canon order +0x1ac, +0x1a8, +0x1a4. Canon's per-slot pattern (verified at 0x559f5a/0x559f82/0x559fa4): load dword, `test edi,edi; je skip` — for a ZERO slot canon calls NOTHING (the InterlockedDecrement via import 0xd9b064 on ptr+4 and the conditional vtable[+0x04] call run only for non-zero). Port: iterates [0x1ac, 0x1a8, 0x1a4] values in that order and calls the decref hook only `if value != 0` — the skip-zero behaviour IS canon's pattern, not a divergence. Port writes NO zero stores to the slots (no writes to them at all in destroy); canon likewise has no zero store to these slots in the body.
7. Element dtors — PASS, direction verified from my own disassembly of 0x00c00799. Canon dtor pushes: dtor=0x42f0d0, count=4, elem size=0x18, array=this+0x134, `call 0xc00799`. Iterator body: end = base + size*count stored at [ebp+8]; loop { count--; if count<0 (js) exit; ptr -= size; call dtor(ptr) } — end-minus traversal, first call at base+0x60-0x18 = base+0x48. Port: `for index in (0..4).rev() { (hooks.element_dtor)(base.add(0x134 + index * 0x18)) }` — exactly 4 calls, addresses base+0x134 + {0x48, 0x30, 0x18, 0x00}, reverse index order ✓.
8. Base hook last — PASS. Canon: `call 0x550480` at 0x559fea, last body call before SEH epilogue. Port: `(hooks.base_teardown)(state)` is the final statement of destroy.

## Width audit (Window 60 gate) — PASS
Every slot destroy touches is accessed at u32 width in the port: the 15 table words (u32 writes through *mut u32), flags +0x34 (u32 field, read as u32), refcount ptrs +0x1a4/+0x1a8/+0x1ac (u32 fields), list_head +0x1bc [u32;2] (address passed, contents never widened), header +0x1dc/+0x1e0/+0x1e4/+0x1e8 (u32 fields). The struct declares NO pointer-width or usize field; *mut values appear only as hook arguments carrying in-object addresses / the object pointer itself, never as slot storage. No F4-M1-shape widening with a live dword neighbour.

## Growth / flipped-site audit — PASS
- Layout arithmetic checks: pads place flags@0x34, element_array@0x134 ([u8;0x60]), refcount ptrs @0x1a4/0x1a8/0x1ac, field_0x1b4, list_head@0x1bc, header words @0x1dc/0x1e0/0x1e4/0x1e8, size 0x1ec. All new named fields before 0x1b4 occupy former pad bytes; fields after 0x1b4 occupy the extension region. NO existing field moves: field_0x1b4 stays u32 @0x1b4; Default (mem::zeroed) and the field_0x1b4()/set_field_0x1b4 accessors are untouched by the diff.
- The ONLY flipped-site edit in the diff is in acc4_tests::npc_unsigned_dword_field: size assertion 0x1b8 -> 0x1ec. Its offset assertion (0x1b4) and value assertions (3_735_928_559 read/write) are unchanged context lines ✓.
- Flipped-row census for TesNpcState in the committed file: (a) acc4_tests::npc_unsigned_dword_field — the disclosed site above; (b) gen_setters_tests::tesnpcstate_setters — exercises set_field_0x1b4 + field_0x1b4 + offset 0x1b4 only, no size assertion, untouched by the diff and unaffected by growth; (c) the new fam4_m3 tests. No other site references TesNpcState. None regressed (FIN record: post-edit suite 391/0 = baseline 385 + 6, consistent with this census).

## Tests audit — PASS
mod fam4_m3_dtor_tests, exactly 6 tests, pinning canon behaviour:
- npc_state_layout_growth: size 0x1ec + every named offset incl. field_0x1b4 unchanged.
- destroy_full_trace_order: event order [helper, remove, ni_free, drain, decref×3, element×4, base]; table words observed already-restored inside the helper hook and still present after; remove receives the caller global-list value; ni_free receives the planted buffer; drain address == base+0x1bc; decref values in 0x1ac,0x1a8,0x1a4 order; no-zero-store assertions over header words, refcount slots, list_head, field_0x1b4.
- destroy_flags_gate_clear_skips_remove: flags = !4 (all bits but bit 2) — remove absent, all other events present in order.
- destroy_ni_free_unconditional_zero_buffer_after_table_store: buffer = 0, ni_free still called with 0, and a dedicated observing hook reads +0x1dc DURING the call and finds header_table_word already stored (store-before-call observed, not assumed).
- destroy_refcount_null_slots_skipped_without_zero_stores: middle slot zero → only the two non-zero values released, in canon order; slot bytes asserted unwritten.
- destroy_element_dtor_reverse_order_exact_addresses: element addresses == base+0x134 + {0x48,0x30,0x18,0x00}; base event last.

## Naming / hygiene — PASS
Naming grep over the diff's added lines for FUN_ / DAT_ / Cls_ / GlobalObjectO2 / ?? : NONE FOUND. All new identifiers are descriptive (TesNpcTeardownHooks, remove_from_global_list, ni_free, drain_list_head, element_dtor, base_teardown, array_header_*, refcount_ptr_*).

## Notes
- The ledger canon trace recording only steps 2–3 (RP-4) was NOT used as the standard; all verdicts above rest on this lane's own disassembly of the binary.
- Hook abstraction seams (caller-supplied table words / global list / header table word; decref and ni_free as hooks) follow the established family-4 precedent and preserve every canon-observable order, gate, argument value and width checked above.

## Verdict: PASS — no diverging element found.
