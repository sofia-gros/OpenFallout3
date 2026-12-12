# S2-NEXTWAVE-B075-DRAFT — STATUS: COMPLETE (draft committed, VM-only)

- Lane: S2-NEXTWAVE-B075-DRAFT (STEP 2 draft-first, bundle B075 = 46 rows).
- Worktree: ~/workspace/openfallout3/vm-drafts/b075 (git clone --local from
  vm-drafts/BASE, branch `nextwave-b075-draft`, identity sofia-gros
  <sofiagros4@gmail.com>). No PC use. BASE has no GitHub origin.
- Commit: **300062b** (parent = base da77641). Local only, no push.
  Private target dir deleted after the run.
- Row extraction: step2-scratch-nextwave-b075/rows.json + traces.txt + perrow/.
  The 46 rows are exactly the typefamily.tsv bundle=B075 set (all
  ledger-G031.tsv, src/f3staging/f3blk_00a40000_o2_3.cpp, family HAND,
  verdict 関数がない未実装). GEN-CLEAR exclusion: none. HELD: none.
- Canon re-reads in f3_decomp (same staging file): pseudoAngle body,
  MOPP opcode table, constants 1.2 / 1e-7 / 2^-16 / 1e-4 decoded from
  units.json double entries.
- Placement: 10 new modules in crates/fo3_physics/src/ (b075_gsk,
  b075_agent, b075_constraint, b075_constraint_b, b075_chain, b075_mopp,
  b075_mopp_b, b075_geom, b075_hull, b075_hull_b) + lib.rs registration.
  All files ≤400 lines. Japanese doc comments; NO decompiler identifiers
  in port code or comments.
- Tests: `cargo test -p fo3_physics --lib` (flock, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR in scratch): **62 passed / 0 failed**, of which
  **22 are new B075 tests** (baseline 40). Expected values are independent
  literals derived from the traces / canon source. Warnings in touched
  files: **0**.
- Mode: DRAFT-MAXIMIZATION — no PASS self-certification anywhere below.

## Result totals (46 queue rows)
- Implemented: **33**
- Partial (core computation landed, named remainder as explicit seam): **13**
- Named holds: **0**

