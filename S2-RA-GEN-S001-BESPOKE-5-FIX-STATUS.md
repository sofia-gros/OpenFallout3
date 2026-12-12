# S2-RA-GEN-S001-BESPOKE-5-FIX — STATUS (independent re-audit of fix commit)

Lane: S2-RA-GEN-S001-BESPOKE-5-FIX (VM-side independent element re-audit)
Target: commit b1db4de01d0f32bd1f0661691d4450fcc64604e0 on port/s2-w27, stacked on f63768e3739ee691222f06687017e0d4b77add51 — HEAD, parent and clean tree verified read-only on the PC.
Scope: ONLY L312 0x0040b160 (extra_data.rs) and L88 0x00403360 (flag_predicates.rs)
Exe: VM copy MD5 cca1519163124089e768cfe336c416a5 — VERIFIED.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-bespoke5-fix/ (dis2.py, disasm.txt, fetched .rs at both revs, diff-extra.txt, diff-flag.txt)
Fetch proof: per-file `git show` from PC at both revs; files were already LF (CRLF-normalisation was a no-op). Blob SHA-1 computed locally from the fetched bytes matches `git ls-tree` on the PC exactly for all four files:
- extra_data f63768e 603383fbcd6e40651bb411bd002edc76157e02b3 / b1db4de 7b1fb33fcd499e1f33e22b50ac920eb8ffdc64c9
- flag_predicates f63768e 24d656c95a0314ef77a7b841c27bca3c2e3d2e69 / b1db4de a7522a62bda1dccd03c3a08a4961cc7ffeec80a4
PC `git diff --stat f63768e b1db4de`: 2 files changed, 61 insertions(+), 28 deletions(-) — matches the fix lane's claim.

## RESULT: 2 PASS / 0 FAIL — both rows may flip

## Diff-scope audit
Local unified diff of the fetched files = exactly 4 hunks, all inside the two rows:
- extra_data.rs: (1) doc + body of `set_float_for_type_37_at_dword_0`; (2) its test (renamed `set_float_for_type_37_stores_or_creates_when_absent`).
- flag_predicates.rs: (1) doc + the two gate blocks of `EffectChain::total_for` (signature and all other elements untouched); (2) its test `effect_chain_total_adds_and_subtracts_gated_items`.
NOTHING outside the two rows' bodies + their two tests changed. `#[test]` counts identical at both revs (extra_data 161, flag_predicates 90) — both tests replaced 1:1, consistent with the fix lane's stated 274 passed / 0 failed.

## L312 0x0040b160 — PASS
Binary re-verified instruction by instruction (capstone, this audit):
- Present branch: push 0x25, call 0x40a4c0; non-null → `fld [esp+0x1c]; fstp [eax+0xC]` (0x40b18f–0x40b193).
- Absent branch 0x40b1a9–0x40b1db: push 0x10, ecx = allocator object 0x1090a78, call 0x86b930; on non-null, float arg passed to ctor 0x41d330; result (or null) pushed to add 0x40a320.
- Ctor 0x41d330 re-verified: `[obj]=0xdb5880` (vtable), `byte [obj+4]=0x25`, `[obj+8]=0`, `[obj+0xC]=float arg`, ret 4.
- Add 0x40a320 re-verified: selector byte table at 0x40a3c8 read from exe bytes myself = selector 0 (prepend) at indices {0,1,2,9,31} → types {0x0C,0x0D,0x0E,0x15,0x2B}; type 37 (index 0x19) has selector 1 → append path 0x40a3a4 (walk +8 links to tail), then presence bit set (byte list+8+(type>>3), bit (type&7)).
- Fix matches the success path element for element: present → `get_extra_data_mut(37)` + store at PAYLOAD_OFFSET (verified constant = 0xC, payload dword 0), no other payload touched; absent → `add_entry_at_tail(BsExtraData::new_for_type_37(value))`, where the ctor model is `Self::new(37, vec![value.to_bits()])` (type byte 37, empty next, float bits at payload dword 0 — the ctor's exact stores; the vtable dword is not computation in the model) and `add_entry_at_tail` appends at the tail and sets the same presence flag.
- JUDGEMENT (explicit, per brief): the allocator-failure path is judged UB-class and excluded — on allocation failure canon passes null into 0x40a320, which dereferences it (`movzx eax, byte [edi+4]`), so no defined canon result exists to match (owner 2026-12-05 ruling). Only the success path is judged, and it matches.
- Test rewritten correctly: pins creation on an empty list (payload dword 0 = 2.5 bits, read back through the flag-gated lookup), a second call taking the present branch (-0.25), and payload preservation on the present branch (pre-seeded payload dword 1 = 0x77 survives — a recreate-implementation would lose it). Expectations are canon's, not the old model's.

## L88 0x00403360 — PASS
Stack mapping re-verified from the binary myself: prologue `sub esp,8` + pushes of ebp/ebx/esi/edi put arg1 at [esp+0x1C], arg2 at [esp+0x20], arg3 at [esp+0x24] in the loop body; both exits are `ret 0xC` (3 stack args).
- arg1: compared against holder field [ebx+0x98] at 0x403394.
- arg3 ([esp+0x24], 0x40339e–0x4033bc): bypass on 0x49; otherwise table entry (index = holder's +0x98 value, `shl 4 + 0xf462b8`, dword 0) bit 1 set AND holder field [ebx+0x9C] != arg3 → skip. Evaluated FIRST.
- arg2 ([esp+0x20], 0x4033be–0x4033ca): bypass on 3; otherwise item field [esi+0xC] != arg2 → skip. Evaluated SECOND.
- Fix restores exactly this positional mapping in `total_for(table, archetype, range, associated)`: `associated` (3rd param) carries the 0x49 bypass + table-bit-1-gated `holder.range_value` (+0x9C) compare, evaluated first; `range` (2nd param) carries the 3 bypass + `item.presence` (+0xC) compare, evaluated second. All other elements are byte-identical to the RA-verified version (the diff touches only the two gate blocks + doc).
- Test expectations recomputed from canon against the fixture (base/count/presence per item; holders idx/range 2/7, 2/7-sub, 1/7, 2/8, 2/7, 2/7-suppressed; table entry 2 dword 0 = 0b10, bit 1 set): (2,7,1) → 0 (DISCRIMINATING: arg2=7 gates presence 1 for every item; the swapped model yields 28 — verified by hand), (2,3,0x49) → 128, (2,1,7) → 28, (2,3,7) → 28, (2,1,0x49) → 128, (2,2,0x49) → 0, bit-1-clear table with (2,1,999) → 128, empty chain → 0. All eight expectations in the rewritten test are canon-computed and correct.

## Naming grep
Committed diff (both files) grepped: no `FUN_`, `DAT_`, `Cls_`, `GlobalObjectO2`, and no canon addresses (0x0040…/0x0041… forms or raw addresses) in code, comments, or tests. CLEAN.

## Gate-marker summary for the batch lane
- PASS (2): L312 0x0040b160 (create-on-absent branch now present: construct type-37 entry with the float argument + tail-add, matching allocator-success canon; allocator-failure path UB-class, excluded by owner ruling) and L88 0x00403360 (arg2 = 3-bypass presence gate on item +0xC; arg3 = 0x49-bypass holder-range gate on +0x9C via table dword-0 bit 1, arg3 gate evaluated first) — flip permitted for both.
- FAIL (0).
- No extra changes in the commit beyond the two rows and their two tests.
