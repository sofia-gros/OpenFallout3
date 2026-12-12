# S2-W2-MOPP-FIX3 — implementation (fix) lane for the 10 MOPP MISMATCH rows

State: DONE (2026-12-05). Commit **a9b97f5** on port/s2-w26
(A:\Project\openfo3-s2-w26), parent 4970aad, tree clean after commit.
Files changed: crates/fo3_physics/src/mopp/assembler.rs,
crates/fo3_physics/src/mopp/splitter.rs (+385 / −85). No builds/tests run
in this lane (coordinator pipeline: scoped re-audit → VM check → PC batch).

OWNER PRE-AUTHORIZATION: the owner pre-authorizes git, builds and tests on this
project's own worktrees (A:\Project\OpenFallout3, A:\Project\openfo3-* trees)
via the PC SSH helper, and reading this project's own git/build/test output
(standing instruction 2026-11-26; direct order 2026-12-04 23:33). Local
commits only — NO pushes, no GitHub writes. No tool result was flagged
during this lane.

Cross-scope caveat (from S2-RA-MOPP-FULL): the stream grow helper discrepancy
(0xcd head-fill vs zero-fill, size-0 → 16 vs 0) belongs to the grow helper's
own ledger row, NOT one of these 10 — the grow helper was NOT touched.

Naming grep on the committed diff (`\bFUN_|\bDAT_|\bCls_|param_|\bunk_|GlobalObject`):
zero matches.

## Per-row outcomes

### G308 hkpmoppdefaultassembler (canon: f3_decomp …/builder/assembler/hkpmoppdefaultassembler.cpp)

- **00a86b20 solve_child_scale — FIXED.** `shift_budget` is now fed the child's
  max-extents significant-bit count, not the element count: `ScaleTarget`'s
  field renamed to `significant_bits`, populated from
  `AssemblerNodeInfo::max_extents_significant_bits` / `QuantizedRegion::bits_level`.
  Canon evidence: decomp shift-budget body (hkpmoppdefaultassembler.cpp:460-470)
  reads the child object's field at offset 8; audit-verified NodeInfo layout
  puts maxExtentsSignificantBits at offset 8 (m_level 0, ignoreBand 4).
- **00a86c10 Recurse / pre_calc_scale — FIXED (all 3 elements).**
  (1) Child contexts are refreshed before recursing: the KdNode variant
  (`pre_calc_scale_recurse`) now builds the child info through the same
  copy-offsets + build-scaled-ranges + level/flag + calc-bits sequence the
  MoppNode variant already used (`AssemblerNodeInfo::new_child`); KdNode
  gained the range_start/range_end/offset_count/offsets fields the refresh
  reads. (2) The pre-check is now the canon shift-budget test
  `shift_budget(parent resolution, child significant bits) > 2`, replacing
  the substituted `solve_child_scale().count > 2`. (3) The 0.9 factor is
  computed in f64 (`(scale as f64) * (0.9f32 as f64) * (prev as f64)`),
  matching canon's double promotion.
  Canon evidence: ledger trace for 00a86c10 (child context construction
  sequence and the `FUN_00a86af0(a, c) > 2` pre-check; `double(0.9f)`).
  OVERLAP (named per brief): the same three fixes were applied to
  `pre_calc_scale`, the second port variant of this same canon body (the
  one `assemble()` actually calls) — leaving it divergent would have kept
  the row's canon body mismatched in the live path. No other flipped row
  is touched by this.
