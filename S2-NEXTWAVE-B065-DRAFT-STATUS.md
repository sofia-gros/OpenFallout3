# S2-NEXTWAVE-B065-DRAFT — STATUS: COMPLETE (draft in scratch, VM-only)

- Lane: S2-NEXTWAVE-B065-DRAFT (STEP 2 draft-first, bundle B065 = 71 rows).
- Extraction: step2-scratch-nextwave-b065/{extract_rows.py, rows.json, traces.txt}
  — exactly the typefamily.tsv bundle=B065 ledger:line set.
  G062 nitransforminterpolator.cpp 24 / G063 nihalfspacebv.cpp 24 / G346 blk_00b80000_o2.cpp 23.
- GEN-CLEAR exclusion: 0 rows (no GEN-CLEAR marking for B065).
- HELD: 1 row — ledger-G063.tsv:184 (ACC-CONSTRET, held=HELD): recorded as hold, not drafted.
- Execution-risk notice: the git-clone exec result for vm-drafts/b065 carried an
  execution-risk notice. Per the scratch fallback clause, NO work was done inside
  the clone (no edits/build/git there). The draft was completed in the scratch
  independent crate; integration (placement, lib.rs registration, commit) is for
  the coordinator's finisher lane. Clone b065 / branch nextwave-b065-draft exists
  but is untouched (base da77641).
- Deliverables (scratch): step2-scratch-nextwave-b065/crate/src/
  lib.rs (common Vec3/Plane/EventLog) + b065_interp_a.rs (363 lines),
  b065_interp_b.rs (307), b065_halfspace_a.rs (236), b065_halfspace_b.rs (331),
  b065_staging_a.rs (233), b065_staging_b.rs (379). All files ≤400 lines.
  Japanese doc comments; NO decompiler identifiers in port code or comments.
  Placement map: step2-scratch-nextwave-b065/placement.md
  (all modules -> crates/fo3_gamebryo_core/src/ as b065_*).
- Tests: `cargo test` in the scratch crate (flock -w 1800, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR in scratch, deleted after the run):
  **29 passed / 0 failed** (all 29 are new B065 tests; expected values are
  independent literals from the traces). Warnings in touched files: **0**
  (verified by a warning/error grep on a rebuild). No PC use. No commit
  (scratch fallback: finisher commits).

## Result totals (71 queue rows)
- Implemented: **67**
- Partial (core computation done, named remainder as explicit seam): **3**
- Named holds: **1**

## Per-row table

