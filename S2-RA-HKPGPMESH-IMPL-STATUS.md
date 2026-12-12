# S2-RA-HKPGPMESH-IMPL — independent element re-audit (READ-ONLY) — FINAL

Scope audited: worktree A:\Project\openfo3-s2-w24 @
3fd33d5c99dac3281238f2c56f48033001aaaab8 (parent bb72c17), the 33 rows
itemized in S2-W2-HKPGPMESH-IMPL-STATUS.md, against ledger-G145 traces,
the f3_decomp hkgpmesh.cpp bodies (step2-scratch-hkgpmesh/bodies/), and
the workspace Fallout3.exe (playercam-work copy, sha256
03cf5ada02fcf789fcf4639e05127d545ff3f69363b926709b8f0c3f8ad29107).
No builds, no tests, no flips, worktree not modified.
Scratch: ~/workspace/openfallout3/step2-scratch-ra-hkpgpmesh-impl/ (diff.txt).

## Headline
- **32 PASS / 1 MISMATCH / 0 UNPROVEN.**
- The one MISMATCH is 00e13660 (output-vector field, below).
- Diff claim verified from the diff itself: single file
  crates/fo3_physics/src/geometry_mesh.rs, **+1,478 / −0**, one append
  hunk at end of file (PC `git diff --numstat` + full diff read).
- Naming grep over the diff: **0 hits** for FUN_ / DAT_ / Cls_ /
  GlobalObjectO2 (verified independently).

## Flipped-row safety — VERIFIED
The diff is a single purely-additive hunk appended after the previous
end of geometry_mesh.rs. No existing item, function, or shared helper
is modified. The new code only *calls* existing items read-only
(sub4/dot3/cross, ZERO_VECTOR, MeshEdge packing, LinkedMesh::edge_link,
all_triangle_edge_flags_marked) and defines its own new private helpers
(squared_length3, unit_nonzero, fast_unit, reciprocal_sqrt,
remove_at_swap, edges_are_reversed, sort_node_length). The 29 flipped
rows are behaviour-preserving by construction — claim confirmed.

## CONSTANTS — binary arbitration (special attention)
Method: correct PE mapping of the workspace exe (image base 0x400000;
.text VA 0x401000–0xD9A600, .rdata 0xD9B000–0xF45800, .data raw
0xF46000–0x106C800, .reloc 0x126A000–0x136AC00), then reading the
claimed DAT addresses at their VAs.

**Finding: the binary genuinely cannot arbitrate these constants, and
the reason is stronger than the impl lane stated.** These 33 functions
live in the decomp's twin/FNV address space, not in this exe's layout:
- Function VAs 0x00E1xxxx–0x00E2xxxx fall inside **.rdata** in this exe
  (e.g. VA 0x00E21E60 disassembles as texture-name string data), not in
  .text. Ledger-G145 itself records every one of these rows as a
  canon-index coverage GAP, and f3_decomp build/units.json binds
  hkgpmesh.cpp to only four real F3 addresses (0x005870E0, 0x00736DC0,
  0x009437D0, 0x0095A020) — none of the 33.
- Per-constant binary reads (all unrelated to the claimed values):
  0x01011D78 → words 0x00000000/0x0000001D…; 0x01012068 →
  0x00E3EFEC/0x0113D194…; 0x010141CC → 0x00001914…; 0x01016248 →
  0x00E37760…; 0x01017718 → zeros/0x00E67078; 0x01034208 → zeros/
  0x00E3F404; 0x01267E30 → inside **.reloc** (relocation bytes, NaN as
  floats); 0x01268360/0x01268370 → .reloc bytes. None equals the
  claimed float/double. So "where a constant can be read from the
  binary, the binary governs" does not trigger for any constant here:
  at these VAs the binary holds other data, because the addresses are
  not this binary's addresses for these objects.
