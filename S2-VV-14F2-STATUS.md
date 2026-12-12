# S2-VV-14F2 STATUS — verification finisher for hkgpmesh.cpp (58 rows, ledger-G145)

Lane: VV-14F2 (finisher, succeeding VV-14 read-only audit and VV-14F stopped lane).
File: src/havok/common/internal/geometryprocessing/mesh/hkgpmesh.cpp (ledger-G145, 58 queue rows).
Canon: f3_decomp/src/havok/common/internal/geometryprocessing/mesh/hkgpmesh.cpp (read-only; bodies re-read via vv-14/scratch/canon_bodies.txt extracts, spot-checked against the canon file structure).
Clone: ~/workspace/openfallout3/vm-drafts/vv-14f (local clone of vm-drafts/b082 @ 708192a, git identity sofia-gros <sofiagros4@gmail.com>).
Commit: **f06b440** "VV-14F2: hkgpmesh.cpp verification fixes (G145)" — local only, NOT pushed.

OWNER PRE-AUTHORIZATION: The owner explicitly approved in plain words on 2026-12-07 14:57 JST that git/edit/build/test work inside this project's own clones may proceed. Standing owner rule (2026-11-26): when a lane stops on an execution-risk notice attached to the project's OWN output, a finisher is re-dispatched immediately with that authorization stated — the pipeline never parks. This lane proceeded under that authorization; no stop occurred.

## Tests (exact commands and counts)
Discipline for both runs: `flock -w 1800 ~/workspace/.cargo-build.lock`, `CARGO_BUILD_JOBS=2`, private `CARGO_TARGET_DIR=~/workspace/openfallout3/vm-drafts/vv-14f/target-vv14f2` (deleted after the final run). Cargo is not on the default PATH; the toolchain bin dir from handover-pack/HANDOVER.md §7 was used.

- Baseline (job 1, before any edit):
  `flock -w 1800 ~/workspace/.cargo-build.lock env PATH=/home/hatch/.rustup/toolchains/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=~/workspace/openfallout3/vm-drafts/vv-14f/target-vv14f2 cargo test -p fo3_physics b082`
  → **24 passed; 0 failed** (containers 7, geom 5, geom2 6, ops 6; 40 other crate tests filtered out). This supplies the missing scoped-test leg for the 28 class-(a) rows.
  (First attempt failed with `env: 'cargo': No such file or directory` — PATH issue only, resolved as above.)
- After fixes (job 3, same command): **32 passed; 0 failed** (containers 6, geom 6, geom2 6, ops 5, report 2, composite 2, merge 3, rebuild 2). Private target dir deleted afterwards.