### G062 nitransforminterpolator.cpp (24 rows: 23 implemented, 1 partial)
- 77 implemented — key_content_for_channel (0=Quaternion,1=Position,2=None,else Tangent)
- 78 implemented — key_count (0→rot +0xa, 1→pos +0x8, 2→scale +0xc, none→0)
- 79 implemented — key_array (0→+0x14, 1→+0x10, 2→+0x18)
- 80 implemented — key_type (0→+0x24, 1→+0x20, 2→+0x28)
- 81 implemented — channel_required (0→+0x1d, 1→+0x1c, 2→+0x1e)
- 82 implemented — compact_data (data present → compact seam call only)
- 83 implemented — channel_differs_from_invalid (data+count>0 → false; else value != -FLT_MAX)
- 84 implemented — load_binary (base→default→last translate→deserialize→pose flag)
- 86 implemented — load_from_stream (base seam→default seam→data vf30 seam, in order)
- 88 implemented — set_transform_data (refcount seams, 3 last indices reset to 0)
- 89 implemented — get_pos_key_info (data: count/array/flag outs + rot type; none: zeros)
- 90 implemented — get_scale_keys (data fields; none: 0/NOINTERP(0)/0/0)
- 91 implemented — new_without_data (translate.x/rotate.y/scale = -FLT_MAX marker)
- 92 implemented — new_with_transform (given transform, no data, indices 0, pose false)
- 93 implemented — key_time_range (pos→rot (type4 = per-axis)→scale; none→0,0)
- 94 implemented — create_sequence_interpolator (base result→clone seam→set data→indices 0→release seam)
- 95 implemented — update_interpolator (pose/same-time shortcuts; pos→rot→scale with the
  trace's crossed last-index mapping: pos interp writes rotation index and vice versa)
- 96 partial — collapse_channel covers pos/scale constant folding; the rotation channel's
  trace is garbled (try/catch-shaped) so its constant test is a named seam for RA
- 97 implemented — copy_interpolator (base seam→32-byte block→fields in trace order)
- 98 implemented — create_interpolator (alloc seam → new_without_data / None)
- 99 implemented — destroy_interpolator (data dec-ref→base destroy→flags&1 free seam)
- 100 implemented — clone_interpolator (create + copy)
- 101 implemented — append_viewer_strings (base→type name→grow if full→set_at→default/data seams)
- 209 implemented — point_not_equal (!(x&&y&&z equal))

### G063 nihalfspacebv.cpp (24 rows: 22 implemented, 1 partial, 1 hold)
- 23 implemented — halfspace_load_binary (link→plane→center)
- 24 implemented — bounding_volume_save_binary (base→sphere→color)
- 25 implemented — set_halfspace_from_plane (distance / normal length)
- 26 implemented — set_halfspace_from_other_bv (entry delegating to 25)
- 27 implemented — matches_bounding_volume (kind==5 && centers equal → 1)
- 28 implemented — transform_plane (row-dot normal; distance = t·n' + scale*d)
- 29 implemented — sphere_plane_sweep (distance/speed formula)
- 30 implemented — halfspace_box_intersect (projection radius + speed)
- 31 implemented — plane_sphere_two_stage (dist/d2/e three-stage)
- 32 implemented — halfspace_pair_intersect (-0.999999 dot gate, constant checks)
- 33 implemented — plane_triangle_intersect (3 distances, speed, -scale*t)
- 34 implemented — forward_sweep_contact (forwarding seam)
- 35 implemented — halfspace_box_sweep (overlap→t=0; approach→t, face-offset point, normals)
- 36 partial — capsule_halfspace_sweep_core: crossing/approach branches fully computed;
  the sphere-sweep delegation is returned as DelegateSphere(center) seam
  (the generic sphere sweep callee is the G063:34 seam)
- 37 implemented — intersect_two_planes (dot>-0.999999 branch, parallel branch, moving branch;
  branch-2 point uses ScaleNormal(n0, d0-d1) per the trace's truncated tail — RA to confirm)
- 38 implemented — sphere_triangle_plane_sweep (per-vertex early hits, deepest-vertex time)
- 39 implemented — halfspace_from_point_and_normal (constant = point·normal, set seam)
- 40 implemented — create_default_halfspace (alloc seam → origin + default normal)
- 41 implemented — clone_halfspace (alloc seam→init→set-from-plane→point copy)
- 42 implemented — create_halfspace_and_call (create→virtual-call seam)
- 43 implemented — halfspace_viewer_name ("%s = HALFSPACE_BV", buffer len = len+16)
- 47 implemented — find_in_container (first match index recorded)
- 184 HOLD — ACC-CONSTRET held row (returns constant 5; GEN/held lane owns)
- 205 implemented — same body as G063:30 (halfspace_box_intersect)

### G346 blk_00b80000_o2.cpp (23 rows: 22 implemented, 1 partial)
- 162 implemented — PassSettings::default (0, 0, 7, 0x16)
- 163 implemented — copy_ref_slots (base seam, per-slot refcount copy, tail copy)
- 165 implemented — call_all_callbacks (74 calls in order)
- 169 implemented — build_permutation_tables (shift formula, two tables, source table = seam input)
- 171 implemented — init_permutation_once (build + flag; shares 169's builder)
- 172 implemented — init_singleton_tables (register seam, 256-copy x2, 5 vectors zeroed;
  shared table/vectors are seam inputs)
- 173 implemented — init_effect_from_texture_owner (setup(2)→size 4→create if uninit→2 params (3,6) inactive)
- 174 implemented — ensure_initialized (build if needed, always true)
- 185 implemented — compare_shorts (a<b ? -1 : 1, equality → 1)
- 186 implemented — dispatch_event_notification (notify→finish→UI dispatch by code
  0xfe/0x10b→(7,8,0), 0x230→(2,8,0); handler/vtable are seams, trailing locals reset)
- 187 implemented — has_listed_item_in_range (range gate + 33-value listed set from trace)
- 379 implemented — render_effect_with_source (set→render alt/main→clear)
- 380 implemented — render_with_two_textures (accumulator order swapped 0←tex1, 1←tex0)
- 381 implemented — set_value_with_context (save context→write field→restore)
- 382 implemented — accumulate_component_values (context 39, 2 iterations, mode 0/1/3
  offsets 15/0/25, destination += 38 elements per iteration)
- 385 implemented — plan_end_of_frame_effects (last==-1 → effect 34; swap/temp rules)
- 386 implemented — retime_effect (clamp ratio to [lower,1]; duration*(1-ratio); reset→1.0;
  lower bound is the shared-zero seam input, canon body read in f3_decomp)
- 387 implemented — test_sphere_frustum (6 planes, disable when radius <= distance)
- 388 implemented — shadow_light_contribution (shadow fade 1-d², dot clamp, max scale)
- 391 implemented — cull_scene_objects (kind 1..=5 → pass A 0x5c/0x58, 0x11 → pass B
  0x1ca/0x1c8, props reset, cull seam; renderer/notify are seams)
- 392 partial — collect_light_weights is the fully computed first phase
  (40 cap, weight = 1-(dist-radius)/attenuation.x clamped 0..1, total/count);
  the direction/color accumulation and output-light writes use binary-global
  constants and manager seams — named remainder for RA/finisher
- 393 implemented — compute_fade ((|offset+camera-center| - radius)/range)
- 394 implemented — write_slot_reciprocals (slot<3, numerator/arg as f64→f32,
  numerator constant is a seam input)

## Notes for verification lanes
- All external callees are event-log seams or injected inputs; verify event
  order and field mutations row by row against
  step2-scratch-nextwave-b065/traces.txt.
- G062:95's crossed last-index mapping (pos↔rot) is trace-faithful, not a typo.
- No PASS self-certification: this is a draft under draft-maximization mode.
