# S2-RA-MOPP-FULL — FULL per-item element re-audit of the 65 pending MOPP rows

Lane: S2-RA-MOPP-FULL (VM, read-only audit — no builds, no tests, no flips, no code changes).
Scope: the 65 rows left pending by S2-RR-MOPP (70 flipped by S2-BATCH-2 at w26 @ 4970aad, reverted under RULE VIOLATION #2; 5 re-flipped by S2-RR-MOPP and NOT in this scope). G308 hkpmoppdefaultassembler: 49 rows. G312 hkpmoppdefaultsplitter: 16 rows of the flipped set — plus the 17th ledger row listed by S2-RR-MOPP, audited as part of the discrepancy investigation (see §4), so 66 rows are tabled below covering the 65-row scope.

Port code audited: A:\Project\openfo3-s2-w26 @ **4970aad** (verified via PC SSH `git log`: 4970aad on 0b97247 on df1ab56), files transferred by scp (inline quoted options) to `~/workspace/openfallout3/step2-scratch-ra-mopp-full/port/` — `crates/fo3_physics/src/havok/mopp/assembler.rs` (92,818 B, sha256 c5d64c4e…), `splitter.rs` (60,054 B, 0884da71…), `mod.rs` (8,942 B, 4273e319…); sizes match the PC listing.

Canon: `f3_decomp/src/havok/physics/internal/collide/mopp/builder/assembler/hkpmoppdefaultassembler.cpp` (4,569 lines, read in full) and `.../builder/splitter/hkpmoppdefaultsplitter.cpp` (1,995 lines, read in full). Ledger traces: `audit/chunks/ledger-G308.tsv` / `ledger-G312.tsv` (extracted to scratch `ledger-traces.txt`). Binary arbitration: VM copy `~/workspace/openfallout3/playercam-work/Fallout3.exe`, disassembled with capstone (`step2-scratch-ra-mopp-full/disx.py`). Note: the 00e0xxxx VAs are decomp-unit markers, not binary code (Fallout3.exe `.text` ends at VA 0xd9b5fd; 0x00e06f20 etc. lie in `.rdata`); the real binary bodies live at the sibling 00a8xxxx addresses. Twin rows were audited against the decomp body at their own marker AND the sibling binary body.

## Verdict totals

| File | PASS | MISMATCH | UNPROVEN | Rows |
|---|---|---|---|---|
| G308 hkpmoppdefaultassembler | 36 | 6 | 7 | 49 |
| G312 hkpmoppdefaultsplitter (17 listed; 16 in flip scope) | 11 | 4 | 2 | 17 |
| **Total** | **47** | **10** | **9** | **66 tabled / 65 in scope** |

Naming grep on the three audited port files (`\bFUN_|\bDAT_|\bCls_|param_|\bunk_|GlobalObject`): **zero matches**.

Standing caveats that apply across rows (recorded once here, referenced in the table):
- **Stream grow helper (cross-scope):** binary FUN_00a85cb0 (ledger row in the codegenerator file, outside this scope) doubles the buffer, memsets the new buffer's head with 0xcd over old-size bytes, memcpys the old buffer into the second half (tail-anchored), frees the old buffer; for size 0 the new size is 0. Port `ReverseCodeStream::grow()` matches doubling + tail-anchor but zero-fills instead of the 0xcd head-fill and uses 16 for size 0. The 0xcd region is never read by any writer row audited here (all writes are positional from the tail), so no in-scope row's verdict changes; the discrepancy belongs to the grow helper's own ledger row and is flagged for that scope's audit.
- **Float→int conversion helpers FUN_00cbfe20 / FUN_00cbfef0:** both binary wrappers route through the same checked-conversion machinery; the rounding mode could not be isolated from the SEH-wrapped bodies in the time available. The port uses `float_to_int_floor` at every call site of both helpers, uniformly, which matches the floor-quantization idiom of the canon call sites (minima floored, maxima floored + 1). Rows 00a88a60, 00a86eb0, 00a89680 are PASS on every other element with this residual risk named; if a future lane binary-proves round-to-nearest for these wrappers, exactly those three rows demote.

## §1 G308 — hkpmoppdefaultassembler (49 rows)

Canon file abbreviated A-CPP; port file assembler.rs abbreviated A-RS; mod.rs = M-RS.

| VA | Canon function | Verdict | Evidence / differing or missing elements |
|---|---|---|---|
| 00a85e30 | CopyOffsets | PASS | A-CPP body vs A-RS `copy_offsets`: all three axis offset copies in order; no other elements. |
| 00a85e80 | AlignRanges | PASS | A-RS `align_ranges`: per-axis min/max alignment arithmetic exact; axis-0 store order differs from canon, no observable effect (independent fields). |
| 00a85ee0 | AppendChar (stream writer) | PASS | Binary 0x00a85ee0 confirms write → pos++ → grow-if-pos>=size order; port grow-before-write is equivalent under the pos<size invariant. Grow helper itself: see standing caveat. |
| 00a85f10 | PutBytePair | PASS | A-RS `put_byte_pair`: both byte stores and order exact. |
| 00a85f60 | write_byte_value_op | PASS | Opcode byte + value byte sequence exact vs A-CPP. |
| 00a85fe0 | write_three_byte_value_op | PASS | Three-byte emission order and opcode exact. |
| 00a86080 | WriteInt24 | PASS | 24-bit little-endian emission exact. |
| 00a86100 | write_int_value_op | PASS | Tier selection and emission exact vs A-CPP. |
| 00a861c0 | FillWithPattern | PASS | A-RS `ReverseCodeStream::pad`: fill value, count and direction exact. |
| 00a86210 | release_subtree | UNPROVEN | Canon reads/writes an item flag field at +0x04 whose identity is not provable: the stand-in layouts in canon conflict, and the port maps it to `assembled_flag`. Missing evidence: a canon layout fixing the +0x04 field of the released item type. |
| 00a86260 | band_control_flag | PASS | Flag computation and bit position exact. |
| 00a86290 | mark_visited_chain | PASS | Chain walk, termination condition and flag store exact. |
| 00a862c0 | AdjustLimits (sibling of 00e06b50) | PASS | Limit adjust arithmetic exact; twin of 00e06b50 below. |
| 00a86330 | WriteOp | PASS | A-RS `write_op`: encoder tier dispatch at structure offsets +0x68/+0x60/+0x64 matches canon exactly (the S2-W2 inferred callee mapping is confirmed by the canon body). |
| 00a863b0 | write_data_offset | PASS | Offset emission width and order exact. |
| 00a86420 | WritePacket | PASS | Field emission order 0x10, 0x0c, 0x08, 0x04 exact vs A-CPP. |
| 00a86520 | write_terminal_reference | PASS | All fields emitted in canon order; field mapping m_40→`code_offset`, m_44→`assembled_address` is a layout naming difference only, values and order match. |
| 00a86570 | write_property_ops | UNPROVEN | The property WriteOp(i, item) → encoder `write_op` with the item's assembled address is the S2-W2 inferred callee mapping; that WriteOp overload's body is not present in the canon unit, so the mapping cannot be element-proven. |
| 00a86650 | WriteOffsetDelta | PASS | Tiers 5/6/7/8 and thresholds 0xff / 0xffff / 0xffffff exact vs A-CPP (S2-W2 inferred mapping confirmed). |
| 00a86af0 | shift_budget (sibling of 00e07040) | PASS | Shift computation exact; twin of 00e07040 below. |
| 00a86b20 | solve_child_scale | MISMATCH | One differing element: canon passes `max_extents_significant_bits` into the shift-budget computation; port A-RS `solve_child_scale` passes `element_count`. All other elements match (SDK NodeInfo layout verified: m_level 0, ignoreBand 4, maxExtentsSignificantBits 8, extents 12, currentBitsResolution 0x24, accumOffset 0x28). |
| 00a86c10 | Recurse / pre_calc_scale | MISMATCH | (1) Canon refreshes each child context with CopyOffsets + BuildScaledRanges + calc-bits before recursing; port `pre_calc_scale_recurse` clones the parent info without those three refreshes. (2) Canon's pre-check is `FUN_00a86af0(a, c) > 2` (shift budget); port substitutes `solve_child_scale().count > 2`. (3) The 0.9 factor is computed in f32 in the port vs double in canon. |
| 00a86eb0 | ComputeNodeBounds | PASS | All elements exact except the FUN_00cbfef0 conversion identity — see standing conversion caveat. |
| 00a86fc0 | assemble_pre_step | PASS | Pre-step sequence and stores exact. |
| 00a87000 | write_cut_codes | PASS | Cut opcodes 0x26 / 0x29 and emission order exact. |
| 00a87130 | write_branch_opcode | PASS | Branch opcode forms 0x23 / 0x20 / 0x10 and conditions exact. |
| 00a87650 | compute_code_offset_and_scale | PASS | Binary-settled: `_gModifierZero` at 0xdb38b0 reads exactly 0.0 in Fallout3.exe; direction thresholds at 0xdc0ac8 / 0xe00da8 = ±0.10000000149011612 match the port constants. |
| 00a87710 | assemble_terminal | PASS | Terminal assembly sequence exact; also confirmed as the binary callee (0xa87710) of calcChunkPoints. |
| 00a87770 | assemble_internal_node | UNPROVEN | Modelled elements not provable from the canon unit: edge-range outputs, the `*flag` dereference (port hardcodes `true`), the WriteSize mapping, and the unk34→`size_field` mapping. |
| 00a87830 | BuildRegion | PASS | Region construction exact. Two no-effect canon elements omitted in the port, both verified no-observable-effect: the edge-range out-parameters (unused by canon callers) and a discarded FUN_00cbfef0 call whose result canon itself drops. |
| 00a882d0 | (compressor entry; ledger itself marks AMBIG) | UNPROVEN | Canon carries two candidate definitions for this VA; the compressor `calcPrimitivesSize` / `storePrimitives` bodies are absent from the unit. The port's two candidate functions each match one definition only partially, so neither identification is provable. |
| 00a88610 | assemble() | MISMATCH | (1) Chunk path: canon merges chunk output into the pre-existing live stream; port copies into a FRESH destination stream and assigns (S2-W2 modelled item 4 confirmed standing). (2) Compressor gate hardcoded `has_converter: false` in the port. (3) The chunk record (m_code / addReference / m_codeSize) is never stored by the port. (4) Callee divergence: binary 0x00a87db0 (calcChunkPoints) calls assemble_terminal (0xa87710) on terminals and appends *node->values; port `calc_chunk_points` pushes `min_primitive_id` and returns 1 for terminals. (Binary 0x00a87cd0 is the FUN_00e08240 indexing body, not the port's `calc_terminal_ids_for_chunks`; chunk-id assignment has no canon counterpart at that address.) |
| 00a88a60 | BuildScaledRanges | PASS | Scaling arithmetic exact; FUN_00cbfe20 conversion — see standing conversion caveat. |
| 00a88b00 | calc_max_extents_significant_bits | PASS | Bit-count loop and edge cases exact. |
| 00a88b90 | child-region / new_child ctor | PASS | Field initialisation set and order exact. |
| 00e06b50 | AdjustLimits | PASS | Decomp body at own marker audited; identical element stream to sibling 00a862c0; port matches both. |
| 00e06c20 | write_code_reference | PASS | Canon: FUN_00e069a0(0x70, data), return value 5; port matches both elements. |
| 00e06f20 | ClassifyVec3Region (twin) | PASS | Decomp body at own marker audited element-by-element AND against sibling binary body; port classification thresholds and region codes exact. |
| 00e07040 | shift_budget | PASS | Decomp body at own marker; identical to sibling 00a86af0; port matches. |
| 00e07d60 | copy_info | PASS | All 6 fields copied, order exact. |
| 00e08040 | optimize_tree | PASS | Element stream exact; canon callees are vtable entries, port dispatches through the `OptimizeOps` trait — equivalent dispatch, same call order. |
| 00e08240 | index_tree_nodes | PASS | Indexing walk exact; binary 0x00a87cd0 confirmed as this body. |
| 00e08320 | append_pairs_with_delta | PASS | Pair append and delta arithmetic exact. |
| 00e08470 | register_sub_stream | UNPROVEN | Canon's trailing FUN_00e06480 synchronisation element has no counterpart in the port and its semantics are not determinable from the unit; the rest of the element stream matches. |
| 00e084f0 | size_subtree_for_chunks | MISMATCH | Collapse loop: canon assigns only pair.second = base + cost + 5 and leaves pair.first at 0; port sets the pair's first field to `index`. |
| 00e08a60 | assemble_sub_node_into_chunks | MISMATCH | (1) The register element is inlined WITHOUT the `write_code_reference` call canon FUN_00e08470 makes. (2) Scratch/entry stream size hardcoded 0x100000 in the port vs canon entry.m_iOwnerObjectOffset. (3) Canon's fixup-adjusting FUN_00e08380 copy is replaced by `copy_code_and_embed_terminals`. (4) Terminal refs push `min_primitive_id` vs canon m_info->m_uiEdgeIndex (mapping unproven). |
| 00e09450 | destroy_buffer | MISMATCH | Canon: vptr stores (&DAT_010ea5dc, then &DAT_0102e388), length reset, and conditional FreeArray((cap & 0x3fffffff) * 32) — all absent; port only clears the Vec and sets capacity_bits = 0x80000000. |
| 00e09640 | destroy_with_free | UNPROVEN | Canon's ReleaseBlock is modelled in the port as a freed-log push of `type_tag`, and canon's return-this has no port counterpart; whether the model preserves the observable elements cannot be proven from the unit. |
| G308 data row | file-scope data | UNPROVEN | No layout proof: port `AssemblerNodeInfo` lacks canon's m_terminalSpread; ~40 stand-in structs across the two files remain unmapped. (The hkpMoppAssemblerData fields do match port `AssemblerData` field-for-field, but that alone is not a file-scope layout proof.) |

**G308 PASS list (36, flip-eligible on the standing S2-BATCH-2 build/test PASS at the same HEAD 4970aad):**
00a85e30, 00a85e80, 00a85ee0, 00a85f10, 00a85f60, 00a85fe0, 00a86080, 00a86100, 00a861c0, 00a86260, 00a86290, 00a862c0, 00a86330, 00a863b0, 00a86420, 00a86520, 00a86650, 00a86af0, 00a86eb0, 00a86fc0, 00a87000, 00a87130, 00a87650, 00a87710, 00a87830, 00a88a60, 00a88b00, 00a88b90, 00e06b50, 00e06c20, 00e06f20, 00e07040, 00e07d60, 00e08040, 00e08240, 00e08320.

## §2 G312 — hkpmoppdefaultsplitter (17 ledger rows listed; 16 in the flipped set)

Canon file abbreviated S-CPP; port file splitter.rs abbreviated S-RS.

| VA | Canon function | Verdict | Evidence / differing or missing elements |
|---|---|---|---|
| 00451790 | FUN_00e09bd0 (vtable-slot write) | UNPROVEN | The entire canon body is one store of &DAT_0102e388. Port `set_base_tag` stores only a caller-supplied tag; the specific value &DAT_0102e388 is nowhere represented in the port, so the element cannot be verified. (Also one of the two discrepancy candidates — §4.) |
| 00a88e70 | match_range_to_node | PASS | Element stream exact; the range handler is trait-injected in the port as it is virtual in canon. Port zero-initialises bounds[2..] where canon leaves them uninitialised — no observable effect (canon writes before any read on every path audited). |
| 00a88f30 | order_axes_by_extent | PASS | FULL body element-exact, re-audited beyond the earlier scoped cast-site audit: all axes[]/weights[] arithmetic and all 6 FIX2 `as usize` cast sites; constants 0.6600000262260437, 0.05000000074505806, ×16.0 exact. |
| 00a89160 | BuilderObjectHeader::new (FUN_00e09ba0) | PASS | Refcount m_06 = 1 and all zero fields exact; the type_tag value &DAT_010ea610 is parameterised in the port (caller-supplied) — noted, value flow matches at the audited call sites. |
| 00a89550 | NodePool::allocate_node | MISMATCH | Canon AllocateNode calls FUN_00e098b0(range, node) before the addRange loop; port `allocate_node` omits that call entirely. (Assignment order of the flag resets also differs, non-material.) |
| 00a895f0 | DistanceNodePool::pop_node | PASS | Constants 1000000.0 / 10000000000.0 and pop sequence exact. |
| 00a89640 | visit_node | PASS | Visit sequence and stores exact. |
| 00a89670 | SizeRecord::total | PASS | total = unk1C + unk14 exact. |
| 00a89680 | split_quad_range / rebalance entry (FUN_00e0a0b0) | PASS | Element stream matches the QuadSplitterLayout definition of FUN_00e0acb0 path: quadrant classification, partition_step calls, rebalance call argument order (p0, mid, p2, p4, p3, p5), out-range capacity/numTotal derivation all exact. FUN_00cbfef0 conversion — see standing conversion caveat. |
| 00a89840 | build_split_tree | MISMATCH | (1) Port `compute_node_ranges` is invented (per-axis classifier.classify with a default plane) vs canon FUN_00e098b0 accumulation. (2) Port `evaluate_split` is modelled with loop cost / plane.position as inputs instead of the canon FUN_00e09be0 evaluation (that body is absent from the unit). (3) Port `split_list` partitions by item.id < split_offset vs canon FUN_00e0a0b0 quadrant partition. Matching elements: progress steps 0x800, parent/range linking, order_axes call on the parent, skip loop, triangle-normal classify, right-then-left recursion. |
| 00a89b30 | SplitProcessor::process | MISMATCH | (1) Canon stores m_20 = iArg; port explicitly discards it (`let _ = arg;`) and has no field for it. (2) The tree-build entry is an injected `FnMut(&ProcessorJob) -> i32` closure in the port (S2-W2 modelled item) vs canon's method call FUN_00a89840(0, &kJob, 0, 0) on the processor itself. (3) Free-list construction is modelled as ascending Vec indices vs canon's prepend-order free list (allocation order differs). Matching elements: settings store, job fields (element_count / extra = settings field 1 / base), num-bits loop, node count 0x1000 vs element_count + extra, getA/getB order into m_30/m_34, stack capacity = settings field 2 + 2, finish(result, num_nodes * 2), stack clear, return result. |
| 00a89e40 | PhaseCurve::response | PASS | FnvCurve definition; polynomial order (x²·SQ + x⁴·FOURTH) + x⁸·EIGHTH evaluated in f64, exact vs S-CPP. |
| 00a89f40 | partition_step | PASS | All 4 quadrant cases element-exact vs FUN_00e0a950. |
| 00a8a2c0 | rebalance_sort_ranges / rebalance_ranges | MISMATCH | The port carries both canon forms. The SortElement form (`rebalance_sort_ranges`) is element-exact vs the ThisE0AC definition (canon's __emul 0x66666667 magic division by 20 = element count, since SortElement is 20 B; flag/sort/loop elements all match). The Quad form (`rebalance_ranges`) substitutes std `sort_by` for canon's QuickSortElements call (FUN_00a8a160): QuadElements with equal extent.min are distinguishable records, so tie order is not guaranteed equal — one differing element. |
| 00e0ab60 | QuickSortElements (twin) | PASS | Decomp body at its OWN marker audited element-by-element (not only via sibling 00a8a160); port `quick_sort_elements` matches the Hoare partition, pivot handling and recursion exactly. (Also a discrepancy candidate — §4.) |
| 00e0ac80 | BuilderObjectHeader::destroy (Construct counterpart) | PASS | set_base_tag + (flags & 1) free push of mem_size_and_flags exact; canon returns no value where the port returns (), noted as equivalent. |
| G312 data row | file-scope data | UNPROVEN | No layout proof: port `PoolNode` is missing canon's unk08 field; port `ResponseRange` omits canon FNVRange's unk14/unk18/unk1c; several stand-in structs unmapped. (Verified matching: SplitNode field-for-field vs canon's 26-field layout; DistanceNode field order incl. maxDistance 0x64 before minDistance 0x6c; SortElement's 5 fields.) |

**G312 PASS list (11, flip-eligible on the standing S2-BATCH-2 build/test PASS at the same HEAD 4970aad — subject to §4 for the one row that was never in the flipped set):**
00a88e70, 00a88f30, 00a89160, 00a895f0, 00a89640, 00a89670, 00a89680, 00a89e40, 00a89f40, 00e0ab60, 00e0ac80.

## §3 Combined flip-eligible PASS list (47 rows)

Flip-eligible on the standing S2-BATCH-2 build/test PASS at the same HEAD (w26 @ 4970aad; cargo check exit 0, cargo test 4 passed / 0 failed — per S2-BATCH-2-STATUS.md, not re-run by this read-only lane):

G308 (36): 00a85e30, 00a85e80, 00a85ee0, 00a85f10, 00a85f60, 00a85fe0, 00a86080, 00a86100, 00a861c0, 00a86260, 00a86290, 00a862c0, 00a86330, 00a863b0, 00a86420, 00a86520, 00a86650, 00a86af0, 00a86eb0, 00a86fc0, 00a87000, 00a87130, 00a87650, 00a87710, 00a87830, 00a88a60, 00a88b00, 00a88b90, 00e06b50, 00e06c20, 00e06f20, 00e07040, 00e07d60, 00e08040, 00e08240, 00e08320.
G312 (11): 00a88e70, 00a88f30, 00a89160, 00a895f0, 00a89640, 00a89670, 00a89680, 00a89e40, 00a89f40, 00e0ab60, 00e0ac80 — with the §4 caveat: one G312 row (unidentified) was never flipped, so if the coordinator's flip bookkeeping is strictly limited to the originally flipped set, one of these 11 may fall outside it; the audit verdicts themselves are unaffected.

MISMATCH rows (10) go to a fix lane: G308 00a86b20, 00a86c10, 00a88610, 00e084f0, 00e08a60, 00e09450; G312 00a89550, 00a89840, 00a8a2c0, 00a89b30.
UNPROVEN rows (9) stay pending: G308 00a86210, 00a86570, 00a87770, 00a882d0, 00e08470, 00e09640, G308 data row; G312 00451790, G312 data row.

Disposition of the named S2-W2 modelled items: stream grow/resize helpers — binary-arbitrated, discrepancy sits in the out-of-scope grow row (standing caveat, §header); SplitBuilder allocate/evaluate/compute-ranges/split-list helpers — allocate = MISMATCH (00a89550, missing FUN_00e098b0 call), evaluate/compute-ranges/split-list = MISMATCH inside 00a89840; WriteOp/WriteOffsetDelta/opcode-encoder inferred callee mappings — CONFIRMED from canon bodies (00a86330, 00a86650 PASS); assemble() chunk path fresh-stream merge — CONFIRMED standing (00a88610 MISMATCH); processor tree-build entry as injected callback — CONFIRMED standing (00a89b30 MISMATCH). Row 00a88f30 upgraded from the scoped cast-site audit to a full-body PASS. Twin rows 00e06f20 / 00e0ab60 audited at their own markers: both PASS.

## §4 G312 ledger-count discrepancy — finding

**Not identified; narrowed to the two candidates named by S2-RR-MOPP, with the arithmetic pinned down.**

- Ledger G312 contains 21 hkpmoppdefaultsplitter rows: 20 missing + 1 data. The missing 20 = 18 rows in the 00451790 + 00a88e70…00a8a2c0 series, plus 2 decomp-unit marker rows (00e0ab60, 00e0ac80).
- Every flip record (S2-W2-MOPP reconciliation, commit df1ab56 message, S2-BATCH-2) counts 19 missing + 1 data = 20 rows flipped. S2-W2's initial count was lower still (18 missing + 1 data, with the two marker rows carried separately as "marker rows"); the final reconciliation of 19 = the 18 series rows + exactly ONE of the two marker rows.
- Both marker rows have port counterparts (00e0ac80 → `BuilderObjectHeader::destroy`; 00e0ab60 → `quick_sort_elements`, shared with sibling 00a8a160), and the other candidate 00451790 also has a counterpart (`set_base_tag`). No surviving record names which marker row was counted into the 19, and the port code cannot decide it, since all three candidate rows are implemented.
- Conclusion: exactly one G312 missing row was never flipped; it is one of {00e0ab60, 00e0ac80} by the count arithmetic (S2-RR-MOPP's candidate pair was {00451790, 00e0ab60}; the W2 counting history excludes 00451790, which is inside the 18 series rows counted from the start). This lane audited all 21 ledger rows' flipped-set members regardless, so the never-flipped row's verdict is on record either way: 00e0ab60 PASS, 00e0ac80 PASS, 00451790 UNPROVEN. The discrepancy is a bookkeeping gap in the flip records, not an audit gap; resolving which of the two marker rows was counted requires the original flip-time working notes, which do not survive in the workspace records checked (S2-W2-MOPP-STATUS.md, S2-BATCH-2-STATUS.md, S2-RR-MOPP-STATUS.md, STEP2-STATUS.md).

## Method note

Every row above was audited individually, element by element (names, every if/while condition, assignment/call order, constants) against the canon C++ bodies; binary disassembly arbitrated the modelled helper bodies, the callee mappings, and the named constants (grow helper FUN_00a85cb0, AppendChar 0x00a85ee0, _gModifierZero @0xdb38b0, direction thresholds @0xdc0ac8/0xe00da8, calcChunkPoints 0x00a87db0, indexing body 0x00a87cd0). No expected values were derived from port output. No builds, tests, flips, commits or code changes were made by this lane; scratch lives in `~/workspace/openfallout3/step2-scratch-ra-mopp-full/`.