## Per-row table
- G031:143 — partial — process_agent: GSK/weld/closest/add-point control flow landed; GSK solve, weld, manager, representative registration are seams
- G031:144 — implemented — support_radius_sum (cross lengths in f64 sqrt, per-object scale, dot in trace order)
- G031:146 — implemented — separating_velocity (interpolated mass centers, asymmetric ×1.2 / ÷1.2 by sign, A add / B subtract)
- G031:147 — partial — build_query_frames: t = time_scale × f, dual swept lerp order, relative + compose sequence; transform composition bodies are seams
- G031:149 — implemented — recalculate_contact (relative transform, dim-based point selection, radius subtraction into normal w); GSK solve itself is a seam trait
- G031:154 — implemented — expand_aabb_by_corner (component product, transform, per-component min/max incl. w)
- G031:184 — partial — resolve_contents: data / registry-apply / default branch order + expected-type compare returning 0; ownership operations are seams
- G031:271 — implemented — TaskOptions::default (0s, -1 sentinels, flag word 0x103, final field 1)
- G031:277 — implemented — build_angular_jacobian (identity-rotation branches, weighted sum + epsilon, response/velocity scales, type byte 0x0B, epsilon added to angularA.x)
- G031:278 — implemented — build_multi_axis_schema (reverse index order loop, axis/weight advance abstracted by builder closure)
- G031:279 — implemented — emit_single_entry (build seam + field = input×pair, epsilon, type byte 8)
- G031:280 — implemented — build_linear_bilateral_core (pivot version; self-difference rhs = 0 path preserved)
- G031:281 — partial — run_linear_bilateral: begin/end/flush order landed; the three stages are seams
- G031:282 — implemented — emit_linear_bilateral_self (core with pivotA twice, linear w = rhsFactor × customRhs, epsilon, type 5)
- G031:283 — implemented — same core via the self-pivot emit family (canon is an inline forwarder)
- G031:284 — implemented — emit_linear_bilateral_pair (both pivots, rhs from pivot difference, fields copied, type 6)
- G031:285 — implemented — emit_linear_bilateral_negated (fields scaled by -rhsFactor, type 7)
- G031:286 — implemented — build_limited_bilateral (error length vs limit, fourth-root fraction, 3-axis rebuild, error×fraction writeback); axis builders are seams
- G031:288 — implemented — build_motor (build then mass, result returned by value)
- G031:291 — partial — decompose_block_chain: symmetric diag assembly, regularizer, next-block (zero on last row), lower-transpose product subtraction, diagonal floor, upper = diag × next; element pairing and diag inversion are seams
- G031:293 — implemented — decompose_scalar_chain (diag + damping, adjacent only when next exists, floor, upper = adjacent/diag)
- G031:295 — partial — run_obb_vm entry: code store, init, query generation, reindexing mask = first byte 0x0D ? all-ones : 0; query generation body is a seam
- G031:297 — partial — run_long_ray_vm: full opcode dispatch (split families, cuts, jumps, chunk, data-offset, scale, term 4/8/16/24/32, reoffset, property 8/16/32, return), do_compare/do_cut landed; split-child recursion and early-out hit-point detail are seams; SCALE offset follows the trace's subtract-then-scale order (canon's second application target is ambiguous in the trace)
- G031:298 — partial — prepare_mopp_cast: fraction reset, inverse = 1/center.w, tolerance = center.w × 2^-16, centered deltas × tolerance, type 13 → index -1; the VM run itself is the b075_mopp seam
- G031:303 — implemented — project_support_range (per-child support both directions, missing child = 0..0, min/max fold)
- G031:308 — implemented — triangle_normal ((b-a)×(c-b), w=0, normalize with zero-length → 0 rule)
- G031:309 — implemented — quad_dihedral_angle (two triangle normals, unit edge with 0-inverse rule, atan2 of cross-projection / dot)
- G031:311 — implemented — ray_triangle (Moeller-Trumbore, culling det < 1e-4, |det| < 1e-4 otherwise, u/v range checks in trace order)
- G031:316 — implemented — cast_ray_translated (both ends shifted by -translation, delegated)
- G031:323 — implemented — translated_shape_aabb (child AABB seam + rotated offset added to min and max)
- G031:324 — implemented — cast_ray_translated_collector (level +1 / delegate / level -1, hit → key 0; timer marks omitted as measurement-only)
- G031:325 — implemented — quick_sort_vec4 (midpoint pivot copy, swap only when i≠j, left recursion + right loop)
- G031:327 — implemented — solve_three_planes (cross columns, determinant gate 1.1920929e-7, Cramer solve, a/b swap when i>j)
- G031:328 — partial — expand_edge: visited check + add, neighbours gate, first neighbour plane push, two recursive edges with plane computation; neighbour enumeration and plane-from-points are seams
- G031:332 — implemented — perpendicular_seed (1e-6 degeneracy → x-axis cross; else y-axis cross with z fallback under FLT_EPSILON)
- G031:333 — implemented — vertex_plane_angle + pseudo_angle (canon body recovered from f3_decomp: eps rules, 4.0/8.0 wrap, sentinel 1.70141e38)
- G031:338 — implemented — to_unit_cube (center/extent from AABB, per-axis reciprocal gated by 1.1920929e-7)
- G031:339 — implemented — from_unit_cube (scale by extent then add offset)
- G031:340 — implemented — is_single_line (index-count branches, direction-difference tolerance, longest-edge selection incl. 4th point rule)
- G031:341 — implemented — find_common_tangent (reverse scans, dot > 1e-7 threshold, 2(na+nb) pass cap, seed recomputation order)
- G031:343 — implemented — weld_vertices (x-window 0.01 backward scan, distSq < tolerance, consecutive-duplicate skip run)
- G031:344 — implemented — build_plane_from_points (cross, orientation dot > 1e-6 flip, length² > 1e-4 gate, w = -dot(plane, a))
- G031:345 — partial — debug_dump_array: per-element formatted append loop landed; 0x80 buffer allocation/free and the format string itself are seams (format text not present in the trace)
- G031:347 — implemented — reweight_neighbours (angle zones around 0/4/8 with radius as tolerance, from/to selection by origin identity, per-entry angle, sort when >1)
- G031:357 — implemented — run_query_wrapper (capacity dont-free bit 0x80000000 gate, masked capacity × element size free with kind 0x17, output token returned)
- G031:367 — partial — build_hull driver: collect, restore-gated unit-cube, sort, weld, simplify gate (n<300, 0.001), iterate-to-stable loop (w reset, hull clear, build/post/clean/add/clean), restore; stage bodies are seams
