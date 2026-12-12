# S2-RA-MOPP-FIX4 — VM scoped independent element re-audit (READ-ONLY)

Lane: S2-RA-MOPP-FIX4 (VM, read-only — no builds, no tests, no flips, no code changes).
Scope: exactly the 4 FIX4 rows fixed by S2-W2-MOPP-FIX4 at w26 @ **2b48305**
(commit 2b4830533f97e0d49d7566659edfb3bf9266f3bf, parent a9b97f5; full diff 682 lines,
+370/−65 over assembler.rs / mod.rs / splitter.rs, obtained read-only via PC git;
HEAD copies of all 3 files pulled to `step2-scratch-ra-mopp-fix4/port/` and audited in
full at the audited functions). Canon: ledger traces `audit/chunks/ledger-G308.tsv` /
`ledger-G312.tsv`, f3_decomp bodies (hkpmoppdefaultassembler.cpp,
hkpmoppdefaultsplitter.cpp, hkpmoppcodegenerator.cpp, f3staging/f3iso_00a87db0_o2.cpp),
binary `playercam-work/Fallout3.exe` disassembly (capstone, this lane) arbitrating.
No tool result was flagged during this lane.

## Verdict totals: PASS 1 / MISMATCH 1 / UNPROVEN 2

## Per-row element verdicts

### G308 hkpmoppdefaultassembler

- **00a86c10 Recurse / pre_calc_scale — PASS.** The one element held by RA-FIX3 is fixed
  exactly as prescribed, in both port variants (`pre_calc_scale_recurse` assembler.rs:1813
  and `pre_calc_scale` assembler.rs:2667): the f64 product
  `params.scale × (0.9f32 as f64) × prev` (operand order as binary-verified by RA-FIX3) is
  now narrowed to float first — `((…) as f32)` — and only then converted through
  `float_to_int_round` (mod.rs:229, `value.round() as i32` on an f32 — the round-to-nearest
  conversion RA-FIX3 already accepted for the FUN_00954d20 call in this body). This matches
  the binary sequence (f64 product → `fstp dword` → float conversion call). Elements (1)
  (child-info refresh via new_child) and (2) (direct shift-budget pre-check) were FIX3-PASS
  in both variants and are untouched by this diff. No other element of the row changed.
- **00a88610 assemble() / calc_chunk_points — MISMATCH (collapse constant, binary- and
  decomp-proven).** The collapse loop and output rebuild RA-FIX3 found missing are now
  present, and most of their elements verify element-exact against the decomp twin
  (f3staging/f3iso_00a87db0_o2.cpp, the isolated byte-verified transcription of this body)
  and the binary (0xa87db0, collapse loop 0xa880ae–0xa881d8, rebuild 0xa881e2+):
  selection `highCost > lowCost → high, else low` ✓; pair grown as (0, base + cost + 5)
  with pair.first untouched ✓; selected child's index field = pair index ✓; low child's
  offset adjusted only when lowRemoved, high child's and node's always ✓; output cleared
  then rebuilt low-then-high from the non-collapsed sides ✓; merged list low-then-high ✓;
  total = per-child costs + split size + merged metric cost (the binary's cost-based
  total, as RA-FIX3 already established against the twin's size-based text) ✓; settings
  now taken from the assembler's own `chunk_size_settings` member (canon reads the
  settings from this+0x14) and restored around the dummy-phase call, replacing the
  invented zeroed local ✓. **One element differs: the collapse constant.** Canon replaces
  the collapsed child's cost with **3** and adjusts stream position and all three chunk
  offsets by **3 − oldSize**: binary `mov dword ptr [esp+0x18], 3` / `mov dword ptr
  [esp+0x14], 3` (0xa8811f / 0xa8814f), `mov edx, 3; sub edx, eax` feeding the stream-pos
  add (0xa88196–9d) and both child/node offset adds (0xa881b2 / 0xa881bf / 0xa881c9);
  twin: `highCost = 3; size = lowRemoved ? splitSize + 6 : splitSize + lowCost + 3;`
  `writer->count += 3 - oldSize; …->offset += 3 - oldSize`. The port uses **5** throughout
  (assembler.rs: `max_cost = 5` / `min_cost = 5`, totals `split_size + 10` /
  `split_size + other + 5`, `self.code.pos += 5 - old_size`, all three
  `chunk_offset += 5 - old_size`) — it imported the pair.second's separate +5 into the
  collapse arithmetic. Distinguishing inputs are constructible: any internal node whose
  total reaches limit − base (one collapse) returns a different total and leaves a
  different stream position and node/child chunk offsets; boundary totals also change
  whether the second collapse fires. One-constant fix (5→3 in the cost replacement, the
  total recompute, and the pos/offset deltas; pair.second keeps its +5). Row stays
  MISMATCH until then.
