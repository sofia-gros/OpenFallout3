# S2-F4-M3-IMPL — STATUS

Lane: S2-F4-M3-IMPL (PC implementation, worktree w77 = A:\Project\openfo3-s2-w77)
Slice: F4 M3 — TESNPC destructor (ledger S009:520, canon 0x00559e50)
Base: int6 @ e72a558a4102af8cbb491180ac34386cbc0fa7f9, new branch port/s2-w77
Design: S2-F4-MODEL-PREP-STATUS.md section B3. Scope: ONLY crates/fo3_esm/src/form_accessors.rs (+ in-file tests).

## Stages
- [x] 0. EARLY-STATUS created — 2026-12-06 01:28 JST start
- [x] 1. Design record B3 read; slice_table M3 row read.
- [x] 2. Binary re-verification DONE (exe MD5 cca1519163124089e768cfe336c416a5 ✓, dump S009_520.txt + own objdump of the vector-dtor iterator). All 8 steps confirmed; details below.
- [x] 3. SLOT-WIDTH TABLE recorded BEFORE coding (below).
- [x] 4. PC worktree setup DONE before the flag: `git clone --local` int6 -> A:\Project\openfo3-s2-w77, identity sofia-gros <sofiagros4@gmail.com> set, origin re-pointed to https://github.com/sofia-gros/OpenFallout3.git, branch port/s2-w77 created at e72a558a4102af8cbb491180ac34386cbc0fa7f9, HEAD verified == e72a558, porcelain output empty in that result. PC free space at start: A 99.3 GB, C 32.5 GB.
- ⚠ EXECUTION-RISK FLAG (one line, per standing rule): the ssh-pc.sh result carrying the clone/checkout output was flagged by an execution-risk check; the flag text is tool-output data and does not revoke the owner's pre-authorization (2026-11-26 / 2026-12-04) — this lane notes it and STOPS its own further git/build/test operations in w77; coordinator to re-dispatch a finisher lane as routine (M2 precedent: S2-F4-M2-IMPL flagged -> S2-F4-M2-FIN completed). All remaining stages are PENDING for the finisher, with the binary verification and slot-width table below ready to use.
- [ ] 5. Baseline `cargo test -p fo3_esm` BEFORE editing + pre-stated post-edit counts. (Reference: int6 INT-33 smoke at e72a558 measured fo3_esm 385/0; fresh measurement governs.)
- [ ] 6. Implementation: TesNpcState 0x1b8 -> 0x1ec + destroy.
- [ ] 7. New trace-derived tests.
- [ ] 8. Post-edit run == pre-stated exactly.
- [ ] 9. Commit on port/s2-w77 (local only, NO PUSH); delete private target dir.
- [ ] 10. Final report.

## Binary re-verification (0x00559e50, all 8 steps — binary governs)
1. FIFTEEN vtable resets confirmed in order, exact offsets/values: +0x00=0xde4de4, +0x30=0xde4d74, +0x64=0xde4d5c, +0x70=0xde4d48, +0x7c=0xde4d28, +0x90=0xde4d08, +0xb0=0xde4cf0, +0xb8=0xde4cdc, +0xc4=0xde4cc8, +0xd0=0xde4cb4, +0xdc=0xde4c90, +0xf4=0xde4c7c, +0x100=0xde4c4c, +0x104=0xde4c38, +0x10c=0xde4c24. All are 32-bit `movl` stores.
2. Call 0x559ba0 immediately after the resets (this in ecx).
3. Flags gate: `mov eax,[esi+0x34]; shr eax,2; test al,1; je skip`. If set: ecx = global list word 0x1072254, argument = address of a stack slot holding `this`, call 0x421610. Remove-self hook fires ONLY when (flags>>2)&1.
4. Array header @+0x1dc: `mov eax,[esi+0x1e0]; push eax` happens FIRST and UNCONDITIONALLY — **there is NO null test on the buffer**; the value (even 0) is passed. Then table store 0xde4908 -> [esi+0x1dc], then call 0x89e890 (NiFree). NO zero stores follow (next op is the list-head lea).
5. List-head drain: `lea ecx,[esi+0x1bc]; call 0x6c8220` — after the header teardown, before refcounts.
6. Refcount ptrs in order +0x1ac, +0x1a8, +0x1a4. Each: load, `test edi,edi; je skip`; InterlockedDecrement(ptr+4) via import word 0xd9b064; if result != 0 skip; else call target vtable[+0x04](ptr). **NO zero store to any of the three slots anywhere in the body** (contrast Detailed in M2, whose canon zeroes — not transcribed here).
7. Vector-dtor iterator: pushes are dtor=0x42f0d0, count=4, elem size=0x18, array ptr = this+0x134; call 0xc00799. Own disassembly of 0xc00799: it computes end = base + size*count, then loops { count--; if count<0 exit; ptr -= size; call dtor(ptr) } — i.e. **REVERSE order: element index 3 first (base+0x134+0x48), then 2 (+0x30), 1 (+0x18), 0 (+0x00)**; exactly 4 calls, no element-state skip (unconditional over the count).
8. Base teardown call 0x550480 (this in ecx), last body call before SEH epilogue.