- **00a88610 assemble() — FIXED (all 4 elements).**
  (1) Chunk path now merges the root chunk code into the pre-existing live
  stream (`copy_code_and_embed_terminals` into `self.code`) instead of
  copying into a fresh destination stream and assigning it.
  (2) The compressor gate is wired from the assembler's new
  `chunk_compressor_present` field instead of hardcoded `false`.
  (3) The finished chunk record is stored: `chunk_records[chunk_id]` gets
  a clone of the live stream (the addReference share) and
  `code_size = live stream pos`, after the chunk slot is grown at chunk
  path entry (canon's expandOne).
  (4) `calc_chunk_points` rewritten from the binary-verified canon
  (disassembly of Fallout3.exe 0x00a87db0 re-derived in this lane):
  terminal → context propagation under metric, assemble_terminal call,
  append the node's first value, return measured size + metric cost;
  internal → pre-step, recurse maximum-side child then minimum-side
  child with refreshed child infos, assemble_internal_node for the split,
  total = child costs + split size + merged-values metric cost.
  Canon evidence: ledger trace for 00a88610 (chunk path element order);
  binary 0x00a87db0 (calls assemble_terminal 0xa87710, appends *node->values,
  child order +0x74 then +0x70, cost structure). Note: `assemble()` passes
  a metric-disabled ChunkSizeSettings to calc_chunk_points because the
  port's AssemblerParams carries no metric object — the metric elements
  are implemented and active for any caller that supplies settings.
- **00e084f0 size_subtree_for_chunks — FIXED.** The collapse loop's grown
  pair now keeps its first field at the default 0
  (`pairs.push((0, base + cost + 5))`); only the second field is assigned.
  Canon evidence: ledger trace (`pair.second = settings->base + cost + 5`,
  no assignment to pair.first).
- **00e08a60 assemble_sub_node_into_chunks — FIXED elements (1) and (2);
  elements (3) and (4) left as seams (below).**
  (1) Registration now goes through `register_sub_stream`, which writes
  the code reference — the previous inline copy omitted that call.
  (2) Both the scratch stream and the entry stream are created with the
  entry's `owner_object_offset` (new `ChunkStreamEntry::owner_object_offset`,
  fed by `ChunkStreams::entry_owner_object_offset` for on-demand entries;
  the entry is now read before the recursion, as in canon) instead of the
  hardcoded 0x100000.
  Canon evidence: decomp body hkpmoppdefaultassembler.cpp:2906-2950
  (writer/entry streams constructed from the entry's owner-object offset;
  trailing register call).
- **00e09450 destroy_buffer — FIXED.** `RefCountedBuffer::destroy_buffer`
  now performs the full canon sequence: store the interim teardown tag
  (0x010ea5dc), reset the length, conditionally release the array when
  the do-not-deallocate flag is absent (released byte count = masked
  capacity × 32), null the data, set capacity to 0x80000000, store the
  base tag (0x0102e388). Tag values are named constants
  (`BUFFER_TEARDOWN_TAG` / `BUFFER_BASE_TAG`), not decompiler identifiers.
  Canon evidence: ledger trace for 00e09450.

### G312 hkpmoppdefaultsplitter (canon: f3_decomp …/builder/splitter/hkpmoppdefaultsplitter.cpp)

- **00a89550 NodePool::allocate_node — FIXED.** The canon accumulation
  call now runs before the axis addRange loop:
  `allocate_node` takes the element range and calls
  `self.match_range_to_node(nodes, elements, node_index)` (the port's
  existing, PASS-audited implementation of that same callee body).
  Canon evidence: decomp hkpmoppdefaultsplitter.cpp:187-209 (AllocateNode
  calls the accumulation before the addRange loop) and :1228-1257 (the
  callee body = the accumulation `match_range_to_node` implements).
- **00a89840 build_split_tree — element (1) FIXED; elements (2) and (3)
  left as seams (below).** The invented `compute_node_ranges` (per-axis
  classify with a default plane, overwriting the node's ranges) is
  replaced by `accumulate_list_into_node`, implementing the canon
  accumulation element stream: iterate items, classifier produces each
  item's output values (new `SplitClassifier::add_range_values` vtable
  method, default produces none), store count / minimum / maximum /
  max-results / per-result bounds into the node's accumulation fields
  (field08, fields24[0..7] — offsets fixed by the NodeBounds layout in
  the decomp, hkpmoppdefaultsplitter.cpp:1211-1220, against the
  audit-verified SplitNode layout; the binary build at 0xa89840 calls
  the same folded accumulation body at 0xa88e70 with the classifier at
  the same this+0x28 handler slot).
