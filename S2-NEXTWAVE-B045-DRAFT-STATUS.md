# S2-NEXTWAVE-B045-DRAFT — STATUS: COMPLETE (draft committed, VM-only)

- Lane: S2-NEXTWAVE-B045-DRAFT (STEP 2 draft-first, bundle B045 = 72 rows / 6 files).
- Worktree: ~/workspace/openfallout3/vm-drafts/b045 (git clone --local from vm-drafts/BASE, branch `nextwave-b045-draft`, identity sofia-gros <sofiagros4@gmail.com>). No PC use. No push.
- Commit: **fc96c71** (parent = base da77641). Tree clean. Private target dir deleted after the run.
- Extraction: step2-scratch-nextwave-b045/{extract_rows.py,rows.json,traces.txt} — the 72 rows are exactly the typefamily.tsv bundle=B045 set (ledger:line), VA-verified per ledger row during extraction.
- GEN-CLEAR check: no GEN-CLEAR rows in B045 (families: HAND 71, FWD-CALL1 1). Nothing excluded.
- Placement: fo3_gamebryo_core: b045_particles_data, b045_age_death, b045_mesh_psys + lib.rs registration. fo3_physics: b045_curve, b045_rigid_body, b045_simulation + lib.rs registration. All files ≤400 lines (399 max). Japanese doc comments; NO original identifiers in port code or comments (grep-verified).
- Tests: `cargo test -p fo3_gamebryo_core -p fo3_physics --lib b045` (flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch): **35 passed / 0 failed** (gamebryo 21, physics 14). Three initial test expectations were wrong against the traces and were corrected from the traces (render-order sort is descending; negative curve param extrapolates with the raw fraction). One run was SIGTERM-killed mid-build by the environment; re-run completed. Warnings in touched files: **0**. Final amend after the test run was comment-only (2 doc lines trimmed for the 400-line limit).
- Mode: DRAFT-MAXIMIZATION — no RA call, no PASS self-certification anywhere below.

## Result totals (72 queue rows)
- Implemented: **36**
- Partial (core computation landed, named remainder as explicit seam): **28**
- Holds: **8** (traces carry only type/layout declarations or a single opaque call — no decidable body; no fake stubs written)

## Per-row table

### niparticlesdata.cpp (b045_particles_data)
- G068:192 — implemented — remove_particle (last-element swap over all present arrays in trace order, active -= 1)
- G068:193 — partial — create_particles_data (field zeroing + consistency 0 in trace order; base construction is a seam input)
- G068:194 — implemented — create_sized_object (0x70 allocation size, mark = 1)
- G068:195 — implemented — sort_render_order (quicksort, trace comparison directions → descending)
- G068:196 — implemented — set_rotations (replace, old dropped)
- G068:197 — implemented — PointerSlot::set_pointer (replace)
- G068:198 — implemented — CappedAliasSlot::set_alias (count clamped to 0x10 before replace)
- G068:199 — implemented — prepare_render_order (lazy alloc, identity indices, dot with frame Y components, sort when active > 1)
- G068:201 — implemented — particles_equal (base seam + radii/active/sizes/rotations/angles/axes/texture/sub-offsets in trace order)
- G068:202 — partial — load_fill_values (old-format single-value fill / new-format 1.0 fill / element copy); the full version-gated stream walk is a seam
- G068:203 — implemented — save_header_fields (flag/active write order)
- G068:204 — implemented — viewer_string_names (10 entries in trace order)

### nipsysagedeathmodifier.cpp (b045_age_death)
- G072:379 — partial — link_object (base link seam, loaded spawn token stored)
- G072:381 — implemented — update_ages (reverse scan; spawn path child-time = lifespan + time − new age, then count-set; non-spawn path count-set only)
- G072:382 — partial — create_clone (0x20 alloc seam, init order, member-copy + has-string copy order as events)
- G072:383 — partial — process_clone_spawn (clone-map lookups are seam inputs; found → clone value, missing → original)
- G072:384 — implemented — load_binary (flag byte != 0 → has_string)
- G072:385 — partial — save_order (base save seam → flag write → link write)
- G072:386 — partial — age_death_viewer_entries + StringArray::push_grow (grow rule landed; string formatting is the seam surface)
- G072:388 — implemented — clamp_spawn_value (below lower → 0, above upper → 1)
- G072:465 — implemented — age_death_rtti_token (constant token returned)
- G072:466 — implemented — destroy (cleanup event, delete only when flag bit0)
- G072:467 — partial — create_spawn_modifier (0x40 alloc seam → construct seam)
- G072:468 — partial — create_spawn_modifier variant (different allocator seam, init call after creation incl. null case)

