# S2-RA-F4-M4B — Re-audit of 185d1ec (port/s2-w79) — COMPLETE

Lane: S2-RA-F4-M4B (VM re-audit, READ-ONLY — no code/ledger edits made).
Subject: commit 185d1ec47aca052620965cd848611b46c4a4e103 on port/s2-w79, base 8fc42e2, one file crates/fo3_gamebryo_core/src/bs_simple_array_dtors.rs.
Rows: ledger-G014 line 336 (canon 0x005ff110, CellOwner); ledger-S020 line 60 (canon 0x007a3a90, CombatGroup).

## VERDICT: BOTH ROWS PASS
- G014:336 CellOwner — **PASS**
- S020:60 CombatGroup — **PASS**

## Provenance / integrity checks
- Exe MD5 verified: cca1519163124089e768cfe336c416a5 ✓ (p12-3-scratch/Fallout3.exe; all disassembly below is my own, capstone over that exe).
- Port file fetched from PC worktree A:\Project\openfo3-s2-w79 via ssh-pc.sh + scp (inline quoted options). Git blob SHA-1 verified: after CRLF/BOM normalisation of the transfer copy, blob hash = **e210539d8ab31b8f58c08f8ddaf373b6130e9be1**, exactly the PC `git ls-tree` value at 185d1ec ✓.
- Append-only confirmed: `git diff --numstat 8fc42e2 185d1ec` = 674 insertions / 0 deletions, 1 file; diff minus-lines are only the `---` header. Existing functions byte-identical; no flipped row in this file can have regressed (pure insertion; implementer-reported suite 455 baseline → 462/0 with the 7 new tests — count consistent with the 7 tests present in the diff, independently counted below).

## THREE-CLAIM ADJUDICATION for S020:60 (from MY disassembly of 0x007a3a90; body ends `ret` at 0x7a3c9e)
Complete call census of the body: 0x7a8340 (0x7a3ade), 0x634f80 (0x7a3b02), 0x86ba60 (0x7a3b2f), 0x7a20e0 (0x7a3b43), InterlockedDecrement via [0xd9b064] ×3 (0x7a3b61, 0x7a3bb0, 0x7a3c2c), vtable[+4] indirect ×3, table-entry calls [0xe1a684], [0xe1a670], [0xe1a6a4], [0xe1a65c], [0xe1a648]. SEH state bytes descend 7,6,5,4,3,2,1,0,−1 across the post-helper sequence.

