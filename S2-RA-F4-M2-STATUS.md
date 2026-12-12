# S2-RA-F4-M2 — Independent re-audit (READ-ONLY) — COMPLETE

Lane: S2-RA-F4-M2 (VM re-audit, family #4 slice M2)
Subject commit: b7affe2503ba79b282e0a3fb4e52d79ee23beeed on port/s2-w74 (base b373511)
Rows: ledger-S023 line 191 (canon 0x00bc9ce0 ArchiveFile dtor), ledger-G022 line 53 (canon 0x007e55c0 DetailedActorPathHandler dtor)
Method: binary governs. Exe verified MD5 cca1519163124089e768cfe336c416a5 (p12-3-scratch/Fallout3.exe); both dtors + 0x6c8220 disassembled by this lane (objdump). Port diff fetched via ssh-pc.sh `git show`; both files re-fetched at b7affe2 and hashed locally.

## Verdicts
- **S023:191 ArchiveFile dtor — PASS**
- **G022:53 DetailedActorPathHandler dtor — PASS**

## Provenance / confinement
- ls-tree at b7affe2: archive_accessors.rs blob 92710e465eee62528f8fb02c75344a927edf8424, path_handler.rs blob 63f049218a13ad499a0f4aae629a36fb69c44f5a. Local `git hash-object` of the re-fetched file contents reproduces both SHAs exactly ✓.
- `git show --stat`: exactly the 2 named files, +453/−3 ✓ confined.
- Naming grep on the diff for FUN_/DAT_/Cls_/GlobalObjectO2/?? mangled names: no matches ✓.
- Usage census (own `git grep` at b7affe2): ArchiveFileState and DetailedActorPathHandlerState occur ONLY in their home files (24 hits each, all in-file) — the lane's "no usages outside home files" claim verified; the only flipped-site change is the one disclosed size assertion.

## Binary record (this lane's disassembly)

### 0x00bc9ce0 ArchiveFile dtor
1. `mov [esi], 0xea82b4` — vtable write @+0x00.
2. `mov eax,[esi+0x20]; test; je skip` → call 0x86ba60 (memory-manager free, ecx=0x1090a78); then at 0xbc9d29 `mov [esi+0x20],0` — UNCONDITIONAL (outside the branch).
3. `mov byte [esi+0x2c],0` — unconditional.
4. `mov eax,[esi+0x158]; test; je end` → edi = ptr+0x158; InterlockedDecrement via [0xd9b064] on edi+4 (= ptr+0x15c); if result 0: edx=[edi] (sub-object vtable), call [edx+0x04] with ecx=edi (deleting call on the sub-object at ptr+0x158). NO store to [esi+0x158] anywhere in the body.
5. `call 0xbcd9b0` — base teardown, LAST.

### 0x007e55c0 DetailedActorPathHandler dtor
1. `mov [esi], 0xe1ea8c` — vtable write @+0x00.
2. edi=[esi+0x0c]; if non-null: InterlockedDecrement(ptr+4) via [0xd9b064]; on zero call [vtable+0x04]; then `mov [esi+0x0c],0` at 0x7e5618 — INSIDE the non-null branch (null path jumps to 0x7e561f, past the store).
3. Same pattern for [esi+0x10], zero store inside branch at 0x7e5639.
4. edi = esi+0x58; `call 0x6c8220`; `call 0x6c8220` again with ecx=edi unchanged — list-head destroy TWICE on the same head.
5. `call 0x7e1060` — base teardown, LAST.

### 0x6c8220 list-head destroy shape
Head {data @+0x00, next @+0x04}: loop reads [head+4], unlinks node (node.next=0), recursively drains each node, frees nodes via 0x86ba60, and finally `mov [head],0` (data word zeroed). Matches the disclosed head model.

## Element-by-element — S023:191 ArchiveFile (port: archive_accessors.rs)

Layout: old pad 340B + field_0x154 → 0x158. New: _pad 0x20, `buffer: usize` @0x20, pad 4, `loaded: u8` @0x2c, pad 0x127, `field_0x154: i32` @0x154 (offset/value unchanged), `sub_object: usize` @0x158 → size 0x160.
- Growth 0x158→0x160 is exactly the +0x158 pointer word (8B pointer-width) with alignment; NO other member moved (layout test pins offsets 0x20/0x2c/0x154/0x158 and size 0x160) ✓.
- Flipped site: the diff's only change to the pre-existing `archive_file_field` test is the size assertion 0x158→0x160; its offset/value assertions are untouched ✓ (verified in the diff).

Destroy (`ArchiveFileState::destroy`, hooks struct ArchiveFileTeardownHooks):
1. Table word written inline from caller-supplied `own_vtable` (F4-1b precedent) ✓ position 1.
2. `if buffer != 0 { free_buffer(buffer) }` then `buffer = 0` OUTSIDE the branch — unconditional zero ✓; free is exactly one hook at its canon position.
3. `loaded = 0` inline, unconditional ✓.
4. `if sub_object != 0 { release_refcounted(sub_object + 0x158) }` — the hook receives the sub-object address (pointed-to object + 0x158), exactly canon's edi; the hook contract (decrement count just past the table word; on zero run the deleting teardown via table[+1]) reproduces the canon decref pattern under the port's pointer-width convention. NO assignment to `sub_object` — no zero store ✓.
5. `destroy_base(state)` — exactly one hook, LAST ✓ (canon base 0xbcd9b0 as hook per prep B4 / F4-1b precedent: every canon side effect is either inline or exactly one hook at its canon position — satisfied: 3 hooks total, each at its canon position).
- Width seam: buffer/sub_object/table word are pointer-width `usize`, disclosed in field and destroy doc comments (modernization layer) ✓ code matches disclosure.

Tests (mod fam4_m2_dtor_tests, 4): full_order pins event order [free_buffer, release_refcounted, delete_sub_object, base], freed pointer value, buffer=0, loaded=0, sub_object PRESERVED (no-zero-store), field_0x154 preserved, refcount driven 1→0 with deleting call; refcount_survives pins count 2→1 with NO deleting call and no delete event; null_members pins only [base] fires while loaded is still cleared; layout pins size/offsets. The test fake implements the real decref pattern (count past the pointer-width table word at owner+0x160, deleting entry from the table) — expectations are trace-derived, not self-consistent-only ✓.

## Element-by-element — G022:53 DetailedActorPathHandler (port: path_handler.rs)

Layout: members named inside existing pads — `refcount_ptr_0x0c: u32` @0x0c, `refcount_ptr_0x10: u32` @0x10, pad 0x44, `list_head_0x58: [u32; 2]` @0x58; field_0x60/field_0xde untouched; size stays 0xe0 ✓ (layout test pins all offsets + size).

Destroy (`DetailedActorPathHandlerState::destroy`, hooks struct DetailedActorPathHandlerTeardownHooks):
1. Table word written inline from caller-supplied `own_vtable` ✓.
2. `if refcount_ptr_0x0c != 0 { release_refcounted(value as *mut u8); refcount_ptr_0x0c = 0; }` — zero store INSIDE the non-null branch ✓; hook receives the stored value widened, as disclosed.
3. Identical for +0x10 ✓.
4. `head = state+0x58; destroy_list_head(head); destroy_list_head(head);` — drain hook called TWICE on the SAME head address ✓.
5. `destroy_base(state)` — caller-supplied hook, LAST. The port does NOT wire any direct call into another port destroy: destroy_base is a plain fn-pointer field and no ActorPathHandler/MobileObject destroy is referenced — correct, since base row G022:14 is HELD ✓.
- Width seams: refcount pointers kept at canon 32-bit `u32` (adjacent dwords — widening would overlap) and the list head is the two canon words `[u32; 2]`, both disclosed in field doc comments ✓ code matches disclosure. (Only the table word is pointer-width, per port precedent.)

Tests (mod fam4_m2_dtor_tests, 4): full_order pins event order [release/delete +0x0c, release/delete +0x10, list_drain, list_drain, base], DRAIN_HEADS == [head_addr, head_addr] (same head twice), both members zeroed, proven fields field_0x60/field_0xde preserved, table word written; survives_and_null_skipped pins count 2→1 with no delete event, the null +0x10 skipped, and the +0x0c zero store having run inside its branch; null_pointers pins [list_drain, list_drain, base] only; layout pins size 0xe0 and offsets 0x0c/0x10/0x58/0x60/0xde ✓. (The Detailed test fake models the decref bookkeeping in a registry keyed by the stored 32-bit values — appropriate given the disclosed 32-bit member width; the production hook contract documents the full canon pattern.)

## Notes
- FIN's disclosed interim test-fake crash and its fix are consistent with the shipped fake (count stored past the pointer-width table word at owner+0x160); production destroy was not implicated and matches the binary.
- No FAIL elements found; no diverging input class to name. READ-ONLY lane: no code or ledger edits made.
