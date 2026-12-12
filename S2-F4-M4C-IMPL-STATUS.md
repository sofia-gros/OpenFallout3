# S2-F4-M4C-IMPL — STATUS: DONE (471/0, commit e9bd36b231d5e58f1bc0a0c6eab7f22c981b1bc6 on port/s2-w80, local only, NO PUSH)

Lane: S2-F4-M4C-IMPL (PC implementation, family #4 slice M4c: G013:266 0x005d8c80 + S013:341 0x00613740 + S024:339 0x00bf5510).
Worktree (to create): A:\Project\openfo3-s2-w80, branch port/s2-w80 at base 185d1ec47aca052620965cd848611b46c4a4e103 (M4b commit). NO PUSH.
Exe verified: MD5 cca1519163124089e768cfe336c416a5 ✓ (p12-3-scratch/Fallout3.exe).

## Binary re-verification (instruction-by-instruction, prep dumps re-read; BINARY governs)
### G013 (0x005d8c80) — prep A1 CONFIRMED in full
1. ptr @+0x54: if != 0, thiscall 0x5b84d0(ptr, 0) — stack arg 0 (push ebx=0) verified.
2. ptr @+0x58: if != 0, call 0x5c3220(ptr); then free(ptr) via memory manager 0x86ba60 (manager ecx=0x1090a78).
3. Header @+0x44: table := 0xdd8fd0 (unconditional); if buffer @+0x48 != 0: call [0xdd8fd8] (header, buffer); zero buffer/capacity/size.
4. Header @+0x34: table := 0xe00d68; if buffer @+0x38 != 0: call [0xe00d70]; zeros.
5. Header @+0x24: table := 0xe00d68; if buffer @+0x28 != 0: call [0xe00d70]; zeros.
Order 0x44 -> 0x34 -> 0x24 ✓. No other effects; body ends ret at 0x5d8d63.

### S013 (0x00613740) — prep A4 CONFIRMED, with conditional-zero nuance
1. `subl $1, 0x10757a8` — global counter decrement is INLINE (no call); model as counter hook at this position.
2. call 0x613220(this) (ecx=this).
3. Header @+0x34 release via CURRENT table: buffer @+0x38; if != 0: call table[+8](header, buffer), then zero buffer(+0x38)/capacity(+0x40)/size(+0x3c). NO table reset. (Zeros are inside the non-null branch, as in destroy_buffer.)
4. Parent @+0x00: if != 0: manager ecx=[0x116d138], call 0x427340(parent, 0). Then re-read parent: if != 0: InterlockedDecrement(parent+0x08) via [0xd9b064]; if result==0 (and parent!=0): call parent->vtable[+0x00](parent, 1). Then store 0 @+0x00 (reached only on the non-null path).
5. Header @+0x34 AGAIN: table := 0xdb72c8 (unconditional); buffer now 0 so release via [0xdb72d0] + zeros are skipped (no-op).
6. call 0x611fe0(this+0x24). 7. call 0x611f70(this+0x14).
8. Header @+0x04: table := 0xe02d2c; if buffer @+0x08 != 0: call [0xe02d34]; zeros.
9. Trailing: re-read @+0x00 (now 0) -> decref pattern skipped entirely; NO zero store in this block. No-op, modelled explicitly.

### S024 (0x00bf5510) — prep A8 CONFIRMED with one store-order deviation
1. free([0x11796fc]) via 0x86ba60 — UNCONDITIONAL (no null test) ✓. Then zero stores IN THIS ORDER: [0x1179700]=0 first, then [0x11796fc]=0.
2. call 0xbf3cf0(this).
3. free(ptr @+0x04) via 0x86ba60 — UNCONDITIONAL ✓. (No zero store to +0x04 in the body.)
4. Header @+0x44: table := 0xeaa428; if buffer @+0x48 != 0: call [0xeaa430]; zeros.
5. ptr @+0x3c: if != 0 free via 0x86ba60. Then unconditional stores IN THIS ORDER: +0x3c dword=0, +0x42 word=0, +0x40 word=0. ⚠ DEVIATION vs prep/brief listing (+0x3c, +0x40, +0x42): binary store order is +0x3c, +0x42, +0x40 (0xbf55b9 dword, 0xbf55bc word @+0x42, 0xbf55c0 word @+0x40). Widths confirmed: +0x3c is 32-bit, +0x40/+0x42 are 16-bit (`66 89`).
6. Vector-dtor-iterator 0xc00799(array=this+0x0c, count=4, elem_size=8, dtor=0x424aa0) — args pushed (dtor, 8, 4, ptr). Iteration DIRECTION: verifying from iterator body 0xc00799 itself next (see below).

### Iterator 0xc00799 direction — VERIFIED from its own body (own objdump of the verified exe)
Args (ebp): +0x08 array, +0x0c element size, +0x10 count, +0x14 dtor. Body: ptr = array + count*size; loop { count--; if count < 0 stop; ptr -= size; call dtor(ptr) }. => REVERSE order: elements 3, 2, 1, 0 for S024. Same behaviour as the TESNPC precedent.

## SLOT-WIDTH TABLE (Window 60 gate — recorded BEFORE coding)
Header words follow the established BsSimpleArrayHeader model widths (vtable word pointer-width in the model, buffer pointer, size u32, capacity u32) — same as M4a/M4b. Canon dwords carrying pointer VALUES with no narrower live neighbour are modelled as the model's pointer fields (CombatGroup precedent). Canon dwords WITH live narrower neighbours are accessed at exact canon width.

| Object | Slot | Canon width | Port access | Neighbours |
|---|---|---|---|---|
| G013 | owned ptr @+0x54 | dword load | *mut u8 field (value only) | header_0x44 capacity @+0x50 / ptr @+0x58 |
| G013 | owned ptr @+0x58 | dword load | *mut u8 field (value only) | ptr @+0x54 / end of object 0x5c |
| G013 | headers @+0x24/+0x34/+0x44 (words +0x00/+0x04/+0x08/+0x0c each) | dword each | BsSimpleArrayHeader model via destroy_buffer | adjacent headers / ptr @+0x54 |
| S013 | parent ptr @+0x00 | dword load/store 0 | *mut u8 field | header_0x04 @+0x04 |
| S013 | parent refcount @parent+0x08; deleting call parent->vtable[+0x00] arg 1 | dword decrement | inside the caller-supplied parent-release entry (fn(*mut u8)) | target object's own words |
| S013 | headers @+0x04 / @+0x34 | dword each | BsSimpleArrayHeader model; @+0x34 pass 1 via release_header_buffer_through_table (current table), pass 2 + @+0x04 via table reset + same helper | parent @+0x00 / members |
| S013 | members @+0x14 / @+0x24 | 0x10 bytes each, address only | [u8; 0x10] opaque; address handed to member hooks | header_0x04 / header_0x34 |
| S024 | global words 0x11796fc (buffer) / 0x1179700 | dword each | buffer value passed in as a *mut u8 parameter and freed via the shared free entry; both zero stores modelled by the zero_globals hook | globals, not members |
| S024 | file ptr @+0x04 | dword load | *mut u8 field (value only; never zeroed by the body) | reserved @+0x00 / elements @+0x0c |
| S024 | elements @+0x0c | 4 x 8 bytes opaque | [u8; 0x20]; element address handed to the element hook, REVERSE order | file ptr / reserved @+0x2c |
| S024 | ptr @+0x3c | **dword** with live word neighbours | **u32 value**; freed via free entry when != 0, then stored 0 at u32 width | reserved @+0x3b / word @+0x40 |
| S024 | field @+0x40 | **word (16-bit store `66 89`)** | **u16**, stored 0 at exactly u16 width | dword @+0x3c / word @+0x42 |
| S024 | field @+0x42 | **word (16-bit store `66 89`)** | **u16**, stored 0 at exactly u16 width | word @+0x40 / header_0x44 @+0x44 |
| S024 | header @+0x44 | dword each | BsSimpleArrayHeader model via destroy_buffer | word @+0x42 |

## Modelling notes
- G013 headers use destroy_buffer + caller free entry (M4b seam precedent: canon releases via the new table's [+8]; the port abstraction substitutes the free entry).
- S013 has NO memory-manager free call in its body, so its destroy takes no free entry: header releases go through the real table entries via the existing release_header_buffer_through_table helper (CompoundFrustum precedent), with fake tables in tests.
- S024 stores at +0x3c/+0x42/+0x40 run in binary order 0x3c, 0x42, 0x40 (deviation from prep listing, recorded above).

## Stages
- [x] Design record (A1/A4/A8) + slice row M4c read; disasm dumps re-read instruction-by-instruction.
- [x] Iterator 0xc00799 direction verification: REVERSE.
- [x] SLOT-WIDTH TABLE (above, before coding).
- [x] PC worktree w80 created at 185d1ec (local clone from w79, branch port/s2-w80, origin re-pointed, git identity set). A: free ~101 GiB, C: free ~32 GiB before work.
- [x] Baseline measured on PC (w80, private target dir target-m4c): **462 passed / 0 failed** — matches the M4b reference. Pre-stated post-edit expectation: **471 passed / 0 failed** (462 + 9 new tests: OwnedPair 3 + ParentLinked 3 + IconSet 3).
- [x] Implementation: append-only in crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs (+955 lines, 0 deletions; existing functions byte-identical — git diff confirms pure insertion). New: `OwnedPairObjectState`/`OwnedPairTableWords`/`OwnedPairTeardownHooks`/`destroy_owned_pair_object` (G013), `ParentLinkedObjectState`/`ParentLinkedTableWords`/`ParentLinkedTeardownHooks`/`destroy_parent_linked_object` (S013), `IconSetObjectState`/`IconSetTeardownHooks`/`destroy_icon_set_object` (S024), + test module fam4_m4c_dtor_tests (9 tests, all name-verified passing).
- [x] Final run: **471 passed / 0 failed** = pre-stated expectation exactly. Commit e9bd36b231d5e58f1bc0a0c6eab7f22c981b1bc6 on port/s2-w80 (local only), tree clean, private target dir target-m4c deleted after the final run.
- PC free space after cleanup: A: 108,841,512,960 bytes (~101.4 GiB), C: 34,610,778,112 bytes (~32.2 GiB) — both above the 30 GB floor.

## Canon element maps (binary-verified; port construct per step)
### G013 (0x005d8c80) -> OwnedPairObjectState / destroy_owned_pair_object
1. ptr @+0x54 non-null -> call_first_pointer hook (arg 0 pinned). 2. ptr @+0x58 non-null -> destroy_second_pointer hook, then free entry. 3-5. header_0x44/0x34/0x24 .destroy_buffer(table, free) in that order. Pointer slots never written (asserted).
### S013 (0x00613740) -> ParentLinkedObjectState / destroy_parent_linked_object
1. decrement_global_counter hook. 2. run_helper hook. 3. release_header_buffer_through_table(header_0x34) — current-table release, no reset. 4. parent non-null -> unregister_parent(parent, 0), release_parent(parent), parent_ptr = null. 5. header_0x34.vtable = new table; release_header_buffer_through_table again (no-op, asserted: new-table entry never fires). 6. destroy_member_0x24(member addr). 7. destroy_member_0x14. 8. header_0x04.vtable = table; release through new table entry. 9. Trailing re-read of parent slot: release position kept explicit, always a no-op (asserted: exactly one release_parent event in the full-order test).
### S024 (0x00bf5510) -> IconSetObjectState / destroy_icon_set_object
1. free(global_buffer param) unconditional (free:0 asserted when null), then zero_global_words hook. 2. run_helper hook. 3. free(file_ptr) unconditional; slot never written (asserted). 4. header_0x44.destroy_buffer(table, free). 5. ptr_0x3c (u32) non-zero -> free(value); then stores in binary order: ptr_0x3c = 0 (u32), field_0x42 = 0 (u16), field_0x40 = 0 (u16) — unconditional, neighbour preservation asserted byte-exactly at field level. 6. destroy_element hook over elements_0x0c in REVERSE order (3,2,1,0), 8-byte stride (asserted by address).

## Prep-vs-binary deviations (BINARY governed; feed the repair programme)
1. **S024 zero-store order**: prep/brief list +0x3c, +0x40, +0x42; the binary stores +0x3c (dword, 0xbf55b9), then +0x42 (word, 0xbf55bc), then +0x40 (word, 0xbf55c0). Implemented and documented in binary order. (Distinct offsets, so final state is identical; order recorded for trace fidelity.)
2. No other deviations: G013 and S013 matched prep A1/A4 in every step, argument and gate, including the S013 inline counter decrement (an instruction, not a call — modelled as the counter hook), the parent refcount at parent+0x08 with the deleting call via vtable[+0x00] arg 1, and the S024 unconditional frees of the global buffer word and the file pointer. S024's global zero stores run 0x1179700 before 0x11796fc (inside the single zero hook).

## Seams disclosed
1. G013 header releases use this file's established destroy_buffer abstraction (caller-supplied table word + free entry) — the M4a/M4b seam: canon releases via each new table's [+8] entry; the abstraction substitutes the free entry.
2. S013 takes NO free entry: its body contains no memory-manager free call, so its header releases go through the real table entries via the existing release_header_buffer_through_table helper (CompoundFrustum precedent), with fake tables in tests. Its header_0x34 second pass and header_0x04 use reset + that helper, not destroy_buffer.
3. The S013 parent release is a caller-supplied entry carrying the whole canon pattern (interlocked decrement at parent+0x08; deleting call via parent vtable[+0x00] with arg 1 when the count reaches zero), documented on ParentRefCountReleaseFn; the destroy invokes it only for a non-null parent and performs the slot's zero store itself at the canon position.
4. The S024 global buffer is not a member: its current value is passed into the destroy as a parameter and freed through the shared free entry; the two global zero stores are one hook (zero_global_words) at the canon position.
5. S024 ptr_0x3c is modelled as a u32 value (canon dword with live word neighbours at +0x40/+0x42, per the slot-width rule), not a pointer-typed field; the free entry receives the value as a pointer when non-zero.
6. S013's parent block collapses canon's two reads of the parent slot (unregister gate, then decref gate) into one non-null check: nothing in the body writes the slot between the reads, so the traces coincide.