1. **Claim (1) INTERLEAVED order — CONFIRMED.** Actual post-helper sequence in the binary: decref +0x158 (0x7a3b48, state 6) → destroy_buffer header +0x138 (table store 0xe1a67c @0x7a3b83, release [0xe1a684], state 5) → decref +0x130 (0x7a3b9d, state 4) → destroy_buffer member +0x120 (table 0xe1a668 @0x7a3bd2, release [0xe1a670], state 3) → destroy_buffer member +0x110 (table 0xe1a69c @0x7a3bff, release [0xe1a6a4], state 2) → decref +0xd4 (0x7a3c19, state 1) → destroy_buffer header +0x18 (table 0xe1a654 @0x7a3c47, release [0xe1a65c], state 0) → destroy_buffer header +0x08 (table 0xe1a640 @0x7a3c71, release [0xe1a648]). The +0x110/+0x120 members ARE array headers (buffer words read at +0x114/+0x124, destroy_buffer shape), not opaque hooks. Prep A6's grouped order (all decrefs → member hooks → all header destroys) is WRONG.
2. **Claim (2) NO 0x7a7070 call — CONFIRMED.** No call to 0x7a7070 exists anywhere in 0x7a3a90–0x7a3c9e (see census above). Prep A6 step 8 is wrong.
3. **Claim (3) NO base call to 0x7a1b90 — CONFIRMED.** No call to 0x7a1b90 exists in this body; header +0x18 uses table 0xe1a654 (not the base's 0xe1a6b0) and header +0x28 is never touched. Prep A6 step 9 is wrong.
- **Neighbour check (source-of-error explanation) — CONFIRMED.** Function at 0x7a3ca0: stores its argument to +0x28 (0x7a3ccf), calls **0x7a7070 at 0x7a3cd9**, sets +0x40/+0x44 and byte +0x2c=1, and calls **0x7a1b90 at 0x7a3d3a**; `ret 4` — a ctor/reset-shaped body. Both disputed calls live here, exactly as the implementer said; the prep conflated this neighbour with the destructor.
- **Consequence:** the implementer's omission of a "base destroy invoked" test is CORRECT — such a test would assert non-canon behaviour. The port rightly does not call the M4a two-array destroy from this body.

## Binary facts verified independently (CombatGroup)
- Loop 1 (arr +0x08): size [esi+0x10], buffer [esi+0x0c], FORWARD, edi += 0x68, hook A = call 0x7a8340 with (this, element first dword), manager ecx = [0x108c988] ✓.
- Loop 2 (arr +0x18): size +0x20, buffer +0x1c, FORWARD, edi += 0x14, hook B = call 0x634f80 (distinct from A), same manager ✓.
- Loop 3 (arr +0x138): size +0x140, buffer +0x13c, FORWARD index×4 pointer array; element loaded (0x7a3b26) and pushed/freed via 0x86ba60 with NO null test — unconditional, a null element is still freed ✓.
- Helper: `push 1` at 0x7a3b3f, call 0x7a20e0 — argument == 1 ✓.
- Decref pattern ×3 (+0x158/+0x130/+0xd4): non-null slots only; InterlockedDecrement(ptr+0x04) via [0xd9b064]; on zero, call ptr->vtable[+0x04](ptr); NO zero store to any slot anywhere in the body ✓.
- destroy_buffer shape in all five headers: table store unconditional; zeros (buffer +4, capacity +0xc, size +8, in that order) ONLY when buffer non-null (conditional jump skips them) ✓ — matches the file's pre-existing destroy_buffer exactly.

## G014:336 CellOwner (0x005ff110) — element record
Binary: forward loop ebp = 0..[edi+0x08], cell = [buffer + ebp*4] (stride 4 ✓); null cell → skip entirely (je 0x5ff183, increment only — no table store, no free) ✓. Live cell: esi = cell+4; table store 0xe022b8 @0x5ff15a UNCONDITIONAL; buffer word [cell+8] tested; if non-null call [0xe022c0] (= table+8) with (header, buffer), then zero buffer/capacity/size in that order (zeros skipped if buffer null); then free(cell) via 0x86ba60, ecx = 0x1090a78 ✓ destroy-before-free. Own destroy last: table 0xe022a4 @0x5ff198, release via [0xe022ac], same zero order, conditional on own buffer ✓.
Port `destroy_cell_owner`: forward `0..size` over buffer slots, null skip, per live cell destroy_buffer(element_vtable) then free(cell), own destroy_buffer(own_vtable) last — order and conditions match element by element.
- **Unaligned move-out/in judgement:** the port read_unaligned's the 16-byte header at cell+4, runs destroy_buffer on the copy, writes it back. Canon writes only: table word always; buffer/capacity/size only when buffer non-null. The write-back stores all four words, but for the buffer-null path the three untouched words are written back with the exact values just read (no observable state change, no intervening effect), and cell byte +0x00 is never touched (header starts at +4). Final memory state and effect order are identical to canon for every cell state (live/null cell × null/non-null embedded buffer). **Trace preserved — PASS.**

## S020:60 CombatGroup — port element record
Port `destroy_combat_group` (12 steps) matches my adjudicated binary order exactly: hook A loop (stride 0x68, first word) → hook B loop (stride 0x14, first word) → unconditional arr3 frees (incl. null) → helper(1) → decref +0x158 → destroy +0x138 → decref +0x130 → destroy +0x120 → destroy +0x110 → decref +0xd4 → destroy +0x18 → destroy +0x08. No 0x7a7070 hook, no base call — correct per adjudication. State layout: fields land at canon offsets 0x08/0x18/0xd4/0x110/0x120/0x130/0x138/0x158, extent 0x15c ✓.
Non-diverging observations (not failures): (a) port caches each loop's size where canon loop 3 re-reads [esi+0x140] per iteration — equivalent under the model, since the canon free entry (memory manager) cannot write this header; loops 1–2 cache in canon too. (b) Port loops are guarded on buffer non-null where canon bounds only on size — the divergent input class (null buffer with size > 0) makes canon dereference a null buffer, i.e. undefined behaviour, outside the 100% target by the owner's UB ruling.

## Width audit (Window 60 gate) — PASS
Implementer's slot-width table verified against the code: every header word accessed through the established BsSimpleArrayHeader (vtable/buffer pointer-width model words, size/capacity u32); refcount slots are individual *mut u8 fields (neighbours are reserved byte ranges / headers — no live dword neighbour is widened or swallowed, the F4-M1 FAIL shape is absent); arr1/arr2 first words read as single pointer-width words via read_unaligned at the exact strides; arr3 elements read as individual pointer slots, stride 4 in canon indexing. No slot the dtor touches is widened/narrowed beyond the file's established model.

## Tests (7 new, in fam4_m4b_dtor_tests) — sufficient
CellOwner ×3: forward order with exact addresses + null-cell silence + destroy-before-free + own destroy last; empty array → own buffer only; null buffer → table word only, size/capacity kept (pins canon's conditional zeros — including the embedded-header buffer-null case keeping size 5/capacity 6 in test 1). CombatGroup ×4: full 16-event interleaved order incl. `free:0` for the null arr3 element, helper:1, decref order +0x158→+0x130→+0xd4 interleaved with header frees, all five table words, and refcount slots retaining their values (no zero stores); distinct hooks A/B (separate value logs); null refcount slots skipped with only helper:1 firing and null-buffer headers keeping size/capacity; empty arrays → header frees in trace order. No base-destroy test — correct (see adjudication).
Naming grep on the diff: no FUN_/DAT_/Cls_/GlobalObjectO2/?? names ✓.

## Recommendation to coordinator
Prep record S2-F4-MODEL-PREP A6 (steps 5–9, the 0x7a7070 hook, the base-call claim, and the slice-table note "S020:60's base is M4a's S020:33 destroy") should be corrected to the 12-step binary order; the ledger rows themselves audit PASS as implemented. No FAIL, no diverging element in either row.
