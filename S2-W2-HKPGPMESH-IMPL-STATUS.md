# S2-W2-HKPGPMESH-IMPL lane status — FINAL

## Result
- Base: bb72c17d63c23526b766c375f0ee01de75996329 (verified, clean).
- New commit (local only, no push): **3fd33d5c99dac3281238f2c56f48033001aaaab8**
  on port/s2-w24; tree clean after commit.
- Diff: crates/fo3_physics/src/geometry_mesh.rs only,
  **1478 insertions, 0 deletions** (purely additive — flipped-row
  safety by construction, as planned). File now 3,167 lines.
- SHA-256 of the transferred file verified identical on VM and PC
  before commit: 4507f37e34dbec49e7302b60d4b5a549d9db5ddf36528ec62001c328711003c2.
  Staged diff reviewed on PC before commit (numstat 1478/0).
- VM pre-check: `cargo check -p fo3_physics` PASSED (flock rule,
  CARGO_BUILD_JOBS=2, private target dir, repo obtained by
  hash-verified git archive of bb72c17 — archive SHA-256
  18b65b181613d9e0833d63e7567538b0a0e878e6399d0ce0769ec10f419342d4
  matched on both sides), zero warnings. No PC build/test (per brief).
- Naming grep over the committed file: 0 hits for the decompiler
  identifier patterns.
- Per-row port items: query_closest_point (00e13210),
  query_closest_result (00e13660), accumulate_clamped_distance
  (00e144d0), test_shape_hit (00e120e0), cast_ray_probe (00e121c0),
  count_collected_items (00e12260), find_edge_at_vertex (00e23df0),
  walk_edge_to_vertex (00e24650), extract_boundary (00e248b0),
  edge_between_points (00e24aa0), two_vector_aabb (00e21dd0),
  MidpointTester::test_candidate (00e21e60), triangle_aabb (00e21fc0),
  is_below_threshold (00e224d0), emit_vector_packet (00e22480),
  TripleEvaluator::evaluate_triple (00e22270),
  ShareItemTester::triangles_share_item (00e22580), append_pairs
  (00e22640), WordTriple::assign_shuffled (00e22c80),
  FieldBlock::assign_fields_from (00e22f20), assign_node_values
  (00e11a90), NormalMesh::assign_vertex_normals (00e11e10),
  SortableMesh::sort_nodes_by_scaled_length (00e12360),
  match_reverse_edge_pairs (00e124d0), average_node_measure
  (00e136c0), PositionMesh::edge_matrix_measure (00e13870),
  KeyedTriangleList::remove_triangles_with_key (00e14fa0),
  PointerKeyedTriangleList::remove_triangles_with_key (00e14fe0),
  collect_triangle_overlaps (00e15220), edge_points_extent_sum
  (00e153f0), count_material_regions (00e15830),
  EntryList::process_entries (00e239c0), process_flip_stack
  (00e25570).
- Remaining pending G145 rows after this lane: 104 − 33 = 71, plus
  the named exclusions above (which are part of the 71).

Worktree: A:\Project\openfo3-s2-w24 (branch port/s2-w24).
Base HEAD verified on PC before any work: **bb72c17d63c23526b766c375f0ee01de75996329**,
clean tree (`git status --porcelain` empty). Local commits only, no push.

Canon: src/havok/common/internal/geometryprocessing/mesh/hkgpmesh.cpp
(f3_decomp bodies in ~/workspace/openfallout3/step2-scratch-hkgpmesh/bodies/,
checked against ledger-G145 traces in the FULL record).
Port home: crates/fo3_physics/src/geometry_mesh.rs (append-only; see
flipped-row safety below).

## Slice choice (recorded BEFORE writing code) — 33 rows

Grounds: dependency order — foundations first. (a) The closest-point
family comes first because later rows call it (00e13660 wraps
00e13210; 00e144d0 and the query wrappers build on the same result
type). (b) The 2D-triangulation edge-walker family is built bottom-up
(00e23df0 → 00e24650 → 00e24aa0, plus boundary extraction 00e248b0 on
the same edge type). (c) The remaining rows are self-contained leaves
whose every element is proven from the decomp body plus the constants
evidence below: small vector/word utilities, list walks that reuse the
already-implemented rows as guards/seams (00e136c0's guard is the
implemented 00e12920; 00e11a90's tail calls the implemented
00e11a60-class reset as a seam), and flood/sort/match walks over the
packed-link model the 29 flipped rows established. Cross-file calls
(FUN_00cbeb70 AABB, FUN_00d1d570/FUN_00d1d0b0/FUN_00d1dbb0 queries,
FUN_00cd51c0 matrix apply, FUN_00c7f520 vector-is-ok, ClampedAcos,
RemoveTriangle, handler/virtual dispatch) are kept as injected seams,
exactly as the flipped rows already do (00e221e0, 00e11b00, 00e15ab0).

Rows (33): 00e13210, 00e13660, 00e144d0, 00e120e0, 00e121c0,
00e12260, 00e23df0, 00e24650, 00e248b0, 00e24aa0, 00e21dd0, 00e21e60,
00e21fc0, 00e224d0, 00e22480, 00e22270, 00e22580, 00e22640, 00e22c80,
00e22f20, 00e11a90, 00e11e10, 00e12360, 00e124d0, 00e136c0, 00e13870,
00e14fa0, 00e14fe0, 00e15220, 00e153f0, 00e15830, 00e239c0, 00e25570.

