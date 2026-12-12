# S2-F4-M4B-IMPL — STATUS: DONE (462/0, commit 185d1ec47aca052620965cd848611b46c4a4e103 on port/s2-w79, local only, NO PUSH)

Lane: S2-F4-M4B-IMPL (PC implementation, family #4 slice M4b: G014:336 CellOwner 0x005ff110 + S020:60 CombatGroup 0x007a3a90).
Worktree: A:\Project\openfo3-s2-w79, branch port/s2-w79 at base 8fc42e2ed37652622c3410f8fd068c1ae815b135 (M4a commit). NO PUSH.
Exe verified: MD5 cca1519163124089e768cfe336c416a5 ✓ (p12-3-scratch/Fallout3.exe; prep disasm dumps re-read and cross-checked).

## ⚠ BINARY vs PREP/BRIEF DEVIATION (CombatGroup, binary governs — task instruction)
Re-verified body 0x007a3a90 instruction by instruction. The prep A6 / brief 9-step grouping is WRONG in three ways:
1. **Interleaving**: the canon order is NOT "all decrefs, then member hooks, then all header destroys". Actual sequence after step 4: decref @+0x158 → destroy_buffer header @+0x138 → decref @+0x130 → destroy_buffer member @+0x120 → destroy_buffer member @+0x110 → decref @+0xd4 → destroy_buffer header @+0x18 → destroy_buffer header @+0x08. (SEH state bytes descend 7,6,5,4,3,2,1,0 — MSVC reverse member-destruction order, coherent.)
2. **No step-8 hook**: no call to 0x7a7070 exists in body 0x007a3a90 (body ends `ret` at 0x7a3c9e after header @+0x08 destroy).
3. **No step-9 base call**: no call to 0x7a1b90 (S020:33 destroy) exists in this body. Both 0x7a7070 and 0x7a1b90 calls appear in the NEIGHBOURING function at 0x7a3ca0 (which stores an arg to +0x28, sets +0x40/+0x44/+0x2c — a ctor/reset-shaped body), the likely source of the prep's error. Also header @+0x18 here uses table 0xe1a654, not the base's 0xe1a6b0, and header @+0x28 (the base's second header) is never touched by this body.
→ Implementation follows the BINARY. The brief's "base destroy LAST and actually invoked" test is therefore NOT written (it would assert non-canon behaviour); this deviation is disclosed here and in the final report. The M4a destroy_two_array_object is not called by this destroy.
Members @+0x110/+0x120 are themselves array headers (16B each): destroy_buffer pattern with tables 0xe1a69c (release [0xe1a6a4]) and 0xe1a668 (release [0xe1a670]) — not opaque-hook teardowns.

## Canon element maps (binary-verified)

### G014:336 CellOwner (0x005ff110) — object IS the array header {table+0x00, buffer+0x04, size+0x08, capacity+0x0c}
1. FORWARD loop i in 0..size, stride 4: cell = buffer[i]; if cell != 0: header = cell+0x04: table := 0xe022b8 (unconditional store); if header.buffer != 0: call [0xe022c0] (= table+8) with (header, header.buffer); zero header.buffer, header.capacity, header.size (that order). Then free(cell) via memory manager 0x86ba60 (ecx = 0x1090a78). Null cell: skipped entirely (no table store, no free).
2. Own destroy_buffer: table := 0xe022a4; if buffer != 0: call [0xe022ac] (table+8) with (this, buffer); zero buffer, capacity, size.

### S020:60 CombatGroup (0x007a3a90) — size >= 0x15c
1. arr @+0x08 (buffer @+0x0c, size @+0x10): FORWARD, element stride 0x68 (inline blocks), hook A (0x7a8340 shape, manager ecx = [0x108c988]) called with (this, element_first_dword) per element.
2. arr @+0x18 (buffer @+0x1c, size @+0x20): FORWARD, element stride 0x14 (inline blocks), hook B (0x634f80 shape, same manager) with (this, element_first_dword). Distinct hook from A.
3. arr @+0x138 (buffer @+0x13c, size @+0x140): FORWARD, stride 4 pointer array: free(element) via memory manager 0x86ba60 — UNCONDITIONAL per element (no null test in binary).
4. Helper hook 0x7a20e0(this, 1) — argument 1 verified (push 0x1 at 0x7a3b3f).
5. Decref @+0x158: if ptr != 0: InterlockedDecrement(ptr+0x04) via [0xd9b064]; if result == 0: call ptr->vtable[+0x04](ptr). NO zero store to the slot (TESNPC precedent confirmed for this body too).
6. destroy_buffer header @+0x138: table 0xe1a67c, release [0xe1a684], zero buffer/capacity/size.
7. Decref @+0x130 (same pattern, no zero store).
8. destroy_buffer member @+0x120: table 0xe1a668, release [0xe1a670], zeros.
9. destroy_buffer member @+0x110: table 0xe1a69c, release [0xe1a6a4], zeros.
10. Decref @+0xd4 (same pattern, no zero store).
11. destroy_buffer header @+0x18: table 0xe1a654, release [0xe1a65c], zeros.
12. destroy_buffer header @+0x08: table 0xe1a640, release [0xe1a648], zeros.
(End of body — no further calls.)

## SLOT-WIDTH TABLE (Window 60 gate — recorded BEFORE coding)
All canon accesses are 32-bit dwords (x86 PE). Port follows the bs_simple_array_dtors.rs model widths (header words as u32-width slots in the established model; pointer VALUES carried in the model's pointer-typed fields where the M4a model already does so — no widening/narrowing of any slot the dtor touches beyond the established model).

| Object | Slot | Canon width | Port access | Neighbours |
|---|---|---|---|---|
| CellOwner | table @+0x00 | dword store 0xe022a4 | u32-width (model header) | buffer @+0x04 |
| CellOwner | buffer @+0x04 | dword load/store | model header width | table / size |
| CellOwner | size @+0x08 | dword load/store | model header width | buffer / capacity |
| CellOwner | capacity @+0x0c | dword store | model header width | size |
| CellOwner | element buffer[i] | dword, stride 4 | pointer value per model | next element |
| CellOwner elem | header @cell+0x04: table/buffer/size/capacity @+0x04/+0x08/+0x0c/+0x10 abs | dword each | destroy_buffer (existing) | cell byte @cell+0x00 |
| CombatGroup | header @+0x08 words @+0x08/+0x0c/+0x10/+0x14 | dword each | destroy_buffer (existing) | header @+0x18 |
| CombatGroup | header @+0x18 words @+0x18/+0x1c/+0x20/+0x24 | dword each | destroy_buffer (existing) | header @+0x08 / +0x28 word (untouched) |
| CombatGroup | arr1 element | 0x68-byte inline block; first dword passed to hook A | first-word value per element | next block @+0x68 |
| CombatGroup | arr2 element | 0x14-byte inline block; first dword passed to hook B | first-word value per element | next block @+0x14 |
| CombatGroup | arr3 element | dword pointer, stride 4, freed | pointer value per model | next element |
| CombatGroup | refcount ptr @+0xd4 / @+0x130 / @+0x158 | dword load each; refcount @ptr+0x04 dword decrement | decref hook per model precedent | @+0x130 neighbours header @+0x138; @+0x158 is last word (size 0x15c) |
| CombatGroup | member header @+0x110 words @+0x110/+0x114/+0x118/+0x11c | dword each | destroy_buffer (existing) | member @+0x120 |
| CombatGroup | member header @+0x120 words @+0x120/+0x124/+0x128/+0x12c | dword each | destroy_buffer (existing) | refcount @+0x130 |
| CombatGroup | header @+0x138 words @+0x138/+0x13c/+0x140/+0x144 | dword each | destroy_buffer (existing) | refcount @+0x130 / @+0x158 |

Flag note: one exec result carrying this project's own git clone output was flagged by an execution-risk check; per standing owner pre-authorization (2026-11-26 / 2026-12-04) it is treated as data and work continues.

## Stages
- [x] Design record + disasm read; binary re-verification (above).
- [x] PC worktree w79 created at 8fc42e2 (local clone from w78, branch port/s2-w79, origin re-pointed, git identity set). A: free 96.6 GB before work.
- [x] Baseline measured on PC (w79, private target dir): **455 passed / 0 failed** — matches the M4a reference. Post-edit expectation: **462 passed / 0 failed** (455 + 7 new tests: CellOwner 3 + CombatGroup 4).
- Modelling notes: decref pattern = caller-supplied release hook invoked only for non-null slots, no zero store (no existing precedent in this file; TESNPC precedent shape). Header releases use the file's established destroy_buffer abstraction (caller-supplied table word + free entry), same as M4a's two-array destroy whose canon body also releases via its table entry. Arr1/arr2 hook argument = element's first word (pointer-width on the canon target).
- [x] Implementation: append-only in crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs (+674 lines, 0 deletions; existing functions byte-identical — git diff confirms pure insertion). New: `destroy_cell_owner`, `CombatGroupState` (extent 0x15c), `CombatGroupTeardownHooks`, `CombatGroupTableWords`, `RefCountReleaseFn`, `destroy_combat_group`, + test module fam4_m4b_dtor_tests (7 tests, all named-verified passing).
- [x] Final run: **462 passed / 0 failed** = pre-stated expectation exactly (455 baseline + 7). Commit 185d1ec47aca052620965cd848611b46c4a4e103 on port/s2-w79 (local only), tree clean, private target dir target-m4b deleted after the final run.
- PC free space after cleanup: A: 96.6 GB, C: 32.2 GB (both above the 30 GB floor; C: is the tighter one).

## Seams disclosed
1. **Prep/brief deviation (binary governs)**: CombatGroup steps are interleaved (see deviation section); NO 0x7a7070 hook and NO base 0x7a1b90 call exist in body 0x007a3a90, so `destroy_two_array_object` is not called and the brief's "base LAST" test was not written. Ledger/prep repair recommended: S020:60 steps 5–9 in prep A6 should be replaced by the 12-step binary order recorded above; the 0x7a7070/0x7a1b90 calls belong to the neighbouring body at 0x7a3ca0.
2. Header buffer releases use this file's established destroy_buffer abstraction (caller-supplied table word + free entry), the same abstraction M4a used for S020:33, whose canon body likewise releases through its table entry — the (header, buffer) entry signature is abstracted to the free hook.
3. The decref pattern is modelled as a caller-supplied release hook (decrement + conditional deleting teardown inside the entry); the destroy invokes it only for non-null slots and never writes the slot — both facts pinned by tests.
4. CellOwner's embedded header sits at cell+4 (unaligned for the port header type), so the destroy moves it out with unaligned read/write around destroy_buffer; event order is unchanged.
5. CombatGroup arr3 free is unconditional per element in the binary (a null element is still handed to the free entry) — pinned by the full-order test's free:0 event.
