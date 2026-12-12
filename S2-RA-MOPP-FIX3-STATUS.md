# S2-RA-MOPP-FIX3 — VM scoped independent element re-audit (READ-ONLY)

Lane: S2-RA-MOPP-FIX3 (VM, read-only — no builds, no tests, no flips, no code changes).
Scope: exactly the 10 FIX3 rows fixed by S2-W2-MOPP-FIX3 at w26 @ **a9b97f5** (parent 4970aad;
HEAD + clean tree verified via PC SSH `git log`/`git status`; full diff 765 lines, +385/−85 over
`crates/fo3_physics/src/mopp/assembler.rs` and `splitter.rs`, obtained read-only via PC git;
both HEAD files pulled to `step2-scratch-ra-mopp-fix3/port/` and audited in full at the audited
functions). Canon: ledger traces `audit/chunks/ledger-G308.tsv` / `ledger-G312.tsv`,
f3_decomp bodies (hkpmoppdefaultassembler.cpp / hkpmoppdefaultsplitter.cpp), binary
`playercam-work/Fallout3.exe` disassembly (capstone) arbitrating where used below.
No tool result was flagged during this lane.

## Verdict totals: PASS 6 / MISMATCH 4 / UNPROVEN 0

## Per-row element verdicts

### G308 hkpmoppdefaultassembler

- **00a86b20 solve_child_scale — PASS.** The one RA differing element is fixed at both feed
  sites: `solve_child_scale` now feeds `shift_budget(parent.resolution, child.significant_bits)`;
  `ScaleTarget::from_info` populates it from `AssemblerNodeInfo::max_extents_significant_bits`
  (canon field at offset 8) and `from_region` from `QuantizedRegion::bits_level`, which
  `calc_bits_level` defines as exactly that same computed quantity. All other elements were
  RA-PASS and the diff touches nothing else in the body.
