# S2-F4-MODEL-PREP — STATUS: DONE (VM read-only design prep)

Lane: S2-F4-MODEL-PREP. Scope: design records for the 24 MODEL-PARTIAL family-#4 destructor rows only. Read-only: no code edits, no ledger edits.
Evidence base: census TSV + fam4_core.json ledger traces (step2-scratch-f4-model-prep/traces_full.txt), port sources at int6 commit **31ec5b8188b5dd20ceebcb710fdfdaef8437d621** (fetched via ssh-pc.sh `git show`, saved in step2-scratch-f4-model-prep/port31/; note int6 HEAD has since moved to b3735111 — all shape claims are at the pinned commit), and my own spot disassembly of all 24 dtors from the verified exe copy (MD5 cca1519163124089e768cfe336c416a5, p12-3-scratch/Fallout3.exe; dumps in step2-scratch-f4-model-prep/disasm/).
Machine-readable slice plan: step2-scratch-f4-model-prep/slice_table.tsv.

## Conventions used in every record
- Pattern = F4-1b precedent (S2-RA-F4-1B / S2-GEN-F4-1B-FIN): an explicit `destroy` function beside the state struct; every external effect is ONE caller-supplied hook in a `XxxTeardownHooks` struct, invoked at its exact canon position; table words and release entries are caller-supplied parameters; proven scalar fields are never widened/narrowed except where the dtor itself proves a different shape (flagged per row).
- FUN_006c8220 is now identified from the binary: the intrusive list-head destroy. Head layout {data @+0x00, next @+0x04}; it pops nodes forward, recursively drains each node's own sub-head, frees each node via the memory manager (0x86ba60), and finally zeroes head.data. A port list-head model is {data: usize, next: *mut Node} with this exact drain.
- FUN_0047fd30 = refcount-release helper (DecRefCount on target, free via memory manager when it reaches zero) — appears as a hook in several records below.
- "decref pattern" = InterlockedDecrement(ptr+0x04); if result 0, call ptr->vtable[+0x04] (the target's deleting teardown). No zero store to the member unless the binary shows one.

---

## A. The 8 BSSimpleArray<T> rows — containing-object teardowns

The port model today (bs_simple_array_dtors.rs @31ec5b81): `BsSimpleArrayHeader`/`BSSimpleArray<T>` {vtable @0, buffer @+4, size @+8, capacity @+12} + `destroy_buffer` (vtable reset; if buffer: free via caller entry; zero buffer, capacity, size — in that order) + a 73-owner registry + `destroy_member_then_base_simple_array` + `destroy_simple_array_with_element_destructor` (both F4-1b). Registry has entries for GroupMemberData, CombatGroupCluster*, ButtonIcon elements and `char` (body=false, scalar-deleting=true); NO entries for TESObjectREFR*, NavMeshPtr, unsigned int, FunctionOp. None of the 8 rows is the shared body; each needs a containing-object state + destroy beside the array model. No flipped row's behaviour changes: all 8 add NEW state structs; destroy_buffer and the registry are reused unchanged.

### A1. G013:266 (005d8c80) — unidentified containing object, element TESObjectREFR*
Canon teardown (binary order; trace recorded only steps 1–2 — see RP-1):
1. ptr @+0x54 ("location"): if non-null, call FUN_005b84d0(ptr, 0).
2. ptr @+0x58 ("bounds"): if non-null, call FUN_005c3220(ptr), then free(ptr) via memory manager.
3. Embedded array header @+0x44: destroy_buffer, own table 0xdd8fd0, release entry read from new table [+8].
4. Embedded array header @+0x34: destroy_buffer, table 0xe00d68, release via table [+8].
5. Embedded array header @+0x24: destroy_buffer, table 0xe00d68, release via table [+8].
Port today: no containing-object type exists. Minimal model: new state (size ≥0x5c) {owned_ptr_0x54, owned_ptr_0x58, header_0x44, header_0x34, header_0x24 as BsSimpleArrayHeader} + destroy with hooks {call_location(ptr), destroy_bounds(ptr)} + the shared free entry; steps 3–5 call the existing destroy_buffer. Interaction: none (new type).

### A2. G014:336 (005ff110) — CellOwner (object IS a BSSimpleArray<char,1024> header)
Canon teardown (binary = trace ✓):
1. For i in 0..size (@+0x08), forward: cell = buffer (@+0x04)[i]; if cell non-null: destroy_buffer on the array header embedded at cell+0x04 (table 0xe022b8, release via its table [+8], zero order buffer/capacity/size), then free(cell) via memory manager.
2. Own destroy_buffer: table reset 0xe022a4; if buffer non-null free via table [+8] (0xe022ac); zero buffer, capacity, size.
Minimal model: reuse `destroy_simple_array_with_element_destructor` shape with a bespoke element destructor (destroy_buffer at element+0x04, then free element) — one new destroy fn beside the model, element header offset +0x04 documented. Registry note: the existing `char` entry (body=false) stays as-is; this row is the containing body it points around. Interaction: none.

### A3. G348:185 (0041ca00) — NavMeshPtr array object (object IS the header)
Canon teardown (binary): vtable reset 0xdb5c04 @+0x00; if buffer @+0x04 non-null: (a) FUN_00415f50(this, count @+0x08) — release-items pass over the elements; (b) call table[+8] (read from the NEW table word) with (this, buffer) — the per-object release entry; then zero +0x04, +0x0c, +0x08. Trace's "m_items/m_uiItemCount/m_pRayCursor" are the header's own words (buffer @+4, size @+8, capacity @+12) — see RP-10.
Minimal model: a distinct destroy fn for this owner beside the model (NOT destroy_buffer: it has the extra element-release pass and takes its release entry from the table, not a caller free fn — caller supplies own_vtable + a release_items hook). Interaction: none (new fn; destroy_buffer untouched).

### A4. S013:341 (00613740) — unidentified object, element unsigned int
Canon teardown (binary order; trace partial — RP-9):
1. Global counter DAT_010757a8 -= 1 (hook: global counter decrement).
2. FUN_00613220(this) — helper hook.
3. Array header @+0x34 ("last"): buffer @+0x38 released via the header's CURRENT table [+8]; zero +0x38, +0x40, +0x3c. (No table reset yet.)
4. Parent pointer @+0x00: if non-null: DAT_0116d138->FUN_00427340(parent, 0) (manager unregister hook); then decref pattern on parent (refcount at parent+0x08, deleting call parent->vtable[+0x00] with arg 1); store 0 @+0x00.
5. Array header @+0x34 again: table reset 0xdb72c8; conditional release via [0xdb72d0] (no-op, buffer already zeroed); zero stores repeat.
6. Member teardown FUN_00611fe0(this+0x24) — hook.
7. Member teardown FUN_00611f70(this+0x14) — hook.
8. Array header @+0x04: table reset 0xe02d2c; if buffer @+0x08 release via [0xe02d34]; zero +0x08, +0x10, +0x0c.
9. Trailing: re-read @+0x00 (now null) — the parent member's own decref position; no-op. Model it as the member-destroy step so the ordering is explicit.
Minimal model: new state (size ≥0x44) {parent_ptr @0x00, header_0x04, member_0x14, member_0x24, header_0x34} + destroy with hooks {counter_dec, helper_0x613220, manager_unregister, member_0x24_destroy, member_0x14_destroy} + shared free/decref entries. Interaction: none (new type).

### A5. S020:33 (007a1b90) — two-array object (base of the CombatGroup object, A6)
Canon teardown (binary; ledger trace is EMPTY — RP-5): array header @+0x28 destroy_buffer (table 0xe1a6b0, release via [0xe1a6b8], zero +0x2c/+0x34/+0x30), then array header @+0x18 destroy_buffer (same table/release). No own vtable reset (non-virtual). Object size ≥0x38.
Minimal model: new state {header_0x18, header_0x28} + destroy calling existing destroy_buffer twice in binary order. This is a sibling of F4-1b's flipped G021:42 two-array destroy (`destroy_member_then_base_simple_array`) but NOT the same function: here both headers share one table word and there is no member/base distinction — write a separate small destroy; do not overload the flipped one. Interaction: none if kept separate (flagged in the slice table).

### A6. S020:60 (007a3a90) — CombatGroup object, element CombatGroupCluster*
Canon teardown (binary; trace recorded only steps 1–4 — RP-6):
1. arr @+0x08 (buffer @+0x0c, size @+0x10): for each element, hook DAT_0108c988->FUN_007a8340(this, element).
2. arr @+0x18 (buffer @+0x1c, size @+0x20): for each element, hook DAT_0108c988->FUN_00634f80(this, element).
3. arr @+0x138 (buffer @+0x13c, size @+0x140): for each element block, free(block) via memory manager.
4. FUN_007a20e0(this, 1) — helper hook.
5. INTERLEAVED tail (SEH states descend 7..0, MSVC reverse member order): decref @+0x158 → destroy_buffer header @+0x138 (table 0xe1a67c, release [0xe1a684]) → decref @+0x130 → destroy_buffer member @+0x120 (table 0xe1a668, release [0xe1a670]) → destroy_buffer member @+0x110 (table 0xe1a69c, release [0xe1a6a4]) → decref @+0xd4 → destroy_buffer header @+0x18 (table 0xe1a654, release [0xe1a65c]) → destroy_buffer header @+0x08 (table 0xe1a640, release [0xe1a648]). Members @+0x110/+0x120 are themselves array headers, NOT opaque-hook teardowns.
6. There is NO call to 0x7a7070 in body 0x007a3a90 and NO base call to 0x7a1b90; both calls live in the neighbouring body at 0x7a3ca0 (a ctor/reset-shaped body), which the original A6 conflated with this destructor. Header @+0x18 here uses table 0xe1a654, not the base's 0xe1a6b0, and header @+0x28 is never touched by this body.
Minimal model: new state (size ≥0x15c) with the three headers as BsSimpleArrayHeader, three refcount ptrs, two opaque members; destroy with per-array element hooks (the two manager callbacks are distinct hooks — do not merge). Base hook = A5 destroy (same slice M4b, A5 lands in M4a first). Interaction: none (new type).

### A7. S021:169 (00aa8280) — BSCompoundFrustum (two BSSimpleArray<FunctionOp,1024> members)
Canon teardown (binary order; trace's "a.RemoveAll(); b.RemoveAll()" compresses it — RP-11): header A @+0x04: release buffer @+0x08 via A's CURRENT table [+8], zero +0x08/+0x10/+0x0c; header B @+0x14: release buffer @+0x18 via B's table [+8], zero +0x18/+0x20/+0x1c; B table reset 0xe89ebc; (conditional re-release, no-op); A table reset 0xe89ed0; (conditional re-release, no-op). The prep table's vtbl_reset 0xe89ebc belongs to member B, not to the object (the object has no own table store in this body). +0x00 dword is untouched by the dtor.
Minimal model: new state {header_a @+0x04, header_b @+0x14} (size ≥0x24) + destroy reproducing the interleaved order exactly (release A, release B, reset B, reset A) using destroy_buffer's zeroing order per header. Interaction: none (new type).

### A8. S024:339 (00bf5510) — unidentified object, element ButtonIcon (icon-manager-shaped)
Canon teardown (binary order; trace partial — RP-7):
1. free(global DAT_011796fc) via memory manager — UNCONDITIONAL call; then DAT_01179700 = 0; DAT_011796fc = 0. (Global-state hooks, in this position.)
2. FUN_00bf3cf0(this) — helper hook.
3. free(ptr @+0x04, "file") via memory manager — unconditional.
4. Array header @+0x44: table reset 0xeaa428; if buffer @+0x48 release via [0xeaa430]; zero +0x48/+0x50/+0x4c.
5. ptr @+0x3c: if non-null free via memory manager; then zero stores IN BINARY ORDER: +0x3c (dword, 0xbf55b9), +0x42 (word, 0xbf55bc), +0x40 (word, 0xbf55c0) — unconditional stores. (The earlier listing +0x3c, +0x40, +0x42 was the prep/brief order, not the binary's; corrected per S2-F4-M4C-IMPL + S2-REPAIR-ROUND2-PREP disassembly.)
6. Vector-dtor-iterator teardown (FUN_00c00799) over the element array @+0x0c: 4 elements × 8 bytes, element dtor FUN_00424aa0 (hook).
Minimal model: new state (size ≥0x54) {file_ptr @+0x04, elements_0x0c [4 × 8B opaque], ptr_0x3c, header_0x44} + destroy with hooks {free_global_buffer + zero_globals (one hook at position 1), helper_0xbf3cf0, element_dtor}. Interaction: none (new type).

---

## B. Form / archive family

### B1. S003:436 (00455a70) — TESForm / TesFormBase — ⚠ RULING ITEM R-1
Canon teardown (binary order):
1. Vtable reset 0xdbd194 @+0x00.
2. FUN_004552a0(this) — hook (form-type-specific pre-teardown).
3. List-head destroy (FUN_006c8220) on the head @+0x10.
4. If flags @+0x08 bit 14 == 0 and global TES object DAT_01079ca4 non-null: hook remove_from_form_map(this, 0) = FUN_006dcd50, then hook FUN_006ddfb0(this).
5. If flags bit 14 == 0 and global DAT_01079858 non-null: hook FUN_006ce6f0(this).
6. Global counter DAT_0106dd10 -= 1; if it becomes 0: hook FUN_00455200().
7. List-head destroy (FUN_006c8220) on @+0x10 AGAIN (second invocation; idempotent after step 3 — binary fact, see RP-13).
Port today: TesFormBase (tes_form.rs:29) {form_type @+0x04 u8, flags @+0x08 u32, form_id @+0x0c u32, field_10 @+0x10 u32, field_14 @+0x14 u32}. The dtor proves +0x10/+0x14 are an intrusive list head {data @+0x10, next @+0x14} — the SAME words the flipped ctor rows use: the ctor stores the file's resolved list-entry value into field_10 (tes_form.rs:78, `base.field_10 = file.effective_form_list_entry()`) and flipped tests assert `field_10()` returns stored u32 values (0x1000, 0x2000).
Minimal faithful change: add `TesFormBase::destroy` beside the struct with hooks {pre_teardown, remove_from_form_map, remove_secondary, counter_reached_zero} + a global-counter hook, draining the +0x10 head at BOTH canon positions. The head drain needs the two words AS a head {data, next}.
⚠ Interaction (R-1): modelling +0x10/+0x14 as a typed list head changes field_10/field_14 from u32 to pointer-width, which changes the flipped ctor rows' public API and their tests. Alternatives for the coordinator: (a) accept the type change and update the ctor slice (flipped-row behaviour change — needs ruling); (b) keep the u32 words and let destroy reinterpret the pair as a head through raw-offset access (API preserved; the head's data word is then the ctor's stored value, which IS the canon semantics — the ctor's "resolved value" is the head's first node data). This prep recommends (b) on the evidence, but it is a coordinator call because it sets the precedent for head modelling inside proven-scalar pairs.

### B2. S015:299 (006b1ea0) — MagicHitEffect / MagicHitEffectState
Canon teardown (binary = trace ✓, plus table/base the trace omits by convention): vtable reset 0xe0b30c @+0x00; store 0 @+0x1c; owner ptr @+0x18: if non-null { list = owner->[+0x40]; if list non-null: FUN_00421610(list, &this) — remove-self-from-list hook }; store 0 @+0x18; base teardown FUN_005af3a0 (BSTempEffect-side) — hook.
Port today: MagicHitEffectState (form_accessors.rs:561) {pad to +0x1c, field_0x1c i32} — size 0x20. field_0x1c already exists ✓ (it is the zeroed member). Missing: owner ptr @+0x18 (inside the existing pad — name it, no size change). Minimal change: name `owner` @+0x18 as a pointer-width field inside the pad + destroy {zero_0x1c inline; hook remove_from_owner_list(owner_list); base hook}. Interaction: none — flipped rows on this type are accessor rows reading +0x1c only.

### B3. S009:520 (00559e50) — TESNPC / TesNpcState
Canon teardown (binary; trace recorded only steps 2–3 — RP-4):
1. FIFTEEN vtable resets: +0x00=0xde4de4, +0x30=0xde4d74, +0x64=0xde4d5c, +0x70=0xde4d48, +0x7c=0xde4d28, +0x90=0xde4d08, +0xb0=0xde4cf0, +0xb8=0xde4cdc, +0xc4=0xde4cc8, +0xd0=0xde4cb4, +0xdc=0xde4c90, +0xf4=0xde4c7c, +0x100=0xde4c4c, +0x104=0xde4c38, +0x10c=0xde4c24.
2. FUN_00559ba0(this) — helper hook.
3. If (flags @+0x34 >> 2) & 1: FUN_00421610(global list DAT_01072254, this) — remove-self hook. (Flags word is the ActorData subobject's @+0x34; the +0x30 vtable reset is that subobject's.)
4. Embedded array header @+0x1dc: table reset 0xde4908; NiFree(buffer @+0x1e0) — UNCONDITIONAL, release entry is NiFree (0x89e890), NOT the memory manager; NO zero stores follow.
5. List-head destroy (FUN_006c8220) on head @+0x1bc.
6. Refcount ptrs @+0x1ac, @+0x1a8, @+0x1a4 (in that order): decref pattern each; NO zero stores.
7. Vector-dtor-iterator (FUN_00c00799) over element array @+0x134: 4 elements × 0x18 bytes, element dtor FUN_0042f0d0 (hook).
8. Base teardown FUN_00550480(this) — hook (TESActorBase-side).
Port today: TesNpcState (form_accessors.rs:378) {pad 436B, field_0x1b4 u32} — size 0x1b8. Canon object extends to +0x1ec (header @+0x1dc + 0x10). field_0x1b4 is NOT touched by the dtor ✓ no conflict. Minimal change: grow the state to 0x1ec, name {flags @+0x34 (u32), list_head @+0x1bc, refcount ptrs @+0x1a4/0x1a8/0x1ac, array_header @+0x1dc as a raw header whose release entry is NiFree, element_array @+0x134 [4 × 0x18 opaque]} + destroy with hooks {helper_0x559ba0, remove_from_global_list, element_dtor, base_0x550480} and caller-supplied table words (15) + NiFree entry. Interaction: size growth only; flipped accessor rows use field_0x1b4 (offset unchanged).

### B4. S023:191 (00bc9ce0) — ArchiveFile / ArchiveFileState
Canon teardown (binary; trace omitted steps 4–5 — RP-14):
1. Vtable reset 0xea82b4 @+0x00.
2. buffer ptr @+0x20: if non-null free via memory manager; store 0 @+0x20 (unconditional).
3. loaded byte @+0x2c = 0 (unconditional).
4. sub-object ptr @+0x158: if non-null: decref pattern on the sub-object at (ptr + 0x158) — i.e. the refcounted sub-object lives at offset +0x158 INSIDE the pointed-to object (refcount at ptr+0x15c, deleting call via (ptr+0x158)->vtable[+0x04]).
5. Base teardown FUN_00bcd9b0(this) — hook.
Port today: ArchiveFileState (archive_accessors.rs:10) {pad 340B, field_0x154 i32} — size 0x158. The +0x158 pointer sits AT the current size boundary: grow to 0x160. field_0x154 proven scalar is untouched by the dtor ✓. Minimal change: grow size; name {buffer @+0x20, loaded @+0x2c (u8), sub_object @+0x158 (ptr)} in the pads + destroy {free hook = memory-manager entry parameter; decref hook for the +0x158-offset sub-object; base hook}. Interaction: size growth only.

---

## C. Navigation

### C1. G022:53 (007e55c0) — DetailedActorPathHandler / DetailedActorPathHandlerState
Canon teardown (binary = trace ✓ + base): vtable reset 0xe1ea8c @+0x00; refcount ptr @+0x0c: decref pattern, then store 0 @+0x0c; refcount ptr @+0x10: decref pattern, store 0 @+0x10; list-head destroy (FUN_006c8220) on @+0x58 TWICE (two invocations, same address — binary fact, RP-13); base teardown FUN_007e1060(this) = ActorPathHandler dtor.
Port today: DetailedActorPathHandlerState (path_handler.rs:9) {field_0x60 i32, field_0xde i8}, size 0xe0 — all dtor members (+0x0c/+0x10/+0x58) fall inside the existing pads ✓ no size change; proven fields untouched by the dtor ✓. Minimal change: name {refcount_ptr_0x0c, refcount_ptr_0x10, list_head_0x58} + destroy {decref entries as hooks/parameters; list drain ×2 at the canon position; base hook}. Interaction: the base hook targets row G022:14 (ActorPathHandler), which F4-1b left HELD — there is no port ActorPathHandler destroy yet, so the base stays a caller hook; no flipped row is affected.

---

## D. AI / process family (fo3_combat/ai_process.rs unless noted)

Shared note: all five states below are repr(C) proven-field structs whose pads already cover most dtor offsets. Where the dtor proves a pointer/list at an offset the port currently carries as a proven SCALAR field, that is flagged (R-2) — the accessor that proved the scalar read a dword at that offset, which is also what a pointer's low word read looks like; the slice must re-verify those accessors before retyping.

### D1. G020:20 (00762d80) — MiddleHighProcess / MiddleHighProcessState (size 0x254 ✓ covers all dtor offsets)
Canon teardown (trace, confirmed against binary head/tail; order as traced):
1. ptr @+0x2c: if non-null free via memory manager; = 0.
2. List @+0x1b8 (intrusive, head is a POINTER member): walk nodes deleting each node->item, then list-head destroy on the head node, then free the head node via memory manager.
3. Refcount ptr @+0x114: FUN_0047fd30 + free. Refcount ptr @+0x118: same. Zero stores: +0x130 = 0, +0x114 = 0, +0x118 = 0 (after both releases).
4. Array/list clear @+0x138 (hook-shaped `.clear()`).
5. Ref-member @+0xe4: if its object non-null: if global TES FUN_008257f0() true → hook FUN_006dcf30(object) else hook ClearReference762(this).
6. List @+0xc8: if non-empty, list-head destroy. Member destroy @+0xd0 (FUN_006c8220 on the member at +0xd0 — a head-shaped member).
7. Clears: @+0x1c0, @+0x220.
8. List @+0x1ac (head pointer member): walk: for each node, if node->item: call item->FUN_00726830() (hook per item); then head destroy; then free head. +0x1ac = 0.
9. Clears: @+0x11c, @+0x120. FUN_007524a0(this) — hook.
10. Embedded list head @+0x1b0: drain loop — for each item: item->FUN_00756630() hook + free(item); nodes spliced and freed via list-head destroy + memory manager (the standard head drain with per-item hook).
11. ptr @+0x1a0: if non-null: FUN_0048bad0(ptr) hook + free. ptr @+0x240: if non-null free. Zero stores +0x248, +0x24c, +0x250 = 0.
12. Base teardown FUN_007617f0(this) — hook (NOT the flipped MiddleLowProcess destroy at 0x7637f0; a different base function).
Port today: MiddleHighProcessState fields are proven scalars; dtor offsets collide with proven scalars at +0x114 (i32), +0x118 (pad? field_0x114 then pad 12 → +0x118 is pad), +0x11c/+0x120 (pad), +0x124 (u8 proven — untouched), +0x130 (i32 proven vs zero-store only ✓ compatible), +0x138 (i32 proven vs `.clear()` member — collision), +0x1ac (i32 proven vs list head ptr — collision), +0x1b8 (i32 proven vs list head ptr — collision), +0x1c0 (i32 proven vs clear member — collision), +0x220 (i32 proven vs clear — collision), +0x240 (i32 proven vs owned ptr — collision). R-2 applies. Minimal change (subject to R-2): name the dtor members above at their offsets (pointer/list/head shapes), keep every other proven field; destroy beside the state with hooks {free_entry, release_ref (0x47fd30-shaped), clear hooks per distinct clear target, manager_remove_ref, item hooks ×2, helper_0x7524a0, base_0x7617f0}. Interaction: MiddleLowProcessState::destroy (flipped G020:25) is a DIFFERENT type — untouched. HighProcess destroy (D2) uses this destroy as its base hook.

### D2. G019:23 (00743580) — HighProcess / HighProcessState — ⚠ size growth + R-2
Canon teardown (trace is cap-300 TRUNCATED; binary completes it — the function runs to 0x743af7):
1. Guard: if global process-manager's current process == this && !global exiting: hook FUN_00887da0(crash-message) (the "Don't kill the PlayerCharacter HighProcess" assert).
2. healthBar member: if non-null and it has a parent: parent->DetachChild(healthBar) hook; healthBar = 0.
3. lip member = 0 (store only, after a release-shaped sequence); member @+0x2c4 = 0.
4. lastSpoke list head: list-head destroy (FUN_006c8220).
5. FOUR DetectList drains, in order detected / threadDetect / tempDetect / detecting: each is an intrusive list whose nodes are deleted item-by-item (delete node->item forward), then list-head destroy on the head.
6. FUN_00742d40(this) — hook. Sound stops: StopActorSound(0), StopActorSound(1) — hooks.
7. spells member: list-head destroy; = 0. flash = 0 (store). cache = 0 (store). idles[0..2] = 0; models[0..2] = 0; phantom = 0. event member teardown (hook-shaped).
8. (Binary tail, beyond trace cap:) member releases incl. FUN_006c7860 + frees; list-head destroys at +0x38c and +0x384; a refcount-ptr decref; THREE vector-dtor-iterator member-array teardowns (FUN_00c00799) around +0x34c / +0x30c and one further member; list-head destroys at +0x284, +0x27c (+ two more head destroys); member offsets touched across the body include +0x254/+0x258/+0x25c/+0x260/+0x264 (a five-word member block), +0x350/+0x354/+0x358, +0x3ac, +0x3c4, +0x3cc, +0x418, +0x424, and +0x44c/+0x450/+0x454/+0x458.
9. Base teardown: call FUN_00762d80 = MiddleHighProcess dtor (D1's destroy, same slice).
Port today: HighProcessState size 0x44a (proven fields from +0x2c0 up; +0x00..+0x2c0 is one pad). Canon object extends to ≥+0x45c → GROW to ≥0x460. The DetectList block (+0x254..+0x290 region) and list heads @+0x27c/+0x284 fall in the pad ✓. Collisions with proven scalars in the tail region: +0x34c (i32), +0x354 (i32), +0x3c4 (i32), +0x3cc (u32) are touched by member teardowns — R-2. Minimal change: grow; name {health_bar, lip, last_spoke head, detect lists ×4 (head ptrs), spells head, list heads @+0x384/+0x38c/+0x27c/+0x284, three opaque member arrays for the vector-dtor steps, member block @+0x254..+0x268}; destroy with hooks {crash_assert, detach_child, sound_stop ×1 fn, list item delete entries, helper_0x742d40, member-array element dtor, base = MiddleHigh destroy}. Because the trace is capped, the slice's RA must re-derive steps 7–8 from the binary (dumps provided) before implementation — the member NAMES in the 0x254..0x45c range beyond the trace are offset-only in this prep.

### D3. G018:123 (0070c9b0) — Actor / ActorState (size 0x1a0 ✓)
Canon teardown (binary + trace; trace omits the table resets — RP-3):
1. SIX vtable resets: +0x00=0xe12b9c, +0x18=0xe12b90, +0x80=0xe12b3c, +0x8c=0xe12b08, +0x9c=0xe12ad8, +0xa0=0xe12a94.
2. delete ptr @+0xa4 (deleting-dtor call via its table); delete ptr @+0xa8.
3. Iterator member @+0x40: build iterator (FUN_0040ad40), if valid (FUN_00bd0390) release it (FUN_00bd03b0) — hooks.
4. FUN_006c1090(this) — hook.
5. delete ptr @+0x120; delete ptr @+0x124.
6. Gated block, only if !flag(): manager unregisters — DAT_0107a104->FUN_0076b760(this), ->FUN_0077a250(this); DAT_0107c0a0.FUN_0078bea0(this); FUN_006faa90(); DAT_0108c3c8.FUN_00748fd0(this); DAT_0107c0a0.FUN_00792670(this); if !DAT_0106cdcc->unk5a9: FUN_006b7240(), FUN_005a21d0(this), FUN_007665f0(1), FUN_00704050(0), DAT_0107c0a0.FUN_00791ca0(this), .FUN_0078f410(this,1), .FUN_00791440(this); sub-block if ptr @+0x60 non-null and its [+0x28] ∈ {0,1}: queue hook FUN_00ad5a50()->FUN_00ae9010(member @+0x0c), FUN_00722620(); then FUN_00722cc0(). Then DAT_0107c0a0.FUN_0078f2d0(this); if member @+0xf8 non-null: FUN_007084f0(0); FUN_007233c0(). (All hooks — this block is manager bookkeeping, modelled as a small set of hooks at their positions, per the F4-1b seam ruling.)
7. Member dtors FUN_0076ac80 on @+0xc4 and @+0xd4.
8. Iterator teardown via @+0x40: FUN_0044f4b0(FUN_0040ab00(@+0x40))->FUN_00608be0() — hook.
9. ptr @+0x184: if non-null delete; = 0. FUN_004fc020(0,0) — hook.
10. List-head destroys (FUN_006c8220): @+0xf0, then @+0xe8.
11. Member dtors FUN_0076b220: @+0xd4, then @+0xc4.
12. Member dtor FUN_006b7600 on @+0x8c; member dtor FUN_006ad940 on @+0x80.
13. Base teardown: call FUN_00764da0 = MobileObject dtor → the EXISTING flipped `MobileObjectState::destroy` (G020:46) is the base hook target.
Port today: ActorState {field_0x138 u8, field_0x139 u8, field_0x13c i32, field_0x194/0x198/0x19c i32} — NONE of the dtor offsets collide with proven fields (0x138/0x139/0x13c/0x194.. are not touched by the dtor) ✓. Minimal change: name the members above inside the pads (deletable ptrs @+0xa4/+0xa8/+0x120/+0x124/+0x184, iterator member @+0x40, ptr @+0x60, ptr @+0xf8, members @+0x80/+0x8c/+0xc4/+0xd4, heads @+0xe8/+0xf0) + destroy with the hook set above + 6 caller-supplied table words. Interaction: base hook reuses flipped MobileObject destroy — its behaviour is unchanged (called, not modified). Creature destroy (D4) uses this destroy as base.

### D4. S018:228 (00729da0) — Creature / CreatureState (size 0x1a1 ✓)
Canon teardown (binary; trace omits the resets — RP-2): SIX vtable resets (+0x00=0xe14a7c, +0x18=0xe14a70, +0x80=0xe14a1c, +0x8c=0xe149e8, +0x9c=0xe149b8, +0xa0=0xe14974 — same subobject offsets as Actor, different tables); if flags @+0x08 bit 14 == 0: FUN_004fc020(0,0) hook; base teardown call FUN_0070c9b0 = Actor dtor (D3's destroy).
Port today: CreatureState {field_0x1a0 i8} — no collisions. Minimal change: destroy {6 table words; flag-gate hook; base hook = Actor destroy}. No new fields needed beyond naming flags @+0x08 (inside pad). Interaction: depends on D3 landing first (same slice M6b).

### D5. G021:140 (007cbe80) — Projectile / ProjectileState (fo3_gamebryo_core/mobile_object.rs) — ⚠ size growth
Canon teardown (binary + trace; trace cap-300 but the body is fully covered by the two together):
1. Vtable resets +0x00=0xe1c8d4, +0x18=0xe1c8c8.
2. resource ptr @+0x13c: if non-null { FUN_0047fd30(resource); free(resource) }; resource = 0.
3. Current-proc block: if GetCurrentProc() && its data && FUN_004e8d80(data): FUN_004ef150(FUN_00424eb0()->GetData()) — hooks. FUN_004fc020(0,1) — hook.
4. Sound handle @+0x12c: if valid (FUN_00bd0390): FUN_00bd0140(); if still valid: FUN_00bd03b0() — handle hooks.
5. If base member && !base->Flag7(): sound handle @+0x120: FUN_00bd0140(); FUN_00bd03b0().
6. If global DAT_0108d0b4 == this: DAT_0108d098.FUN_007cf040(0) hook; if DAT_0108d0b8 == this: .FUN_007d0830(0) hook.
7. If Flag7(): remove-self from global list DAT_0107c110 via FUN_00421610(&this) — hook.
8. If Flag10() && actor member: nested = actor->GetNested(); if nested: nested->SetEnabled(0); then actor->Command(base, 0,1,0,0,0,0,0,1,0) — hooks.
9. Handle @+0x10c: if its value non-null: FUN_00ae5ed0(value) hook; handle Reset (hook).
10. Intrusive list head @+0x80: drain — per entry: if entry->resource: entry->resource->FUN_009316f0() hook; entry->resource = 0; free(entry); nodes drained via list-head destroy + free (standard head drain with per-entry hook).
11. If !global shuttingDown: FUN_007665f0(0) hook; manager->FUN_007b6530(this) hook.
12. wrapper ptr @+0x138: if non-null { obj = wrapper->object; if obj && InterlockedDecrement(&obj->refs)==0: obj->Destroy() hook; free(wrapper); wrapper = 0 }.
13. Refcount ptr @+0x114: decref pattern (appears at two positions in the binary — before and after the +0x118 resets; model both positions).
14. Handle value @+0x118: Reset fn FUN_005a22f0 invoked with the value at +0x118 — TWICE (trace's "handle114.Reset(); owned.Reset()" pair maps onto +0x114/+0x118 in a shape the trace names differently; binary governs — RP-15).
15. A list-head destroy (FUN_006c8220) immediately before the base call (member head adjacent to the +0x80 list struct — slice RA to pin its exact base offset from the dump).
16. Base teardown: call FUN_00764da0 = existing flipped MobileObjectState::destroy.
Port today: ProjectileState {pad 280B, field_0x118 u32}, size 0x11c. Canon extends to +0x140 (resource @+0x13c) → GROW to 0x140. field_0x118: proven as a u32 getter; the dtor passes the WORD at +0x118 as the handle value to the Reset fn — model it as a handle-value word (keep u32 storage; the destroy passes it to the reset hook) — R-2 (mild: no retype needed if the hook takes the u32 value; flagged for the coordinator's awareness). Minimal change: grow; name {resource @+0x13c, wrapper @+0x138, refcount_ptr @+0x114, handle_0x10c, list_head @+0x80, sound handles @+0x120/+0x12c (opaque 0x0c each), proc ptr @+0x5c (read by step 3's chain)} + destroy with the hook set. Interaction: base = flipped MobileObject destroy (called, not changed).

### D6. S019:12 (00781910) — PlayerCharacter / PlayerCharacterState — ⚠ size growth
Canon teardown (trace, 296 insn — complete; binary confirms 6 vtable resets the trace omits by convention: +0x00=0xe18114, +0x18=0xe18108, +0x80=0xe180b4, +0x8c=0xe18080, +0x9c=0xe18050, +0xa0=0xe1800c):
Order (trace): FUN_0076ee30(); FUN_0072a990(); FUN_00727d60(); FUN_0077f550(0) — 4 hooks. ptr @+0x48: if non-null Destroy(true) hook; = 0. List heads @+0x1f4, @+0x1f8: head destroy + free-node hook each. Refcount ptr @+0x1d8: FUN_004d5e40(ptr) hook + free. ref @+0x594 Clear (hook). ptr @+0x648: if non-null FUN_004068c0(1) hook. List @+0x1cc (head ptr): drain — per node data: Destroy(true) hook; pop; then free head. List @+0x590 (head ptr): while non-empty: free(head item) via memory manager; pop; free head. FUN_00702a40() hook. List-head destroys: @+0x604, @+0x60c, @+0x620, @+0x618. FUN_0077a1b0(); FUN_0077a2c0() hooks. ptr @+0x600: Destroy(true) hook. Guard: if global DAT_0107a0d4 && !a && !b: crash-message hook FUN_00887da0(...) ELSE { FUN_004fc020(0,1); ptr @+0x5e8: FUN_00472f60 + free, = 0; ptr @+0x5ec: FUN_004613b0 + free, = 0; ref @+0x5f0 Clear; globals DAT_0107ba78/7c/80 = 0 (one hook); memset @+0x928, 96 bytes, 0; DAT_0106ca70->FUN_00429640(DAT_00f5ea28,1,1) hook }. ptr @+0x6d4: if non-null manager hook FUN_006d82b0(ptr). Array member @+0x6fc: if non-null { for i in 0..count: data[i] = 0; count = 0; used = 0; Destroy(true) hook; = 0 }. Handle @+0x730: if valid: Reset hook; +0x72c = 0. Six handles @+0x73c: each if valid { FUN_00bd0140(); id = -1; active = false; unk08 = 0 }. List-head destroy @+0x784. Refs @+0x79c, @+0x7a0 Clear. Global DAT_0107bd2c: if non-null Release hook; = 0. DAT_0107bd18.FUN_007fba00(0,0,0) hook. List @+0x7b4: walk nodes freeing each node's head item; head destroy. 37 list-head destroys @+0x7bc (i in 0..37). List-head destroy @+0x570. ptr @+0x578: if non-null FUN_004c2660(ptr) hook; = 0. ptr @+0x57c: same; = 0. ptr @+0x650: Destroy(true) hook; = 0. Member @+0x654: FUN_0060fe20() hook. free(global DAT_0107ba24); free(global DAT_0107ba10) — global hooks, last.
Port today: PlayerCharacterState size 0x91c, proven fields {0x20 f32, 0x150 i32, 0x644 u8, 0x690/0x694 i32, 0x7b4 i32, 0x8fc i32, 0x918 i32}. Canon extends to +0x928+96 = 0x988 (memset region) → GROW to ≥0x988. Collision: field_0x7b4 (proven i32) IS the list head @+0x7b4 the dtor walks — R-2 note (the proven "field" is the head's data word). All other proven fields are untouched by the dtor ✓. Minimal change: grow; name the members above; destroy with the hook set (Destroy(true) ptrs, clears, handle hooks, global hooks). No base-dtor call to Actor exists in this body (the Actor-side teardown is inside the FUN_00702a40-position hook) — do NOT wire it to Actor destroy.

---

## E. NIF / Havok runtime teardowns (fo3_nif)

Common ruling (from the census): the port types are NIF *parse* structs (block-index refs, Vecs). The canon dtors act on the *runtime* classes, whose layouts share nothing with the parse layout. Minimal faithful modelling = a NEW small runtime state struct beside each parse struct (parse struct untouched → zero interaction with flipped parse rows), with a destroy fn beside it. Do NOT add teardown fields to the parse structs.

### E1. G072:222 (00ac54f0) — BSStripPSysData
Canon (binary = trace ✓; trace names the sibling body FUN_00c25ef0, RP-12): vtable reset 0xe8d0e4 @+0x00; usVertexCount = u16 @+0x08; strip_points ptr @+0x7c: for i in 0..usVertexCount: NiFree(entry[i].ptr @ entry+0x00); entry[i].ptr = 0; entry stride 0x20; then NiFree(strip_points) — UNCONDITIONAL; base teardown tail-call FUN_00ac4950 (NiPSysData-side) — hook.
Port today: parse struct BSStripPSysData {data: NiPSysData, max_point_count u16, ...} — unrelated layout. Minimal: runtime state {vertex_count @+0x08 (u16, inside pad), strip_points @+0x7c} size ≥0x80 + destroy {NiFree entry parameter; base hook}. Interaction: none.

### E2. G345:160 (00837e80) — NiTimeController
Canon (binary = trace ✓ modulo sibling name, RP-12): vtable reset 0xe22014 @+0x00; next-controller refcount ptr @+0x30: decref pattern (refcount @ptr+0x04, deleting call via ptr->vtable[+0x04]); base teardown tail-call FUN_00825830 (NiObject-side) — hook. NOTE: the dtor does NOT walk the controller chain — only the +0x30 smart ptr is released; the chain walk in the following function (0x837ec0) is a different function, not this dtor.
Port today: parse struct NiTimeController {next_controller i32 (block index), flags, frequency, ...}. Minimal: runtime state {next_controller_ref @+0x30} size ≥0x34 + destroy {decref entry parameter; base hook}. Interaction: none.

### E3. G059:2 (0084c290) — NiSkinInstance
Canon (binary; trace came from sibling body FUN_00a85580 and disagrees in two details — RP-8): vtable reset 0xdff91c @+0x00; NiFree(ptr @+0x14) — unconditional; renderer global DAT_0108f048: if non-null, call renderer->vtable[0x104](this) — PurgeSkinInstance hook; refcount ptr @+0x0c: decref pattern; refcount ptr @+0x08: decref pattern (note order: +0x0c BEFORE +0x08); base teardown tail-call FUN_00825830 (same NiObject-side base as E2) — hook. Member @+0x10 (i32) untouched.
Port today: parse struct NiSkinInstance {data i32, skin_partition i32, skeleton_root i32, bones Vec<i32>}. Minimal: runtime state {ptr_0x08, ptr_0x0c, field_0x10 i32, ptr_0x14} size 0x18 + destroy {NiFree entry; purge hook; decref entries; base hook}. Interaction: none.

### E4. G349:318 (00952240) — bhkConvexListShape / E5. G027:189 (0094d410) — bhkMoppBvTreeShape
Canon (binary = trace ✓ for both): vtable reset (0xe7ba74 / 0xe7b11c) @+0x00; FUN_008f7ef0(this) — the shared Havok member-teardown (hook, same target for both); global instance counter decrement (DAT_01268f74 / DAT_01169204) — hook; base teardown FUN_0090c430 / FUN_00910d50 — hooks.
Port today: parse structs BhkConvexListShape {sub_shapes Vec<i32>, material, radius, ...} and BhkMoppBvTreeShape {shape i32, scale, mopp_offset, mopp_data Vec<u8>}. Minimal: one shared runtime-state shape for both (vtable word only — the dtor touches NO member fields; everything member-side is inside the 0x8f7ef0 hook) + one destroy fn parameterised by {own_vtable, base hook} with the counter hook. Interaction: none. (Physics-modernisation note: these are runtime-class teardowns; the owner's Havok-parameter decision does not change the dtor trace, which is pure bookkeeping.)

---

## Slice plan (summary; full table in slice_table.tsv)
Order rationale: smallest/self-contained first (census guidance), dependency order inside families (base destroys land before their users), flagged rows gated on rulings.
1. **M2** ArchiveFile + DetailedActorPathHandler — no rulings needed, no size conflicts beyond ArchiveFile +8B. (Do first: unblocked.)
2. **M1** TESForm + MagicHitEffect — TESForm gated on **R-1**; MagicHitEffect is unblocked and can split off if R-1 stalls.
3. **M3** TESNPC — unblocked; largest of the small slices (15 table words, size growth).
4. **M4a** G348 + S020:33 + S021 (header-shaped containing objects, destroy_buffer reuse).
5. **M4b** G014 CellOwner + S020:60 CombatGroup (element teardowns; S020:60 has NO base-destroy call; it does not invoke the M4a S020:33 destroy (S2-F4-M4B-IMPL + S2-RA-F4-M4B adjudication)).
6. **M4c** G013 + S013 + S024 (composite objects with globals/helpers).
7. **M5** the five NIF/Havok runtime teardowns (new runtime structs; parse structs untouched).
8. **M6a** MiddleHighProcess → HighProcess (base chain inside the slice; R-2 re-verification of the scalar overlaps is part of the slice's RA duty).
9. **M6b** Actor + Creature + Projectile (Actor/Projectile base = already-flipped MobileObject destroy; Creature base = Actor destroy).
10. **M6c** PlayerCharacter (largest single record; size growth to 0x988).

## Flagged ruling items (coordinator decision required)
- **R-1 (TESForm, blocks M1's TESForm half):** the +0x10/+0x14 list head vs the flipped ctor rows' u32 field_10/field_14 API and tests. Recommendation on the evidence: keep the u32 storage, let destroy reinterpret the pair as a head via raw offsets (the ctor's stored value IS the head's data word in canon). Alternative: retype and amend the flipped ctor slice.
- **R-2 (scalar-vs-pointer overlaps, affects M6a/M6b/M6c):** at specific offsets the dtor proves pointer/list/head shapes where flipped accessor rows proved scalar fields — MiddleHighProcess +0x114/+0x138/+0x1ac/+0x1b8/+0x1c0/+0x220/+0x240; HighProcess +0x34c/+0x354/+0x3c4/+0x3cc region; Projectile +0x118 (mild — value semantics coincide); PlayerCharacter +0x7b4 (proven i32 = the list head's data word). Retyping those fields changes flipped accessor rows' types. Each slice must re-verify the proving accessors against the binary and either (a) retype with the accessor rows amended, or (b) keep scalar storage and access the member through raw offsets in destroy (B1 precedent if R-1 chooses (b)). No slice should silently retype.
- **R-3 (Projectile list head @+0x80 second drain):** the binary shows a FUN_006c8220 call immediately before the base call whose head base offset I could not pin exactly from the dump (likely a second head inside the +0x80 list struct). Not a behaviour-change risk to flipped rows; the M6b slice RA must pin it before implementation. Recorded here so it is not lost.

## Repair-pass items (ledger trace vs binary; binary governs)
- RP-1 G013:266: trace omits the three embedded array-header destroy_buffer teardowns (@+0x44 table 0xdd8fd0; @+0x34 and @+0x24 table 0xe00d68).
- RP-2 S018:228 Creature: trace omits all six vtable resets.
- RP-3 G018:123 Actor: trace omits all six vtable resets.
- RP-4 S009:520 TESNPC: trace omits the 15 vtable resets, the @+0x1dc array header + NiFree, the @+0x1bc list head, the three refcount ptrs (@+0x1a4/0x1a8/0x1ac), the 4×0x18 element array @+0x134, and the base call 0x550480.
- RP-5 S020:33: trace is empty; the body is two destroy_buffer teardowns (@+0x28 then @+0x18, table 0xe1a6b0).
- RP-6 S020:60: trace omits everything after FUN_007a20e0(1) (refcount ptrs @+0x158/+0x130/+0xd4, member teardowns @+0x120/+0x110, the three header destroy_buffers, base call 0x7a1b90).
- RP-7 S024:339: trace omits the @+0x44 array header, the @+0x3c free and +0x40/+0x42 word zeros, and the 4×8B element array @+0x0c.
- RP-8 G059:2 NiSkinInstance: trace was taken from sibling body FUN_00a85580 — it names global DAT_011f4748 and a helper FUN_00aa10f0 for the +0x14 free; the row-VA body uses global DAT_0108f048 and a direct NiFree([+0x14]).
- RP-9 S013:341: trace omits the @+0x34 table reset (0xdb72c8) position, member teardowns @+0x24 (0x611fe0) and @+0x14 (0x611f70), the @+0x04 array header, and the trailing parent member-dtor decref.
- RP-10 G348:185: the trace's m_items/m_uiItemCount/m_pRayCursor are the object's own header words @+0x04/+0x08/+0x0c (the object IS the array header), not containing-object members.
- RP-11 S021:169: trace's "a.RemoveAll(); b.RemoveAll()" compresses an interleaved order (A release, B release, B table reset 0xe89ebc, A table reset 0xe89ed0); the prep vtbl_reset 0xe89ebc belongs to member B @+0x14.
- RP-12 G072:222 / G345:160: trace signatures name sibling bodies (FUN_00c25ef0 / FUN_00a6d290); row-VA bodies verified identical in shape — name-only disagreement.
- RP-13 S003:436 TESForm + G022:53 DetailedActorPathHandler: the binary invokes the list-head destroy TWICE on the same head address (+0x10 / +0x58); traces record one invocation. (Second invocation is idempotent; both positions are in the design records.)
- RP-14 S023:191 ArchiveFile: trace omits the @+0x158 refcounted sub-object release and the base call 0xbcd9b0.
- RP-15 G021:140 Projectile: trace's closing "handle114.Reset(); owned.Reset()" maps in the binary to a decref pattern on @+0x114 (twice) and Reset-fn calls carrying the @+0x118 value (twice); member naming in the trace does not match the binary's offsets.
- General caveat (not a per-row defect): the fam4 traces systematically omit vtable resets and final base-dtor calls; every record above restores them from the binary. Cap-300 traces (HighProcess, MiddleHighProcess, Projectile, PlayerCharacter at 296) are lower bounds — HighProcess's tail (steps 7–8 in D2) is binary-derived and its member names in 0x254..0x45c are offset-only pending slice RA work.

## Method / limits
- All 24 dtors were spot-disassembled in full or in the ranges covering their teardown effects (dumps in disasm/). For the three cap-300 AI bodies I extracted member offsets and call order from the binary but did not re-derive a decompiler-quality trace; D2/D6 records say exactly where the trace ends and the binary extraction begins.
- Port shapes are as of 31ec5b81 exactly; int6 HEAD has moved (b3735111) — slices must re-pin before implementing.
- Read-only lane: no code, ledger, or PC-tree changes were made (git show / git grep only).