## Summary — all 58 rows, exactly one class each
- (a) matched as drafted, flip-ready (VV-14 element audit + test leg above): **28 rows**
- (b) fixed/implemented by VV-14F2 (need a SEPARATE lane's independent re-audit before any flip — NOT claimed flip-ready): **22 rows**
- (c) named holds: **8 rows**

## (a) Matched as drafted — 28 rows (VV-14 §(a) verdicts, unchanged)
00e22970, 00e229f0, 00e234e0, 00e23860, 00e238e0, 00e23a10, 00e23a60, 00e23af0, 00e23c70, 00e23cf0, 00e24760, 00e22ec0, 00e23080, 00e24140, 00e241a0, 00e247a0, 00e22500, 00e24de0, 00e24f70, 00e25f00, 00e23800, 00e21e00, 00e22d80, 00e22450, 00e22470, 00e22050, 00e22de0, 00e23d70.
Note: two (a)-row kernels (00e23a10's block-list release, 00e238e0's two-array free) were moved **unchanged** from b082_mesh_ops.rs to the new b082_mesh_composite.rs during a file-size split (repo rule: ≤400 lines/file); code identical, tests green.

## (b) Fixed/implemented by VV-14F2 — 22 rows (per-hold disposition)
- 00e13fa0 BoundsMesh (geom::bounds_center_and_extents): added the missing trace segment — extents saved, reciprocal-approximation (r=1/t, p=r·t·r, result 2r−p over the shuffled extents, w from a constant parameter), then centre-normalize seam, extents-normalize seam, node-vector-reset seam in canon order, extents restored, final centre scale, hull-build seam called iff the flag is set. Caveat for re-audit: the hardware reciprocal approximation's initial guess is modelled by the exact reciprocal + one Newton step; the approximated value is consumed only by the normalize seam and then discarded (canon restores the saved extents).
- 00e14160 (geom::support_error_accum): split into canon's two separate loops — a break in the vertex loop no longer skips the triangle loop; the triangle loop now computes each centroid inline (sum × centroid coefficient) as canon does.
- 00e142d0 (geom::grid_refine_search): best is reset to the initial-best constant at the start of every iteration; Q.w is now `w_base − dot3(Q, target)` (canon constant minus dot) instead of `1.0 − dot3`.
- 00e14620 CollectPoints (geom::collect_points, new): full body implemented — build-check seam (!= success → immediate return), pending-stack loop, centre/radius/depth per cell, distance seam, invert handling, collect with w = sqrt(distance)·scale, 8-child expansion with depth bits. Fragment defect also fixed: cell_center_radius now returns the horizontal sum of the squared deltas (was dot3(square, square)).
- 00e14b30 CheckError (report::check_error): query seam is now called with argument 1; the report path calls the report seam with (id 0x4c5c2afa, error, line 0xb29), calls the break seam iff it returns true, then the destroy seam.
- 00e15020 (ops::remove_triangles_by_key): the transform seam (with its key argument) is now invoked on the centroid between the centroid computation and the query-object seam call, as canon orders it.
- 00e150e0 EdgeMeshFlip (ops::flip_edges_by_key): after the link-clear loop, the collected pairs are passed to the reverse-edge merge seam before the done-flag is cleared.
- 00e175b0 (merge::warmup_edges, new; loop 1 already matched): second loop implemented — per triangle/edge: normal-validity seam, master-only, bound-edge link-normal validity, dot > 0.9999 skip, normal sum, tetrahedron volume < 1.192092896e-07 skip, normalize-success gate (length² > 0), both operation indices ≥ 0, shape-hit seam, push both warmup points on miss.
- 00e18a50 (composite::reset_state_and_free, new): composite in canon order — ResetState seam, three array frees (elem 4 / 16 / 16), sub-object destructor seam, ClearBuffers seam, then FreeAllItems+FreeAllBlocks for the +0x20 sub-object and the +0x08 sub-object. (vptr assignments are C++ plumbing, no Rust counterpart.)
- 00e1b750 ctor (ops::mesh_state_defaults): extended to the full field set in canon assignment order (~25 fields incl. five 0x80000000 capacity words, the f64 initial value, the shared-pointer flag), sub-object construct seam called mid-sequence, ResetState seam called last; computed value unchanged (sqrt(angle)·scale_a·scale_b·2).
- 00e1d900 (composite::build_pair_and_process, new): builder fill seam (mode 0) fills the pair, then the process seam is called with (pair, −1).
- 00e1d960 MeshMerge (merge::mesh_merge, new): full body — create+init seam, report seam (line 0x8fd), repeat { refresh both, query pairs, try-merge seam } while any merge occurred; if any: report (0x918), refresh both, re-query, merge-pair selection (merged-set skip + 6 vertex checks) with remove-triangle seams on both sides, report (0x939), refresh self, return true; otherwise delete seam and return false.
- 00e1f360 Factory (ops::factory_decide): prepare seam call added; destroy path now destroys only non-null pieces (via destroy seam + record list); pieces-cleanup seam after the append/destroy branch; builder-destroy seam at the end.
- 00e21100 RebuildMesh (rebuild::rebuild_mesh, new): first loop was already matched (kept); the per-group grid rebuild is now implemented behind a GridOps seam trait — positions from boundary-edge starts, project, transform/round/find/insert with encoded-index write-back ((enc&1)|(n<<1)), constrain per boundary edge, componentCount > 1 → triangulate + remove-group seam + new faces (material −1, links 0, group/plane/tag, vertices from encoded>>1 boundary starts) for grid faces with flag 0x10; final remove-by-count / cleanup / refresh seams and dirty flag cleared. gridRound is a seam parameter (its body is not in this canon function).
- 00e21ce0 ReportNotImplemented (report::report_not_implemented): message seam now receives (text, id 0xcfa7dfcc, line 0x118) and returns bool; break seam called iff true; destroy seam; returns 0.
- 00e22520 (report::error_message, new): stream-put of the text seam value, message seam (id 0x50cc4da8, line 0x2c), break seam iff true, finish seam.
- 00e23b50 DestroySpawnedObject (composite::destroy_spawned_object, new): sub20 FreeAllItems → sub20 FreeAllBlocks → sub08 FreeAllItems → sub08 FreeAllBlocks → conditional sized self-free on flags&1.
- 00e24850 (composite::push_front_block_list + BlockList, new): block-based allocation — if blockCount == 0 or the first block has no free node, the add-block seam runs; the allocate seam yields the node; link-in (prev = 0, next = head, head->prev = node, count++, head = node) matches canon (the draft's manager free-list kernels model a different mechanism and were not used).
- 00e24a80 (composite::process_entries_and_release, new): ProcessEntries seam on the +8 sub-object, then the block-list release procedure on the +0x20 sub-object, in canon order.
- 00e27850 (geom2::transformed_point_bounds): range base is now a parameter (canon constant) instead of the hardcoded 1.0; the equalize step sets size[j] = size[i] directly (was a recompute that only agreed when pad_ratio = 0.5); trailing calls added in order — work-apply seam, sub-apply seam, rebuild seam (1).
- 00e27b50 (geom2::build_2d_transform): trailing calls added in order — sub-apply seam with the built matrix, rebuild seam (1). (fScale base was already a parameter.)
- 00e27df0 (composite::mesh_root_destructor, new): composite deleting destructor in canon order — rebuild seam (1), sub-destructor seam, entry-array free (elem 8), sub28 list-release seam, sub28 block-free seam, ProcessEntries seam, ClearAndFreeItems seam, conditional sized self-free on flags&1. (vptr assignments are plumbing.)

New files created for the fixes (repo 400-line rule): b082_mesh_report.rs (103), b082_mesh_composite.rs (241), b082_mesh_merge.rs (249), b082_mesh_rebuild.rs (249); all b082 files ≤ 400 lines. No decompiler identifiers (FUN_/DAT_/Cls_) anywhere in the b082 sources (grep-verified).

## (c) Named holds — 8 rows
- 00e160f0 CollisionWorld clip/generate — 180-line canon body (triangle clipping buffers + generated-mesh output); no draft kernel existed and the element trace (clip epsilon handling, buffer swap/generation order) was not reducible to the existing seam patterns within this lane without inventing behaviour. Hold for a dedicated lane.
- 00e1b820 PartMesh — 300-line canon body (parts/maps/destinations/edgeMap construction); the draft's partition_by_part is only the group != −1 filter fragment. Hold: full construction not implemented.
- 00e1de00 BuildStatus — 706-line canon body; no kernel. Hold.
- 00e1f4e0 FillHoles — 351-line grid-generation/repair body; no implementation (the draft's collect_group_boundaries belongs to 00e21100). Hold.
- 00e275d0 Mesh root-build/teardown — 458-line canon body; no kernel. Hold. (Several (b) rows call it as a seam; the seam call sites now match, the body itself remains unimplemented.)
- 00e27c90 — 760-line canon body (quaternion/matrix compose + 00e27850 call); no kernel. Hold.
- 00e21e30 ~dtor — canon body is empty; no computation to port and no port-side type exists. Hold until a port-side type exists.
- 00e22db0 ~dtor — canon body is empty; same as above. Hold.

## Discipline notes
- Commit f06b440 is local to the clone; nothing was pushed.
- Private target dir target-vv14f2 deleted after the final test run; clone working tree clean.
- All fixes were written from the canon traces only; where a canon value is a global constant, it enters as a named seam parameter, consistent with the draft bundle's existing pattern.