- **00a86c10 Recurse / pre_calc_scale — MISMATCH (element (3) sub-element, binary-proven).**
  Element (1) PASS in both port variants: the Kd variant now builds each child info through
  `AssemblerNodeInfo::new_child` (clone parent → CopyOffsets → BuildScaledRanges → level+1 →
  flag cleared → calc-bits), the exact canon stCtx sequence; the MoppNode variant already used
  `new_child` and still does. Element (2) PASS in both variants: the pre-check is now the direct
  canon test `shift_budget(parent_ctx.current_bits_resolution, ctx.max_extents_significant_bits) > 2`,
  replacing `solve_child_scale().count > 2`. Element (3) PARTIAL → MISMATCH: the product is now
  computed in f64 with the correct constant (binary @0xe012a0 = 0.8999999761581421 = (double)(0.9f),
  matching the port's `(0.9f32 as f64)`, operand order f3c × 0.9 × prev matches binary
  0xa86cf4–0xa86cfe), **but the binary then narrows the double product to float before the
  conversion call** (`fstp dword ptr [esp+0x2c]`, then the float is passed to FUN_00954d20 at
  0xa86d0d; decomp signature `extern int FUN_00954d20(float)` confirms the float parameter),
  and the port converts the un-narrowed f64 product (`(... as f64).round() as i32`).
  Distinguishing inputs are constructible: a product lying within f32-ulp/2 below a .5 boundary
  at a power-of-two crossing rounds to a different integer in canon (via the narrowed float)
  than in the port, changing the bit-count k and the returned level. The conversion mode itself
  (round-to-nearest, the port's `round()`) is the one RA already accepted for the sibling
  FUN_00954d20 call in this same body and is NOT flagged. One-line fix: narrow first, i.e.
  convert `(product as f32)` with the existing round conversion. Row stays MISMATCH until then.
- **00a88610 assemble() — MISMATCH (element (4) partial, binary-proven).**
  Element (1) PASS: the root chunk code is now copied into the pre-existing live stream
  (`copy_code_and_embed_terminals(..., &mut self.code, ...)` after the saved stream is restored),
  no fresh destination is assigned. Element (2) PASS: `ChunkStreams.has_converter` is wired from
  the new `chunk_compressor_present` field (default false = previous behaviour for other callers)
  instead of a hardcoded `false`. Element (3) PASS: the chunk slot is grown at chunk-path entry
  (canon's expandOne, before the dummy phase) and after the merge the record is stored as
  `code = clone of the live stream, code_size = live stream pos` — exactly canon's
  `rootChunk.m_code = self->m_code` (the live stream at that point) + addReference share +
  `m_codeSize = getPos()`. Element (4) PARTIAL → MISMATCH: the terminal path is fixed and
  binary-verified by this lane (disasm 0xa87db0: metric context propagation at entry and at the
  leaf, assemble_terminal call 0xa87710, append of *node->values = the port's `first_value`,
  leaf result = stream-delta + metric cost(&value, 1); internal path: pre-step 0xa86fc0,
  maximum-side child (+0x74) recursed before minimum-side (+0x70) with new_child refresh,
  per-child cost = stream delta + metric cost when the metric is set and the value list is
  non-empty, assemble_internal_node 0xa87770, total = child costs + split size + merged metric
  cost — all matching the port's rewrite, including the binary's cost-based total where the
  decomp twin writes sizes). **Still missing from the port's `calc_chunk_points`: the collapse
  loop that both canon forms of this body contain** (binary 0xa880ae–0xa881d8: while
  size ≥ limit − base, grow the settings pair array, store pair.second = base + cost + 5,
  assign the selected child's index field, adjust stream position and node/chunk offsets,
  recompute size) **and the output rebuild that follows it** (binary 0xa881e2+: output cleared,
  then only the non-collapsed sides' values are inserted; the port always emits both sides'
  values and never touches pairs, indexes or offsets). The fix lane's record does not mention
  either element. Row stays MISMATCH.
- **00e084f0 size_subtree_for_chunks — PASS.** The one RA differing element is fixed: the
  collapse loop's grown pair is pushed as `(0, base + cost + 5)` — pair.first keeps its
  default 0, only pair.second is assigned, matching the ledger trace. All other elements were
  RA-PASS and are untouched.
- **00e08a60 assemble_sub_node_into_chunks — MISMATCH (seams (3) and (4) both blocking; see
  seam judgements).** Element (1) PASS: registration now goes through `register_sub_stream`,
  which performs the `write_code_reference` call the old inline copy omitted, executed after
  the saved stream is restored, as in canon. Element (2) PASS: the entry is read before the
  recursion and both the scratch stream and the entry stream are created with the entry's
  `owner_object_offset` instead of the hardcoded 0x100000.
- **00e09450 destroy_buffer — PASS.** All RA-missing elements now present in canon order:
  interim teardown tag store (0x010ea5dc), length reset, conditional array release gated on
  the do-not-deallocate flag with released byte count = (capacity & 0x3fffffff) × 32, data
  nulled, capacity set to 0x80000000, base tag store (0x0102e388). Tag values are named
  constants, not decompiler identifiers.

### G312 hkpmoppdefaultsplitter

- **00a89550 NodePool::allocate_node — PASS.** The missing canon accumulation call now runs
  before the axis addRange loop: `allocate_node` takes the element range and calls
  `self.match_range_to_node(nodes, elements, node_index)` — the port's existing RA-PASS
  implementation of the same callee body (decomp hkpmoppdefaultsplitter.cpp:187-209 order
  confirmed: accumulation call, then the 3-axis addRange loop). All other elements were
  RA-PASS / non-material per RA.
- **00a89840 build_split_tree — MISMATCH (seams (2) and (3) blocking; see seam judgements).**
  Element (1) PASS: the invented `compute_node_ranges` is gone; `accumulate_list_into_node`
  implements the canon FUN_00e098b0 body element-for-element (verified against decomp
  hkpmoppdefaultsplitter.cpp:1228-1257: minimum/maximum from the first item, per-item
  classifier outputs via the new `add_range_values` vtable default, maxResults, the
  interleaved bounds[i] / bounds[i+1] min/max updates with bounds[0]=~0, bounds[1]=0,
  count/minimum/maximum stored at the end into field08 / fields24[0..6] per the NodeBounds
  layout at :1211-1220), and it is called at the canon position in `build_split_tree`
  (after the evaluate loops, before the triangle-normal classify). Two no-defined-observable
  notes, neither blocking: the port zero-initialises its local bounds[2..3] where canon
  accumulates into prior pooled-node contents (stale memory is not a defined canon
  observable), and the port indexes items[0] where canon reads the first element of a
  possibly-empty range (undefined in canon as well).
- **00a8a2c0 rebalance_ranges — PASS.** The quad form now sorts with the new
  `quick_sort_quad_elements`, verified line-for-line against the RA-PASS `quick_sort_elements`
  (same Hoare partition, middle pivot, recurse-left / loop-right structure) with the
  comparison on extent minimum, invoked as (p4, p4 + n − 1) under the canon n > 1 guard —
  equal-minimum QuadElements now keep the canon quicksort tie order instead of std sort's.
- **00a89b30 SplitProcessor::process — PASS.** All 3 RA differing elements fixed:
  (1) the argument is stored in the new `stored_arg` field (canon m_20 = iArg);
  (2) the injected `FnMut(&ProcessorJob) -> i32` closure is gone — the processor owns its
  `builder` and node arena and calls its own `build_split_tree(None, job list, 0, 0)`,
  canon's (0, &kJob, 0, 0) shape, the job list being the job's elements in input order;
  (3) free lists are built in prepend order (lists built by reverse iteration so the head
  is the last node added, and the builder's free list is chained through the nodes in that
  order, consistent with `pop_node`'s parent-link walk). All other elements were RA-matched
  and are untouched (settings store, job fields, num-bits loop, node count, getA/getB order,
  stack capacity, finish(result, num_nodes × 2), stack clear, return).

## Seam judgements (explicit, per brief)

- **00e08a60 element (3) — fixup-adjusting copy: BLOCKING (UNPROVEN, not non-blocking).**
  The BvBuilder-variant copy canon uses at this call site (decomp hkpmoppdefaultassembler.cpp:2858)
  does three things the port's `copy_code_and_embed_terminals` does not: it appends the source
  stream's fixup list to the destination's, re-based by (destination offset − source offset)
  (FUN_00e08320), and it calls the FUN_00e06480 synchronisation on both source and destination
  (the same element whose semantics are undeterminable in the still-UNPROVEN row 00e08470).
  The port function the fix lane cites matches only the OTHER canon definition of the copy
  (the a882d0-caller variant at :3537, which has neither element). A distinguishing input is
  constructible: a nested chunk-depth node inside the scratch recursion registers a sub-stream,
  writing a code reference whose fixup canon re-bases and attaches to the entry stream; the
  port records fixups only on the assembler's global list, in scratch coordinates, and never
  re-bases or attaches them. No "no constructible input distinguishes it" statement is
  available, so the seam blocks the row.
- **00e08a60 element (4) — terminal refs push: BLOCKING (MISMATCH/UNPROVEN).** Canon pushes
  `node->m_info->m_uiEdgeIndex`; the port still pushes `min_primitive_id`. Neither MoppNode
  nor AssemblerNodeInfo carries any field provably mapped to the edge index (the re-audit
  itself marked the mapping unproven, and the port's own doc comment on this function claims
  "edge index" while the code pushes the primitive id). The two quantities are independent
  in canon — a terminal whose info edge index differs from its minimum primitive id is a
  constructible input on which the outputs differ. The fix lane left the push unchanged
  rather than guessing, which is correct conduct, but the element is not proven and the row
  cannot PASS.
- **00a89840 element (2) — evaluate_split: BLOCKING (MISMATCH, modelled element unchanged).**
  The port's `evaluate_split` still decides by the caller-supplied `offsets[i] + plane.position`
  cost; canon's FUN_00e09be0 evaluation (binary body at 0xa891a0) drives a cost-function object
  whose ranking depends on the classified element distribution, not on plane position alone.
  Constructible distinguishing input: two candidate planes whose position-order and
  distribution-cost order disagree — canon and the port then choose different split planes,
  an observable difference in the built tree. The seam blocks the row.
- **00a89840 element (3) — split_list partition: BLOCKING (MISMATCH, unchanged).** Canon's
  partition (FUN_00e0a0b0, the quadrant classification the port's own `split_quad_range`
  implements for quad elements) classifies each element by quadrant against the node center
  from its extent; the port's `split_list` still partitions by `item.id < split_offset`.
  The partition result is a direct observable of `build_split_tree`, and port-representable
  inputs (an item set plus a chosen split offset) partition differently from canon for
  elements whose extents and ids disagree about the split — constructible, so the seam
  blocks the row. (That `SplitItem` carries no extent is the reason the fix could not be
  written in this lane; it does not make the behaviours indistinguishable.)

## Overlap judgement — 00a86c10 applied to both port variants: CONFIRMED-SAFE

The 00a86c10 fixes were applied to both `pre_calc_scale_recurse` (KdNode variant) and
`pre_calc_scale` (MoppNode variant) — the two port transcriptions of the one canon body.
The MoppNode variant already constructed child infos via `new_child`, so the overlap hunks
there are exactly elements (2) and (3) of this same row; no third function is involved.
Effect on already-flipped rows: none adverse. The remaining shared-surface changes in the
diff belong to their own rows' contracts — the `ScaleTarget` feed change is inside
00a86b20's own solve contract (flipped callers such as 00a87830 BuildRegion pass the same
objects canon passes; their own element streams are untouched and now compose with the
canon-correct callee), `register_sub_stream` and `copy_code_and_embed_terminals` bodies are
unchanged (only a call site in 00e08a60 now uses the former), `DefaultAssembler`'s two new
fields default to the previous behaviour (compressor absent, no records), and
`quick_sort_quad_elements` is new code used only by 00a8a2c0. No already-flipped row's
verdict is disturbed by this commit.

## Naming grep

Pattern `\bFUN_|\bDAT_|\bCls_|param_|\bunk_|GlobalObject` over the full fix diff
(4970aad..a9b97f5, 765 lines): **zero matches** (the tag values 0x010ea5dc / 0x0102e388
enter the code only as the named constants BUFFER_TEARDOWN_TAG / BUFFER_BASE_TAG).

## Exact PASS list (coordinator flip scope — 6 rows)

Pending the coordinator's PC batch at w26 @ a9b97f5 completing the chain (the VM check
S2-CK-MOPP-FIX3 is already CHECK-PASS at this HEAD, per STEP2-STATUS.md):

- G308: **00a86b20, 00e084f0, 00e09450**
- G312: **00a89550, 00a8a2c0, 00a89b30**

Held (MISMATCH, go to a fix lane): 00a86c10 (f32 narrowing of the f64 0.9 product before
conversion — one-cast fix), 00a88610 (calc_chunk_points collapse loop + output rebuild),
00e08a60 (fixup-append/sync copy elements + edge-index push), 00a89840 (evaluate_split cost
model + split_list quadrant partition).

Method note: every row audited element-by-element against the ledger canon trace and the
decomp body; binary disassembly arbitrated the 0.9 constant and conversion call (0xa86c10
body, 0xe012a0, FUN_00954d20 at 0x954d20) and the calcChunkPoints body (0xa87db0 incl. its
collapse loop at 0xa880ae+). No expected values were derived from port output. No builds,
tests, flips, commits or code changes were made by this lane; scratch lives in
`~/workspace/openfallout3/step2-scratch-ra-mopp-fix3/`.