### nimeshpsysdata.cpp (b045_mesh_psys)
- G072:407 — implemented — process_range (per-index call events in order, upper clamped to limit field)
- G072:408 — partial — two ProcessClone calls in order (base + mesh node) as seams — no other computation in trace
- G072:412 — implemented — clear_flags_range (clear bit0 only for present elements, base call last)
- G072:413 — implemented — clone_modifier_to (base copy seam, emitter clone stored, active copied)
- G072:415 — partial — link_mesh_node (base link seam; refcount dec/destroy-old/inc-new on change)
- G072:416 — partial — create_mesh_data_clone (0x98 alloc seam; clone_to runs even on alloc failure, per trace)
- G072:417 — implemented — save_mesh (value 4B, active 1B, count 4B, per-element id or 0, link save last)
- G072:418 — partial — remove_mesh_particle (generation read first, base-remove seam, child remove/set order, slot-release seam only in the non-last branch)
- G072:419 — implemented — resize_children (shrink from tail, grow by appending created children)
- G072:420 — implemented — add_pool (set size, then set at index)
- G072:462 — partial — release_slot_ref (out-of-range → dec/destroy; in-range with room → store into slot seam)
- G072:463 — implemented — push_type_name (grow = index + grow amount when at capacity)

### hkplinearparametriccurve.cpp (b045_curve, fo3_physics)
- G263:2 — HOLD — trace is a single opaque call with no body; nothing decidable
- G263:4 — partial — FloatArrayCopy::copy_from (capacity-mask rules + element copy landed; height-field shape construction is a seam)
- G263:6 — implemented — store_byte (write byte, return output position)
- G263:9 — implemented — count_minus_one_as_double ((field − 1) as f64)
- G263:10 — implemented — interpolated_slot_value (index clamping branches + (t − i) * interval + slot[i])
- G263:18 — implemented — zero_float (0.0)
- G263:19 — implemented — point_at (negative → index 0 with raw fraction, interpolate or last point)
- G263:20 — implemented — find_nearest_point (segment walk, 0.99/0.01 corner rule, closed-loop end re-evaluation)
- G263:21 — implemented — tangent_at (smoothing blends both sides, (smooth − dist) * 0.5 / smooth)
- G263:22 — partial — up_at (dot < 0.98 → cross with reference, else perpendicular seam input; normalize)
- G263:23 — partial — copy_points (copy + required bytes; capacity reallocation is a seam)
- G263:24 — partial — LinearCurve::default (smoothing 0.01, closed_loop false landed; up-reference vector components come from unnamed globals → seam field)

### hkprigidbody.cpp (b045_rigid_body, fo3_physics)
- G287:18 — implemented — kind_is_three_or_four (4 compare, then 3 compare, shared true tail)
- G287:19 — partial — forward_bool_as_int (bool → int conversion landed; apply target is a seam)
- G287:20 — partial — forward_value_to_subobject (value forwarded unchanged; vtable target is a seam)
- G287:21 — HOLD — trace carries only an output struct declaration; the scaled-minimum computation body is absent
- G287:22 — HOLD — trace carries only stub declarations; no body
- G287:23 — HOLD — trace carries only a layout declaration; no body for the counted operation
- G287:24 — HOLD — trace carries only a callee declaration; no body
- G287:25 — HOLD — trace carries only an allocator declaration; the clone body is absent
- G287:26 — implemented — FlagByte (default 0, copy = value copy)
- G287:27 — HOLD — trace carries only a layout declaration (audio interface member); no method body
- G287:28 — HOLD — trace carries only a body-layout declaration; no method body
- G287:29 — implemented — create_pair_record (base args (first, second, 0) seam, tail field = 2)

### hkpsimulation.cpp (b045_simulation, fo3_physics)
- G297:2 — implemented — dispatch_by_type (type 0 = all stages; 1/2/3 = matching stage; returns type)
- G297:3 — implemented — forward_two_args (third argument dropped)
- G297:4 — partial — derived_step (step-info choice by type 3, step seam, type-2 advance + post seam, type reset)
- G297:5 — implemented — clamped_simulation_time (snap when |marker − time| < snap; −1 → time; else min)
- G297:6 — partial — run_command (clamped time → command id, gate + timer seams, content count cleared, returns 0)
- G297:7 — partial — simulate (non-zero type delegates to derived step; external-state → return 2 branch; advance + post seam)
- G297:8 — partial — forward_integrate (canon body has no return statement; seam result forwarded)
- G297:9 — partial — collect_linear_cast_init (early-out constant, hit count 0, storage reset, dispatcher transfers in order; cast call seam)
- G297:10 — partial — step_local (delta stored, memory gate → type 1 / return 1, else step seams → return 0)
- G297:11 — partial — gather_bounds (per-element inverted-bounds notify seam + 2-block copy in order; pair processing seams remain)
- G297:12 — partial — apply_gravity_step (copies + set-step seam, counter increments, per-element notify with early-exit)
- G297:13 — implemented — forward_with_collector ((a1, a2, a3, collector token, a4) in order)