- **00e08a60 assemble_sub_node_into_chunks — UNPROVEN (held solely by the two stream
  synchronisation calls; every other element now PASS).**
  Elements (1) (registration via the code-reference writer) and (2) (entry-sized streams
  from the entry's owner offset) were FIX3-PASS and are untouched.
  Element (3) fixup append — **now PASS**: the new
  `copy_code_and_embed_terminals_with_fixups` performs the plain embed+copy, then appends
  the source stream's fixups to the destination's with `offset + (destination.pos −
  source.pos)`, the adjustment read after the copy and the value carried unchanged —
  element-for-element the decomp BvBuilder-variant copy (hkpmoppdefaultassembler.cpp:2845
  FUN_00e08320 append loop; :2879 adjustment `destination->m_offset − source->m_offset`
  read after the copy). The per-stream fixup list it reads is now recorded by
  `register_sub_stream` into the current stream's own list, matching canon registration
  (FUN_00e08470 body, decomp :3462–3490: the entry is appended to the vector at
  writer+0x14, the stream layout's fixup-array offset). The plain copy used by the
  a882d0-caller variant is untouched, as canon requires.
  Element (4) edge-index push — **now PASS**: the decomp layouts settle the mapping
  RA-FIX3 found unproven — BvNode carries `m_info` at +0x60 (decomp :2800–2827) and
  BvInfo carries `m_uiEdgeIndex` at +0x10 (:2791–2798); the port's new
  `MoppNode.edge_index` field is documented as exactly that info-record field, and the
  terminal path now pushes it instead of `min_primitive_id`, matching the ledger trace
  (`index = node->m_info->m_uiEdgeIndex; refs->AddBack(…, index)`).
  Seam — the two FUN_00e06480 synchronisation calls (on source after the copy, on
  destination after the fixup append, decomp :2878/:2880): **UNPROVEN, blocking the
  row.** See seam judgements below.

### G312 hkpmoppdefaultsplitter

- **00a89840 build_split_tree — UNPROVEN (elements (1) and (2) PASS; element (3)'s
  partition core PASS, held by two classifier sub-seams).**
  Element (1) (accumulate_list_into_node at the canon position) was FIX3-PASS and is
  untouched.
  Element (2) evaluate_split — **now PASS**: the modelled plane-position cost is gone.
  `evaluate_split` runs the builder-owned `cost_search: SequentialSearch` with the node
  as the output record, and the wiring verifies against the binary evaluate body at
  0xa891a0 (this lane's reading of the FIX4 scratch listing): the search owner is read
  from builder+0x38 (0xa891b7); results are written back to the node at +0x60 (picked
  plane), +0x64, +0x68, +0x6c (cost) (0xa894ab–bc) — exactly the port's write-back of
  `split_plane` / `field64` / `field68` / `split_offset`, initialised from the node's
  current values; the scored object is the plane with its value at +0x10
  (0xa892fb `fld [edx+0x10]`; port `value10 = plane.position`); the span items use the
  0x14 stride with the sample at +8 (0xa8926e) — the port maps extent.min→sample (+8),
  extent.max→candidate (+0xc), secondary_id→field04 (+4), original_id bits→field10
  (+0x10); the span window is the list cursor; the axis range pair and depth-as-tag
  match the SeqOwner::FUN_00e09be0 signature (decomp hkpmoppdefaultsplitter.cpp:1548).
  The search body itself is the previously element-verified `SequentialSearch::search`
  (S2-V-MOPP: 00a891a0 element-exact incl. all 12 constants; its distance_score width
  was fixed by MOPP-FIX2) — FIX4 changed none of it beyond adding a `Default` impl.
  Both call sites lost the invented `cost` argument, as canon's evaluate has none; the
  build_split_tree break tests still compare plane cost / plane position against the
  node's split offset (binary 0xa89930 / 0xa89a27, per the fix record; untouched by the
  diff beyond the call shape).
  Element (3) split_list partition — **core PASS, two sub-seams UNPROVEN**: `split_list`
  now converts the items to quad elements (id / secondary_id / extent / original_id at
  the binary-confirmed 0x14 layout) and runs the same quadrant classification (formula
  identical to the flipped `split_quad_range`, and to the binary at 0xa896d5–0xa8970d:
  extent min vs centre +0x64, extent max vs centre +0x68), the same `partition_step` and
  `rebalance_ranges`, and emits the low run (p0..mid) as the left list and the high run
  (p2..p4) as the right list with proportional totals — total_a =
  trunc(capacity_a × total / capacity) via the conversion helper the binary calls at
  this very site (0xa897ae call 0x954d20, proven truncation toward zero by
  S2-RA-MOPP-ROUNDING; the port's `as i32` truncates), total_b = total − total_a,
  carried in the child lists' cursors — all matching the decomp twin
  (QuadSplitter::FUN_00e0a0b0, hkpmoppdefaultsplitter.cpp:1884+) and the binary tail
  (0xa89771–0xa89829). The centre is the node's field64/field68 with axis extents =
  node.range and excluded axis = the picked plane's axis_endpoints, as in canon.
  Sub-seams (1) plane emission and (2) rebalance axis partition: **UNPROVEN** — see
  seam judgements. Sub-seam (3) shared storage: **NON-BLOCKING** — see below.

## Seam judgements (explicit, per brief)

- **00e08a60 — the two stream-synchronisation calls (FUN_00e06480): UNPROVEN — the row
  cannot PASS.** The fix lane did not reproduce them, and no non-blocking proof is
  available from the canon evidence: the decomp carries no body for this method anywhere
  (declarations only — hkpmoppdefaultassembler.cpp:2754 and :3443,
  hkpmoppdefaultassembler_rtm_variant.cpp:1328; the empty `extern "C"` stub at
  hkpmoppcodegenerator.cpp:175 is a free-function placeholder and does not establish the
  stream method's behaviour), and the named VA is not code in the binary — this lane
  disassembled 0xe06480, 0xe08470 and 0xe08a60 and all three regions decode as string
  data, so the binary cannot arbitrate without locating the real body, which no record
  has done (the same evidence gap that keeps row 00e08470 UNPROVEN: its own decomp body
  ends with this same call, :3489). The port's sibling ChunkCodeStream model
  (`sync_offset() { offset = cursor }`, in the pre-existing `copy_stream_with_references`)
  is itself an unverified interpretation, not canon evidence, and in any case has no
  analogue in the ReverseCodeStream model this row uses, where a single `pos` serves as
  both cursor and offset — canon keeps the two separate (m_offset / m_pRayCursor), which
  is precisely why a synchronisation exists. If the sync reconciles the offset with the
  cursor, any state in which the two differ (e.g. after the raw copy into the
  destination, whose offset the fixup adjustment then reads) distinguishes canon from
  the port. No "no constructible input distinguishes it" statement can be made, so the
  seam blocks the row. Missing evidence = a readable body for the stream
  synchronisation operation.
- **00a89840 sub-seam 1 — plane emission for quadrant-3 elements: UNPROVEN — blocks the
  row.** Canon's partition step emits two planes per straddling element through the
  builder's classifier (object at builder+0x28, vtable slot +0x20; binary partition-step
  body 0xa89fe3–0xa8a06d, calls at 0xa8a029 / 0xa8a06d, this lane's disassembly): the
  picked plane's four floats (from the pointer at node+0x60) and its negation, with
  f = (node.field64 + node.field68) × 0.5. The port discards both emissions through
  `DiscardingPlaneSink`, and no concrete classifier exists anywhere in the port (only
  the `SplitClassifier` trait, which has no emission entry) against which the emission
  could be proven inert; the classifier is builder-global state whose plane array the
  child nodes' evaluate loops re-iterate, so a recording classifier would make the
  emissions observable in the built tree — a constructible distinguisher exists in
  canon's terms and cannot be excluded. The port does not even construct the canon
  arguments: its QuadSource vector is [plane index as f32, field64 bits, field68 bits,
  split_offset] instead of the picked plane's four fields, and its f derives from
  child_min/child_max bit patterns instead of the node's field64/field68. The
  DiscardingPlaneSink doc comment's assertion that the planes "are not retained by the
  list builder" is the unproven claim itself, not evidence for it.
- **00a89840 sub-seam 2 — axis partition inside rebalance: UNPROVEN — blocks the row.**
  Canon's rebalance dispatches the classifier's Partition over the tail segment
  (decomp FUN_00e0acb0, hkpmoppdefaultsplitter.cpp:1849–1879: handler->Partition(tables
  + axis, axis, *p4, count, &out1, &out2)) before sorting it. The two outputs are read
  nowhere afterwards in either the decomp body or the port's `rebalance_ranges`, so
  they are inert; but a permutation of the tail segment by Partition is not inert in
  general: the following Hoare quicksort by extent minimum fixes the positions of
  distinct-minimum elements regardless of input order, yet equal-minimum elements
  (distinguishable by id and extent maximum) can finish in either relative order, and
  their order in the child lists is an observable of build_split_tree. The port's
  `InertAxisPartitionHandler` never permutes. Whether canon's Partition permutes
  cannot be settled — its body is not in the available canon evidence (QuadHandler
  declares Partition as a virtual with no body in the decomp file, and the port has no
  concrete classifier to compare against). A distinguisher is constructible conditional
  on canon's handler permuting, and non-blocking cannot be proven, so the sub-seam
  holds the row at UNPROVEN (not MISMATCH: no element is proven to differ).
- **00a89840 sub-seam 3 — shared storage representation: NON-BLOCKING.** Canon's child
  ranges share the parent's array (outA->m_elements = p0; outB->m_elements = pMid +
  outA->m_numTotal, with the p2 run copied there when outB's total is non-zero — decomp
  twin :1943–1953); the port gives each child list its own Vec holding exactly its
  assigned run. No constructible input distinguishes the two: every canon consumer of a
  child list (classify, quickSortItems, accumulate FUN_00e098b0, the evaluate span, and
  the recursive partition itself) reads exactly that list's element count of items
  starting at its data pointer, canon's right list is by construction a copy of the
  same p2 run the port stores, counts and proportional totals are identical, and the
  parent list is dead once split_list returns (build_split_tree recurses on the two
  fresh child lists only). The overlap is a storage representation with no observable
  consequence — the same standard as the flipped precedents' representation notes.

## Overlap check — fix lane's overlap-safety claim CONFIRMED

Verified from the diff and by `git grep` at 2b48305 over the whole tree: **no reference
to SplitItem / SplitBuilder / evaluate_split / split_list / calc_chunk_points /
register_sub_stream / edge_index / chunk_size_settings / the with-fixups copy exists
outside the three touched mopp files.** Inside them, every changed function's callers
are confined to its own row's call graph: `calc_chunk_points` is called only from
assemble()'s dummy phase (row 00a88610 itself) and its own recursion, and now reads the
assembler's `chunk_size_settings` (new field, default = zeroed settings with no pairs —
the same default shape other construction sites already produced);
`copy_code_and_embed_terminals_with_fixups` is new code called only at 00e08a60's
chunk-entry site, and the plain `copy_code_and_embed_terminals` body is byte-unchanged;
`register_sub_stream`'s only caller is 00e08a60's function, and its added per-stream
fixup record is read only by the new with-fixups copy (inert for all other readers);
`MoppNode.edge_index` (new field, default 0) is read only at 00e08a60's terminal push;
`ReverseCodeStream.fixups` (new field, default empty) is written only by
register_sub_stream and read only by the with-fixups copy; `evaluate_split` /
`split_list` are called only from build_split_tree (row 00a89840 itself), and the
SplitItem field additions default to zero/empty at the one other construction site
(SplitProcessor::process, updated in the diff with `..Default::default()`). The
pre-existing ChunkCodeStream / copy_stream_with_references model is untouched. No
already-flipped row's behaviour is changed by this commit.

## Naming grep

Pattern `\bFUN_|\bDAT_|\bCls_|param_|\bunk_|GlobalObject` over the full fix diff
(a9b97f5..2b48305, 682 lines): **zero matches**. No decompiler identifier enters the
port code or comments in this commit (the new names are descriptive: edge_index,
chunk_size_settings, cost_search, DiscardingPlaneSink, InertAxisPartitionHandler).

## Exact PASS list (coordinator flip scope — 1 row)

Pending the coordinator's PC batch at w26 @ 2b48305 + VM check completing the chain:

- G308: **00a86c10**

Held: 00a88610 MISMATCH (collapse constant 5 vs canon 3 — one-constant fix lane);
00e08a60 UNPROVEN (the two FUN_00e06480 stream-synchronisation calls — missing
evidence: a readable body for the synchronisation operation; all other elements PASS);
00a89840 UNPROVEN (classifier sub-seams: quadrant-3 plane emission discarded, rebalance
axis-partition handler inert — missing evidence: the concrete builder classifier's
emission/Partition behaviour; shared-storage sub-seam judged NON-BLOCKING, evaluate
and partition core PASS).

Method note: every row audited element-by-element against the ledger canon trace and
the decomp bodies; the binary arbitrated the collapse loop (0xa87db0 body incl.
0xa880ae+), the evaluate wiring (0xa891a0), the partition body and its conversion call
(0xa89680 incl. 0xa897ae), the partition-step emission calls (0xa89f40 body), and the
non-code status of the 0xe06480/0xe08470/0xe08a60 regions. No expected values were
derived from port output. No builds, tests, flips, commits or code changes were made
by this lane; scratch lives in `~/workspace/openfallout3/step2-scratch-ra-mopp-fix4/`.