- The impl lane's conclusion (take no constant from raw exe bytes) was
  therefore correct; its phrasing ("section layout does not match
  beyond zero/BSS checks") understates it — the function address space
  itself does not map onto this exe.

**Decomp-internal proof — judged sufficient for every constant used:**
- DAT_01011D78 = 0.0f — literal definitions in f3staging
  f3blk_00900000_o2.cpp:19678, nicapsulebv.cpp, hkplinearparametriccurve
  .cpp:588, hkpvehicledefaultanalogdriverinput.cpp:438. ✓
- DAT_01012068 = 1.0f — literal definitions at the same sites
  (f3blk_00900000_o2.cpp:19679 etc.). ✓
- DAT_01016248 = 0.5f — literal definition
  hkpvehicledefaultanalogdriverinput.cpp:439; the 00e21e60 body itself
  binds it to a variable named `half`. ✓
- DAT_01017718 = 3.0f — literal definition
  hkpvehicledefaultanalogdriverinput.cpp:440; in 00e11e10 it is passed
  as fastUnit's middle argument, whose parameter is named cThree
  (cZero/cThree/cHalf order matches DAT_01011D78 / DAT_01017718 /
  DAT_01016248 = 0.0 / 3.0 / 0.5). ✓
- DAT_010141CC = 0.0001f — defined literally in hkgpmesh.cpp itself
  (line 9516). ✓
- DAT_01034208 = 6.0 (double) — hkgpmesh.cpp line 4532 annotation
  `// 0x01034208 = __real@4018000000000000` = 6.0. ✓
- DAT_01267E30 zero vector — annotated "zero vector (bss)" in
  hkaabbtreequeryutils.cpp:688; used as the zero constant across the
  Havok tree. ✓
- 3.40282e+38f (00e13210 no-hit fraction) — literal in the decomp body
  itself, and in ClosestQuery's ctor. ✓
No constant used by the 33 rows lacks a decomp-internal literal proof.
The excluded rows (00e14160/00e142d0/00e15020/00e150e0/00e22050) were
correctly excluded for exactly the missing-proof reason.

## The 00e13660 flag-word layout — NON-BLOCKING, and in fact proven
The record's layout note (fraction at 0x40, flag source at 0x44) is not
a bare assumption: two independent decomp structs agree.
S_00e13660_Res (hkgpmesh.cpp:4449) has `float m_40; unsigned char
m_44;`, and MeshResult (the type FUN_00e13210 actually writes,
hkgpmesh.cpp:9633) lays out m_dir/m_vHitNormal/m_bary/m_kPoint
(0x00–0x3F), `float m_fHitFraction` at 0x40, `ByteFlag m_kHitFlags` at
0x44. The body reads `*pbFlag = local.m_44 != 0` — a byte test. The
port's mapping of that byte to its bool `hit_flags` field, and of 0x40
to `hit_fraction`, is exact. NON-BLOCKING.

## 00e13660 — MISMATCH (the one verdict against a row)
Canon: `*out = *(__m128*)&local;` copies the result's **first vector**
(offset 0). In MeshResult, offset 0 is **m_dir** (the normalized
direction) — m_kPoint is at offset 0x30. The port's
`query_closest_result` writes `*out = local.point`. Fraction (0x40)
and flag (0x44) elements are correct; only the output-vector field is
wrong. Fix direction (for the impl lane, not done here): the output
vector must receive the result's direction. Knock-on note: canon
00e144d0 consumes exactly this output vector from its 00e13660 call, so
the error propagates to any future non-seam wiring of that pair; the
current 00e144d0 port hides it behind its collide-query seam (see
seams), so 00e144d0's own verdict stands.

## Seam verdicts (each judged explicitly)
All injected seams below are **NON-BLOCKING**, for the same reason the
flipped rows' seams were accepted: the called code is outside
hkgpmesh.cpp (cross-file Havok/tree/matrix code or virtual dispatch),
the seam preserves the canon call's position, argument order, and
result consumption, and every in-file element around it matches.
- 00e13210: missing-normals diagnostic report (char-buffer + error
  Report + debugbreak substrate) and closest-point tree query
  FUN_00d1dbb0 — NON-BLOCKING.
- 00e13660: the 00e13210 query itself as the run_query seam —
  NON-BLOCKING as a seam (the row's MISMATCH is the unpacking field,
  not the seam).
- 00e144d0: owner's collide query (canonically 00e13660) — NON-BLOCKING.
  Note: the seam returns f64 where canon's callee returns float whose
  result is sqrt'ed in double; a callback returning the float value
  widened to f64 gives identical results. Also faithful: canon's
  accumulation term is the dot of the scaled **zero** vector, i.e.
  identically 0, and the port reproduces that no-op exactly rather
  than "fixing" it.
- 00e120e0 / 00e12260: AABB-tree query FUN_00d1d570 (+ AABB computation
  FUN_00cbeb70 for 00e12260) — NON-BLOCKING. Collector construction
  (value, owner field, shape, flag) and hit/count read-back match.
- 00e121c0: ray cast FUN_00d1d0b0 — NON-BLOCKING. The probe's vtable
  word (DAT_010eade0) is dispatch substrate, correctly omitted; origin,
  direction = b−a, index 0, fraction 1, max fraction 1, optional index
  write-back all match.
- 00e136c0: matrix apply FUN_00cd51c0 — NON-BLOCKING. The guard is the
  already-flipped 00e12920 flag test, as the record states.
- 00e13870: matrix-differences apply (FUN_00cd51c0 family) —
  NON-BLOCKING.
- 00e15220: AABB computation, broad-phase query, triangle-overlap test
  — NON-BLOCKING (hit order and AddBack order preserved).
- 00e153f0 / 00e21fc0: AABB computation FUN_00cbeb70 — NON-BLOCKING.
- 00e11a90: per-node value setter FUN_00c7f640, node-vector reset,
  subobject release — NON-BLOCKING (call order loop → reset → release
  matches; the 4-value copy-out before the setter matches).
- 00e11e10: vector-is-ok FUN_00c7f520, ClampedAcos — NON-BLOCKING.
  Side note: the port's fast_unit uses the true _mm_rsqrt_ss on
  x86_64 (canon) and a 1/sqrt fallback on other targets — a
  portability deviation outside the audited x86_64 target, not a
  verdict against the row.
- 00e14fa0 / 00e14fe0: RemoveTriangle — NON-BLOCKING (next saved before
  the call, key compare, flag cleared at the end, all match).
- 00e224d0: Evaluate — NON-BLOCKING (mode argument fixed at 1, `<=`
  comparison, int truth return all match).
- 00e22480: virtual Slot01 dispatch — NON-BLOCKING (packet
  (1,0,0,0) from the proven 1.0f/0.0f constants; third argument passed;
  first two unused, all match).
- 00e22270: external triple test FUN_00deab10 — NON-BLOCKING
  (`flags |= !!test` faithfully rendered as OR-ing 1 on true; return
  0 when flags nonzero, else 1).
- 00e22580: wrapper pair test — NON-BLOCKING (zero tolerance argument,
  counters, and the same-index item-word zeroing all match).
- 00e239c0: entry handler Process — NON-BLOCKING (fixed size word
  0x288 per entry in order; list and both trailing words cleared).
- 00e25570: needs-flip / flippable / flip predicates — NON-BLOCKING
  (pop-back order, push order next-then-link's-prev, loop-until-empty
  all match; the port's empty-stack guard only avoids canon's
  pop-from-empty UB).
- 00e23df0 / 00e24aa0: point location (find / LocatePoint) —
  NON-BLOCKING.
- No-seam rows (per record: 00e124d0, 00e12360, 00e15830, 00e248b0,
  00e24650, 00e21dd0, 00e21e60, 00e22640, 00e22c80, 00e22f20) —
  confirmed complete bodies; see per-row notes. 00e22640's canon body
  is a single call to an array append; the port's extend_from_slice is
  that append with the allocator absorbed into Vec — substrate, not a
  hidden seam verdict.

## Per-row verdicts
| Row | Verdict | Basis (element check) |
|---|---|---|
| 00e13210 query_closest_point | PASS | diagnostic seam → query seam; hit: fraction/dir/bary copied, dir normalized (sqrt, reciprocal, all 4 comps) only when lenSq≠0, point = bary blend, mask bits 1/2/4, cases 4/2/1 vertex hits (kind 3, that vertex's normal), 6/5/3 edge hits (kind 2, linked triangle's normal added across links[1]/[2]/[0] when link & ~3 ≠ 0), default face hit kind 1, facing = dot(dir,normal)<0 last; no-hit: zero dir/bary, fraction 3.40282e38, flag false, default hit |
| 00e13660 query_closest_result | **MISMATCH** | fraction from 0x40 ✓, flag = (byte at 0x44 ≠ 0) when flag pointer given ✓, return fraction ✓ — but *out copies the result's **point**; canon copies offset-0 = **m_dir** (see above) |
| 00e144d0 accumulate_clamped_distance | PASS | half = (float)(limit·0.5) in double ✓, loop count times: sqrt of query value, clamp to ±half, negate when flag, out += (dot(dist·zeroVec, dir) broadcast)·dir (canon-identical no-op), returns last clamped value, 0 when count ≤ 0 |
| 00e120e0 test_shape_hit | PASS | collector (value, owner field, shape, flag), tree-query seam, returns collector hit |
| 00e121c0 cast_ray_probe | PASS | probe origin a, dir b−a, index 0, fraction 1; cast seam with max fraction 1; optional index out; returns fraction |
| 00e12260 count_collected_items | PASS | collector from 3 vertices, AABB seam over exactly those 3, tree-query seam, returns item count |
| 00e23df0 find_edge_at_vertex | PASS | returns edge unchanged when its start is the vertex; otherwise find seam at the vertex's (x,y). (Canon mutates through a reference alias and returns the input; port's return-value form is equivalent. Canon pointer-compare ↔ port id-compare is the port's vertex model.) |
| 00e24650 walk_edge_to_vertex | PASS | 00e23df0 first; early return when end = target; border start (coord 0 or 0x7fff) → advance link().next() until naked; then prev().link() until end = target |
| 00e248b0 extract_boundary | PASS | null when start not naked; collect/push, break on end = start.start, advance next then link().next() until naked, stop on return to start; validation first.start ≠ last.next.start discards; len 2 kept only for exact reverse pair; len <3 otherwise discarded. (Canon also null-checks the second element's triangle — impossible in the port's index model; non-blocking.) Heap array ↔ Option is substrate |
| 00e24aa0 edge_between_points | PASS | both points located via seam; both AT_VERTEX (kind 2) → walk from first edge, first edge's start vertex → second point's start vertex; otherwise null edge |
| 00e21dd0 two_vector_aabb | PASS | component-wise min/max over all 4 components, [lower, upper] order |
| 00e21e60 MidpointTester::test_candidate | PASS | midpoint = (first+second)·0.5 (proven 0.5f) per component, squared distance summed z+(y+x), ≤ threshold stores pair id, always returns 1.0f |
| 00e21fc0 triangle_aabb | PASS | gathers the triangle's 3 vertex positions in order, AABB seam, returns it |
| 00e224d0 is_below_threshold | PASS | Evaluate(first, second, 1) ≤ threshold as int |
| 00e22480 emit_vector_packet | PASS | packet (1,0,0,0) from proven constants, Slot01 seam receives packet + third argument |
| 00e22270 TripleEvaluator::evaluate_triple | PASS | copies the 3 input vectors, external-test seam over copies + output, flags |= truth, returns 0.0 if flags ≠ 0 else 1.0 |
| 00e22580 ShareItemTester::triangles_share_item | PASS | check counter first, 3×3 item compare (i outer, j inner) → true; miss counter, wrapper seam at 0.0 tolerance, on pass zeroes the word of each item of a and same-index item of b; returns false |
| 00e22640 append_pairs | PASS | appends source pairs in order (canon body is the append call itself) |
| 00e22c80 WordTriple::assign_shuffled | PASS | word0 = value; source word1 read before overwrite; word1 = source word0; word2 = saved source word1 |
| 00e22f20 FieldBlock::assign_fields_from | PASS | copies exactly the 15 words at offsets 0x08–0x40; leading pair untouched |
| 00e11a90 assign_node_values | PASS | per node in list order: 4 values copied out, setter seam (value, copy); then reset seam, then release seam, in that order |
| 00e11e10 NormalMesh::assign_vertex_normals | PASS | accumulators zeroed; per face passing is-ok at 0.0001: per corner, both edges unitNonzero == 0 → angle = ClampedAcos(dot summed z+(y+x)), accumulator += angle·faceNormal; final pass fastUnit (rsqrt Newton step (0.5·r)·(3−(len·r)·r), zero when len == 0, proven 0/3/0.5 constants), is-ok recheck → zero, w = 0 always, ready flag set |
| 00e12360 SortableMesh::sort_nodes_by_scaled_length | PASS | length = \|cross(e1,e2)\| (sqrt of z+(y+x) squares) · scale; bubble passes until no swap; strictly-greater successor unlinked and reinserted before current with head repair; reference/current advance unconditionally. (Port returns early on an empty list where canon would dereference null — safe extension, non-blocking.) |
| 00e124d0 match_reverse_edge_pairs | PASS | match condition = (second has no object) OR reversed edges (ReverseEdges via the (9>>2k)&3 next map, both comparisons); first object's link set unconditionally-in-canon (port guards the impossible null), second's only when it exists; removeAt(j) then removeAt(i) with swap-with-last semantics verified against the table's own removeAt (destruct + count-- + copy-last); scan restarts at same i (--i/break) |
| 00e136c0 average_node_measure | PASS | guard = flipped 00e12920 flag test; per node the 3 row vectors go to the matrix seam, first component summed; sum divided by 6.0 in double, cast to float; 0 when guard fails |
| 00e13870 PositionMesh::edge_matrix_measure | PASS | null link → 0; tag = link & 3; differences (linked edge start, own prev-edge start via (0x12>>2k)&3, linked prev-edge start) all relative to this edge's start position; matrix seam; returns first component. (Canon reaches positions through vertex pointers at +0x10; the port stores positions directly — same values.) |
| 00e14fa0 KeyedTriangleList::remove_triangles_with_key | PASS | next saved before RemoveTriangle seam, int-key compare, flag cleared after the walk |
| 00e14fe0 PointerKeyedTriangleList::remove_triangles_with_key | PASS | same walk with pointer-key compare, flag (m_b101) cleared after |
| 00e15220 collect_triangle_overlaps | PASS | AABB seam over the query triangle, broad-phase seam, hits in order, positions gathered, overlap seam, matching entries appended in hit order |
| 00e153f0 edge_points_extent_sum | PASS | empty → 0; start/end points collected in order, AABB seam, extent sum z+(y+x); array release is substrate |
| 00e15830 count_material_regions | PASS | all region tags reset to −1; per untagged triangle: stack seeded (n,0),(n,1),(n,2), tag = current region, count++; pop back, follow link, untagged + same-material → tag region, push (9>>2k)&3 then (0x12>>2k)&3 edges; returns region count. (A naked edge yields no target in the port's Option links where canon's linked() yields a null node — same skip outcome.) |
| 00e239c0 EntryList::process_entries | PASS | handler seam per entry in order with fixed 0x288; then count and both trailing words zeroed (port also clears the entry storage — same observable state) |
| 00e25570 process_flip_stack | PASS | pop back; needs-flip && flippable seams → flip seam; push flipped.next() then link's prev(); until empty |

## Summary for the coordinator
One row needs a fix before any flip: **00e13660** — change the output
vector from the result's point to its direction (canon offset-0 field
m_dir). Everything else in the 33-row slice is element-exact against
the decomp bodies, all constants are decomp-proven (binary arbitration
is genuinely impossible for this twin address space, with the evidence
above), all named seams are non-blocking with reasons, the
00e13660 flag-word layout is proven (not merely assumed), and the
+1,478/−0 additive / flipped-row-safety claim is verified from the
diff itself.
