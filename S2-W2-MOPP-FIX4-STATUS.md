# S2-W2-MOPP-FIX4 — implementation lane (4 rows) — DONE

Commit: **2b4830533f97e0d49d7566659edfb3bf9266f3bf** on port/s2-w26 (parent a9b97f5),
local only, tree clean after commit. No PC build/test (verification queue's job).
VM flock cargo check -p fo3_physics (rustc 1.99.1, CARGO_BUILD_JOBS=2, private
target dir, scratch tree = CK-FIX3 extracted tree + the 3 edited files): **exit 0,
0 errors, 5 warnings — all pre-existing unused_mut, none from the new code.**
Naming grep over the changed files (decompiler-identifier patterns): zero matches.

## Files changed (+370 / −65)
- crates/fo3_physics/src/mopp/assembler.rs (+166/−… within the total)
- crates/fo3_physics/src/mopp/mod.rs (+8)
- crates/fo3_physics/src/mopp/splitter.rs (+261/−… within the total)
(git show --stat: 3 files, 370 insertions, 65 deletions.)

## Per-row account

### 00a86c10 (pre-calc-scale, both port variants) — FIXED
Binary (RA-FIX3): the f64 product scale × 0.9 × prev is narrowed to float
(`fstp dword`) before the float conversion call. Both port variants
(`pre_calc_scale_recurse`, `pre_calc_scale`) now compute
`float_to_int_round((product as f32))` — narrow first, then the existing round
conversion, exactly the RA's prescribed one-line fix.

### 00a88610 (assemble / calcChunkPoints) — FIXED
`calc_chunk_points` now contains the collapse loop and output rebuild the RA
found in the binary body (0xa880ae–0xa88207) and in the decomp twin: while
total ≥ settings.limit − settings.base, grow the settings pair array with
pair = (0, base + selected cost + 5), assign the selected child's index field
(`terminal_key` = pair index), adjust stream position by 5 − old size, adjust
the low child's chunk offset only when the low side was collapsed and the
high child's and node's always, recompute the total from the remaining costs;
afterwards the output list is rebuilt from the non-collapsed sides' values,
minimum side first. Total formula kept as the RA-verified child-costs + split
size + merged metric cost. Signature change: settings is now `&mut`; the
`assemble()` dummy phase no longer invents a zeroed local settings (which
would make the new loop non-terminating) — `DefaultAssembler` now holds
`chunk_size_settings` (canon reads the sizing settings from the assembler's
own settings member at this+0x14), taken out and restored around the call.

### 00e08a60 (assemble_sub_node_into_chunks) — elements (3)/(4) implemented; one seam remains
- Edge-index field: `MoppNode` gains `edge_index` (canon: the node's info
  record at node+0x60 carries the edge index at its +0x10 — decomp
  hkpmoppdefaultassembler.cpp BvInfo/BvNode layouts). Terminal refs now push
  `edge_index` instead of `min_primitive_id`.
- Fixup copy: `ReverseCodeStream` gains a per-stream fixup list
  (`fixups: Vec<(position, key)>`). `register_sub_stream` now also records
  into the current stream's own list (canon registration appends to the
  writer's fixup array at writer+0x14 — the S_00e08470 decomp reading's
  vector offset matches the stream layout's fixup-array offset). New
  `copy_code_and_embed_terminals_with_fixups` implements the BvBuilder-variant
  copy (decomp :2858): the existing embed+copy, then the source stream's
  fixups appended to the destination's, re-based by
  (destination position − source position) read after the copy
  (decomp :2845 append loop). Used at the chunk-entry call site; the
  a882d0-caller copy keeps the plain function, as canon does.
- SEAM (remains): the two stream synchronisation calls the canon copy makes
  (on source after the copy, on destination after the fixup append). Their
  semantics are undeterminable from the available canon evidence — the same
  evidence gap that keeps row 00e08470 UNPROVEN (RA-FIX3 seam text). Not
  reproduced; missing evidence = a readable body for the stream
  synchronisation operation (decomp carries only its declaration).

### 00a89840 (build_split_tree) — elements (2)/(3) implemented; two sub-seams remain
- evaluate_split: the modelled plane-position cost is gone. `SplitBuilder`
  now owns a `cost_search: SequentialSearch` (binary confirms the builder
  carries the search state: the evaluate body at 0xa891a0 reads its
  threshold field at this+0x38). `evaluate_split` runs the port's existing
  sequential-search implementation of the canon cost-function evaluation
  with the node as the output record — offsets line up exactly: split_offset
  +0x6c = record cost, field64 +0x64 = sample, field68 +0x68 = candidate,
  split_plane +0x60 = picked — the plane as the scored object (its position
  is the object's +0x10 value), the list as the item span (window = list
  cursor), the axis range as the search range, depth as the tag. The
  `cost` parameter is removed from both call sites (canon's evaluate has
  no such argument; the break tests in build_split_tree keep using the
  plane cost / plane position against the node's split offset, as the
  binary does at 0xa89930 / 0xa89a27).
- split_list partition: `SplitItem` gains `secondary_id`, `extent`,
  `original_id` (canon item layout +0/+4/+8/+0x10, stride 0x14 —
  binary-confirmed in the partition body at 0xa89680: element extent
  minimum at +8, maximum at +0x0c). `split_list` (now taking depth, as
  canon does) converts the items to quad elements and runs the same
  quadrant partition as `split_quad_range`: quadrant from extent
  minimum/maximum against the node centre (the field64/field68 bit
  patterns — binary compares against centre +0x64/+0x68), via the port's
  existing `partition_step` and `rebalance_ranges`; the left list takes
  the low run, the right list the high run the canon copy emits, and the
  proportional totals (truncating conversion — the conversion helper at
  this call site is proven truncation toward zero by S2-RA-MOPP-ROUNDING)
  are carried in the child lists' cursors.
- SEAM 1 (plane emission): for straddling (quadrant-3) elements canon
  emits two planes through the builder's classifier vtable
  (builder+0x28; calls inside the partition-step body at 0xa8a029 /
  0xa8a06d). The port's SplitClassifier trait exposes no plane-emission
  entry and no concrete SplitBuilder classifier exists in the port to
  prove one against, so a discarding sink is used; the elements' side
  assignment is unaffected (they stay in the low run, as canon's step
  leaves them).
- SEAM 2 (axis partition in rebalance): canon's rebalance dispatches an
  axis partition through the same classifier vtable with the builder's
  tables; the port handler used here reports no outputs and does not
  permute (the rebalance discards the outputs; only a pre-sort
  permutation of equal-minimum elements could differ). Same missing
  evidence as SEAM 1: a concrete classifier/table model for the builder.
- SEAM 3 (shared storage): canon's child ranges share the parent's
  storage (a child's view extends past its own segment); the port's
  per-list Vec model cannot represent the overlap, so each child list
  holds exactly its assigned run. Totals are still carried canonically.

## Overlap safety
No already-flipped row's behaviour is changed: the 0.9 narrowing touches
only 00a86c10's own two bodies; calc_chunk_points is called only from
assemble()'s dummy phase (00a88610's own body) and itself; the new copy
function is used only at 00e08a60's call site (the plain copy is
untouched); register_sub_stream's only caller is 00e08a60's function (its
own row 00e08470 is UNPROVEN, not flipped) and the added stream-list record
is inert for all other readers; SplitItem/SplitBuilder/SplitList are used
only inside splitter.rs (workspace-wide grep on the PC: no other crate
references them); evaluate_split/split_list are called only from
build_split_tree. New struct fields default to zero/empty, preserving
prior behaviour for every other construction site.

Scratch (disassembly listings, ledger extracts, edited copies):
~/workspace/openfallout3/step2-scratch-mopp-fix4/
No tool result was flagged during this lane.