- **00a8a2c0 rebalance_ranges — FIXED.** The quad form now sorts with
  `quick_sort_quad_elements` — the canon Hoare-partition quicksort over
  the extent minimum, mirroring `quick_sort_elements` element-for-element
  — instead of the standard library sort, so equal-minimum records keep
  the canon tie order. Canon evidence: ledger trace for 00a8a2c0 (the
  sort call in the rebalance body) + the PASS-audited quicksort twin row
  00e0ab60.
- **00a89b30 SplitProcessor::process — FIXED (all 3 elements).**
  (1) The argument is stored: new `stored_arg` field assigned from the
  parameter (was explicitly discarded). (2) Free lists are built in
  prepend order (head = last node added), matching canon's push-front
  construction. (3) The injected `FnMut(&ProcessorJob) -> i32` closure
  parameter is gone: the processor owns its builder (`builder` field,
  plus the split-node `nodes` arena) and `process` calls its own
  `build_split_tree(None, job list, 0, 0)` — canon's call shape
  (parent 0, job as list, side 0, depth 0). The job's initial list is
  its elements in input order, represented by index (the port's
  stand-in for the input element array, whose storage the original
  reads through the buffers' base pointer). Canon evidence: ledger
  trace for 00a89b30 (m_20 = iArg store; pool push loops; the
  processor's own tree-build call with (0, &kJob, 0, 0)).

## Seams left (canon proven, port type model cannot express the element)

- **00e08a60 element (3) — fixup-adjusting copy.** Canon's copy appends
  the source stream's fixup list to the destination's, re-based by the
  offset difference. The streams in this port function are
  `ReverseCodeStream`, which carries no per-stream fixup list (fixups
  are recorded on the assembler, not the stream), so the append step has
  no data to act on; the copy itself (`copy_code_and_embed_terminals`)
  already matches the canon copy's byte-level element stream (padding
  formula, converter gate, ref embedding, source copy, growth return).
  Missing evidence: none on the canon side — the blocker is the port's
  stream type; closing it needs a fixup list on ReverseCodeStream, a
  shared-type change outside this lane's 10 rows.
- **00e08a60 element (4) — terminal refs push.** Canon pushes the node's
  info edge index; the port's MoppNode has no field provably mapped to
  it (the re-audit itself marked this mapping unproven). The push of
  `min_primitive_id` is left unchanged rather than guessed.
- **00a89840 element (2) — evaluate_split.** The canon evaluation body
  exists only in the binary (0x00a891a0, re-located in this lane from
  the build function's call sites); it drives a cost-function object
  the port's SplitBuilder does not have (no counterpart type in this
  canon unit — the cost function is a separate canon file) and
  classifier virtuals the port trait does not expose. Implementing it
  would require inventing the cost model. The port's modelled
  `evaluate_split` is left unchanged.
- **00a89840 element (3) — split_list partition.** Canon's partition
  (binary body at 0x00a89680, the same body the port's `split_quad_range`
  implements for quad elements) classifies elements by quadrant against
  the node center using each element's extent; the port's `SplitItem`
  carries only an id, no extent, so the classification cannot run on
  this list type. The id-threshold partition is left unchanged.

## Overlaps with already-flipped rows

- 00a86c10's fixes were applied to both port variants of the one canon
  body (`pre_calc_scale_recurse` and `pre_calc_scale`); named above.
- `ScaleTarget::significant_bits` (00a86b20) is shared by every
  solve_child_scale caller — the change is the canon-required feed for
  the whole solve family, as the audit's differing element states.
- No other flipped row's behaviour was changed; the grow helper caveat
  was left untouched per the brief.
