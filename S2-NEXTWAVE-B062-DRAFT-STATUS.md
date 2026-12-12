# S2-NEXTWAVE-B062-DRAFT STATUS: COMPLETE (draft in scratch, VM-only)
- Lane: S2-NEXTWAVE-B062-DRAFT (STEP2 draft-maximization, bundle B062 = 63 rows).
- Extraction: step2-scratch-nextwave-b062/{extract_rows.py,rows.json,traces.txt} — exactly the typefamily.tsv bundle=B062 ledger:line set (63). GEN-CLEAR exclusion: 0 rows (no GEN-CLEAR in B062).
- Execution-risk notice on the clone-creation exec result: recorded. Per the brief's scratch-fallback clause, NO work was done inside the clone (no edits/builds/git there). The draft body + tests were completed in an independent crate in scratch: step2-scratch-nextwave-b062/crate/. Integration (placement, lib.rs registration, commit) is for the coordinator's finisher lane; placement map: step2-scratch-nextwave-b062/PLACEMENT.md.
- Modules (all ≤400 lines, Japanese doc comments, no decompiler identifiers): vec4, b062_havok_a/b/c (→ fo3_physics), b062_twins, b062_capsule_a/b/c (→ fo3_gamebryo_core).
- Tests: `cargo test` in the scratch crate (flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch, deleted after): **21 passed / 0 failed**. Expected values are independent literals from the traces. Warnings in touched files: 0 (one type error + one unused-variable warning found in run 1 and fixed; run 2 had 1 test-literal failure in the AABB test's identity-transform setup, fixed; run 3 all green).
- Mode: DRAFT — no PASS self-certification.

## Totals (63 rows)
- Implemented: 45
- Partial (core computation landed, remainder as named seam): 15
- Holds: 3 (all HELD rows in the census)

## Per-row table
### G032 Havok (f3blk_00a80000_o2_2.cpp) — 21
- 241 implemented — visit_shape_tree (collect/visit seams, release-on-exit, recursive 1/0)
- 317 partial — validate_hull: face-distinct + pair loop + Euler check landed; inner-check and pair-check are seams; eps=0.001
- 318 partial — dispatch_hull_query: point accumulation + transform restore count + choose dispatch landed; build/path evaluators are seams
- 338 implemented — sweep_arc (step, normalize, rotate seam, do-while callback order)
- 339 implemented — draw_cross (3 axes, ±size lines)
- 340 implemented — draw_arrow (45° then −90° head lines, −scale*0.333)
- 342 implemented — draw_cone (segment_length=coneSize/coneAngle, points then lines)
- 343 implemented — constraint_pivots (kinds 0/1/2/7 → 0, else 1)
- 345 partial — embedded_entry (type-byte==1 gate + signed offset) landed; point-pair construction + callee call are seams
- 349 partial — transpose4 + mopp_tail_sources (remainder 1/2/3 source substitution) landed; abs/adjust/program-run are seams
- 350 implemented — setup_ray_query (invLength, scale, doubled direction, index 16)
- 351 implemented — setup_sphere_query (inverse scale, doubled centre diff/radius, index 16)
- 360 implemented — shape_aabb (±3.40282e38 init, min/max, radius+tolerance expand)
- 364 implemented — multiply_matrix6 (block order + adds)
- 366 implemented — plane_from_points (cross, 1/sqrt(l2) or 0, d=dot with v0)
- 367 partial — build_fan: edge wiring, vertices, normal/distance, degenerate→2 landed; free-face pool staging is a seam (sequential slots)
- 368 partial — find_nearest_triangle: visited marking, edge test, 0.9 neighbour guard landed; tolerance constant value is a seam (currently 0.0, RA must supply)
- 370 partial — sample_support_directions: 3-axis ± evaluation + shrinking-limit perpendicular loop landed; per-direction support evaluation is a seam
- 371 implemented — mopp_obb_range (abs columns, ±radius, ±1 int range, >>16 query fields)
- 383 implemented — sheet_corners (cache when clean; out[3..0] order; cache+clear dirty)
- 408 implemented — box_planes (per-axis normal, distance = cy*ay+cx*ax+cz*az in trace order)

### G041 twins (small_11060552_36.cpp) — 21
- 167 implemented — init_twin_record (token order, zeros, tail flag 1)
- 169 implemented — construct_with_registrations (base→table→4 registrations)
- 171 implemented — forward_with_members (member order b,a)
- 178 implemented — viewer_init_values (0,0,i32::MIN)
- 180 implemented — set_table_pointer (null-safe)
- 182 implemented — forward_at_offset (value,0)
- 186 HOLD — census held=HELD (ACC-ADDRRET)
- 192 HOLD — census held=HELD (HAND)
- 193 implemented — swap_byte_pairs (4/7,5/6,8/11,9/10)
- 201 implemented — ReplaceState::replace (base→save→−1→tail)
- 207 implemented — forward_value
- 232 implemented — call_global_target
- 238 implemented — call_two_slots (consecutive slots in order)
- 239 implemented — reciprocal_pair (1/divisor, 0)
- 240 implemented — scaled_ratio (enabled gate; numerator/denom*factor*input)
- 241 implemented — set_pair
- 242 implemented — select_priority (flag→70s, 0x1000, 0x4000, default; note: canon's third branch dereferences the second operand unguarded — drafted via the flags value)
- 245 implemented — allocate_scaled (count*8)
- 246 implemented — call_import
- 247 implemented — forward_global (value,0)
- 248 implemented — sweep_entries (f10>0 gate, move f4→fc, zero f4/f8/f10, tail 0)

### G063 capsule BV (nicapsulebv.cpp) — 21
- 48 implemented — find_match (scan, record index, first hit)
- 59 implemented — capsule_matches (kind==2 && record equal → 1)
- 60 partial — recompute_derived formulas landed; the global factor constant's value is a seam parameter
- 61 partial — copy_capsule (4 fields + recompute; recompute factor seam as in :60)
- 62 partial — transform_capsule_to_world (scale/rotate/translate order + recompute seam)
- 63 implemented — solver_outcome wrapper A (state 3/2 gate, negated normal when wanted)
- 64 implemented — solver_outcome wrapper B (same composition)
- 65 HOLD — census held=HELD (ACC-CONSTRET, returns constant 2)
- 66 implemented — sweep_sphere_against_capsule (nonzero-motion branch uses segment-segment, else point-segment; radius-sum square compare)
- 67 partial — capsule_swept_hit: relative-velocity branch + radius compare landed; swept-body distance is a seam
- 68 partial — capsule_triangle_plane_reject (extent=max(half,radius), plane-distance reject) landed; final triangle-triangle distance stage is a seam
- 69 partial — capsule_triangle_static (separation ≤ 0 → time 0 + point) and plane reject landed; motion/query-solver stage is a seam
- 70 implemented — create_with_arg (construct + virtual-call seam)
- 71 partial — load_capsule_order (sub-object ×3 → holder writes ×2 → recompute) as ordered log; holder internals are seams
- 72 implemented — save_capsule order (base→center→axis→scalar→scalar)
- 73 partial — copy via copy_capsule; canon copies additional scalar fields beyond the capsule's 4 main fields (field-by-field copy beyond those is a seam)
- 74 implemented — create_default_capsule (lengths 1.0, alloc gate, recompute)
- 75 implemented — clone_capsule (alloc gate → copy)
- 76 implemented — capsule_registration_name/len/index (" = CAPSULE_BV", len+14, grow gate)
- 140 implemented — segment_segment_distance_squared (full trace branch tree) + point_segment_distance_squared
- 196 implemented — create_with_arg (same body as :70, canon duplicate row)