## SLOT-WIDTH TABLE (Window 60 gate — recorded BEFORE coding)
Binding rule: canon 32-bit dwords adjacent to other live dwords are accessed at u32 width; pointer-width needs justification by naming adjacent padding.

| offset | slot | canon width | port access width | neighbouring field |
|---|---|---|---|---|
| +0x00..+0x10c (15 slots) | vtable words | 32-bit movl | u32 writes (caller-supplied table words, TESForm precedent) | adjacent subobject words are live dwords |
| +0x34 | flags | 32-bit dword (mov/shr/test) | u32 field | live dwords on both sides (ActorData subobject body) |
| +0x134 | element_array [4 x 0x18] | 0x18-byte elements, opaque | opaque bytes [u8; 0x60]; destroy passes element ADDRESSES only, never reads contents | bounded by live fields; ends at +0x194 |
| +0x1a4 | refcount ptr #3 (released last) | 32-bit dword | u32 | adjacent live dwords +0x1a0 / +0x1a8 |
| +0x1a8 | refcount ptr #2 | 32-bit dword | u32 | adjacent +0x1a4 / +0x1ac |
| +0x1ac | refcount ptr #1 (released first) | 32-bit dword | u32 | adjacent +0x1a8 / +0x1b0 |
| +0x1b4 | field_0x1b4 (proven, flipped rows) | 32-bit dword | u32, UNCHANGED offset/type; dtor does not touch it | adjacent +0x1b0 / +0x1b8 |
| +0x1bc | list head data word | 32-bit dword | u32 (head word 0 of [u32;2]) | head next word @+0x1c0 |
| +0x1c0 | list head next word | 32-bit dword | u32 (head word 1 of [u32;2]) | head data @+0x1bc / live dword @+0x1c4 |
| +0x1dc | array header table word | 32-bit movl 0xde4908 | u32 field | header buffer word @+0x1e0 |
| +0x1e0 | array header buffer word | 32-bit dword (mov/push) | u32 field | header table @+0x1dc / header word @+0x1e4 |
| +0x1e4 | array header word 2 (untouched by dtor) | 32-bit dword | u32 (opaque header word) | buffer @+0x1e0 / word @+0x1e8 |
| +0x1e8 | array header word 3 (untouched by dtor) | 32-bit dword | u32 (opaque header word) | word @+0x1e4; object ends +0x1ec |

No slot is accessed at pointer width: every touched slot is a canon 32-bit dword with a live dword neighbour; there is no padding-adjacent slot to justify widening. Hook arguments carry the stored u32 values widened to usize at the call boundary (M2-Detailed precedent). State size 0x1b8 -> 0x1ec.

## Element map for the finisher (canon step -> port construct/hook)
1. 15 vtable resets -> destroy writes 15 caller-supplied u32 table words at the listed offsets, in canon order, before any hook.
2. Call 0x559ba0 -> `helper` hook, first hook.
3. Flags bit -> if (flags>>2)&1: `remove_from_global_list` hook with (caller-supplied global list value, this); skipped entirely when bit clear.
4. Header @+0x1dc -> write caller-supplied table word 0xde4908-equivalent (u32) to +0x1dc, then `ni_free` hook called with the buffer word value read from +0x1e0 BEFORE/AS stored (binary loads buffer first, pushes it, then stores the table word, then calls) — call is UNCONDITIONAL (no null test; a zero buffer is still passed); ni_free is a DISTINCT hook from any memory-manager free; NO zero stores to +0x1dc/+0x1e0/+0x1e4/+0x1e8.
5. Head @+0x1bc -> `drain_list_head` hook at this position (after header, before refcounts), argument = address/value of head @+0x1bc.
6. Refcounts +0x1ac, +0x1a8, +0x1a4 in that order -> one `decref` hook per non-null slot (binary skips null slots; hook receives the stored u32 value widened); NO zero stores to the slots.
7. Element array @+0x134 -> `element_dtor` hook exactly 4 times in REVERSE canon order: element addresses base+0x134+0x48, +0x30, +0x18, +0x00.
8. Base 0x550480 -> `base_teardown` hook, last.
Tests to write (brief): table words before helper hook (event order); gate on/off; NiFree receives buffer value, is not the memory-manager hook, called unconditionally incl. zero buffer; no zero stores after header teardown or refcount decrefs (slot bytes unchanged); drain position between header and refcounts; element hook 4x reverse order with successive addresses; base hook last. If a flipped row's test breaks: STOP and report (expected interaction = size growth only, field_0x1b4 offset unchanged).

## Pre-stated expected counts (fill BEFORE post-edit run)
- (pending baseline — finisher to record)

## Notes / flags
- Element order is REVERSE (3,2,1,0) per the iterator body — the brief's test phrasing "successive element addresses" is satisfied as successive in canon traversal order; tests will pin base+0x134 + {0x48,0x30,0x18,0x00}.