## Constants evidence (canon, not guessed)
- Zero vector (00e144d0's constant vector, 00e13210's else-branch
  vectors): BSS zero, proven in lane S2-W2-HKPGPMESH-2.
- 0.5f (00e21e60): f3_decomp hkpvehicledefaultanalogdriverinput.cpp
  defines the same address `= 0.5f`; hkswepttransformutil.cpp binds it
  to a variable named `half`.
- 6.0 double (00e136c0 divisor): hkgpmesh.cpp's own annotation
  `__real@4018000000000000` = 6.0.
- 1.0f / 0.0f (00e22480 packet): f3staging and hkppoweredchaindata
  define the two addresses as 1.0f / 0.0f; hkgeometryutility.cpp uses
  them as identity-matrix diagonal/off-diagonal.
- 3.0f / 0.5f / 0.0f (00e11e10 fast-unit constants): the decomp's
  fastUnit signature names its parameters (cZero, cThree, cHalf) and
  the call site passes the three addresses in that order.
- 0.0001f (00e11e10 is-ok tolerance): defined literally in
  hkgpmesh.cpp itself.
- 3.40282e+38f (00e13210 no-hit fraction): literal in the decomp body.
- 0.3333333432674408f is NOT used (00e15020 excluded, below).
- The workspace Fallout3.exe's section layout does not match the
  decomp address layout beyond the zero/BSS checks already arbitrated
  by earlier lanes, so no constant was taken from raw exe bytes in
  this lane; every constant above is proven inside f3_decomp itself.

## Excluded from the slice (named, with the missing evidence)
- 00e14160, 00e142d0: constants at 0x0104a494 and 0x0106c2e0 have no
  literal definition anywhere in f3_decomp (uses only; a triangle-
  centroid use suggests 1/3 for the latter but that is inference, not
  proof). 00e142d0 also depends on 00e14160.
- 00e15020: the two-argument LocalVec::set semantics are not defined
  in the extracts (add/mul afterwards imply a centroid, but the set
  operation itself is unproven).
- 00e150e0: scale constant at 0x01012054 has no literal definition in
  f3_decomp.
- 00e22050: threshold constant at 0x01017cf8 (a double) has no literal
  definition in f3_decomp.
- 00e21e00, 00e22d80, 00e24de0: scalar deleting destructors —
  allocator/lifetime substrate, the same category as the 22 rows the
  coordinator already arbitrated as modernization; not geometry.
- 00e247a0: in-place array header initialization (container
  substrate: self-pointer storage + capacity-state word), same
  substrate family.
- 00e23a10, 00e23d70: block-release loops over the allocator
  (substrate, same family as arbitrated 00e234e0).
- All other pending rows: larger intertwined bodies (repair, merge,
  part-split, fill-holes, hull construction, constraint insertion)
  left for later slices; not attempted here.

## Flipped-row safety
All 33 rows are appended as new items at the end of
geometry_mesh.rs. No existing item is modified, no shared helper is
changed (the new code only *calls* the existing helpers sub4/dot3/
cross/length3, MeshEdge packing, LinkedMesh::edge_link, and
all_triangle_edge_flags_marked, all read-only uses). Therefore the 29
flipped rows are behaviour-preserving by construction.

## Seams named (per row, in code docs)
00e13210: missing-normals diagnostic report; closest-point tree query
(FUN_00d1dbb0). 00e13660: the 00e13210 query itself. 00e144d0: the
owner's double-returning collide query. 00e120e0/00e12260: AABB tree
query (FUN_00d1d570) + AABB computation (FUN_00cbeb70). 00e121c0: ray
cast (FUN_00d1d0b0). 00e136c0: matrix apply (FUN_00cd51c0).
00e13870: matrix differences apply (FUN_00cd51c0 family).
00e15220: AABB computation, broad-phase query, triangle-overlap test.
00e153f0/00e21fc0: AABB computation (FUN_00cbeb70). 00e11a90:
per-node value setter (FUN_00c7f640), node-vector reset, subobject
release. 00e11e10: vector-is-ok (FUN_00c7f520), ClampedAcos.
00e14fa0/00e14fe0: RemoveTriangle. 00e224d0: Evaluate.
00e22480: virtual Slot01 dispatch. 00e22270: external triple test
(FUN_00deab10). 00e22580: wrapper pair test. 00e239c0: entry handler
Process. 00e25570: needs-flip / flippable / flip predicates of the
triangulation edge. 00e23df0/00e24aa0: point location (find /
LocatePoint). 00e124d0, 00e12360, 00e15830, 00e248b0, 00e24650,
00e21dd0, 00e21e60, 00e22640, 00e22c80, 00e22f20: no seams (complete
bodies).

Layout note for 00e13660: the wrapper reads the result word at offset
0x40 as the fraction and the word at 0x44 as the flag source, per the
extract's Res struct (m_40 / m_44); the port maps 0x44 to the result's
hit-flags field.
