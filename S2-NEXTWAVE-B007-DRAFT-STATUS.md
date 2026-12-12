# S2-NEXTWAVE-B007-DRAFT — STATUS: COMPLETE (draft committed, VM-only)

- Lane: S2-NEXTWAVE-B007-DRAFT (STEP 2 draft-first, bundle B007 = 80 rows / 40 files).
- Worktree: ~/workspace/openfallout3/step2-scratch-nextwave-b007/work
  (git clone --local from vm-drafts/BASE, branch `nextwave-b007-draft`,
  identity sofia-gros <sofiagros4@gmail.com>). No PC use.
- Commit: 0c3b8a4 "B007 draft: first-pass implementations for bundle B007
  (67 rows drafted, 13 named holds)". Parent = base da77641. Tree clean.
  Note: BASE has no GitHub remote in its config; origin points at the BASE
  local path, matching the landed B001/B003 lanes.
- Row extraction: step2-scratch-nextwave-b007/rows.json + queue_rows.json +
  traces.txt — 91 work rows in the 40 files minus 11 prep-lane exclusions
  (3 DATALAYOUT data rows: G028:449, G046:14, S033:4751; 5 CMDVEC:
  G041:383/389/390/409/418; 1 INIT4: G041:437; 1 SMALLWAVES parked:
  G046:11; 1 APPEND drafted: G060:56) = exactly 80 queue rows.
- Placement: 5 new modules in crates/fo3_gamebryo_core/src/
  (nextwave_b007_a/b/c/d/e.rs) + nextwave_b007_tests.rs + lib.rs
  registration. All files ≤400 lines. Japanese doc comments; NO decompiler
  identifiers in port code — canon identifiers appear only in this STATUS.
- Tests: `cargo test -p fo3_gamebryo_core --lib` (flock, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR in scratch): **1031 passed / 0 failed**, of which
  **18 are new B007 tests** (baseline 1013). Expected values are independent
  literals from the traces. Warnings in touched files: **0** (14 warnings
  are pre-existing in unrelated files, e.g. stdcall_noops fn-pointer lints).
- Environment note: the openfallout3 tree hit a disk quota mid-lane
  (177G tree; parallel lanes' target dirs). Cargo fingerprint writes failed
  twice with "Disk quota exceeded"; clearing my own target's incremental
  cache freed enough and the final runs completed. No other lane's files
  were touched.

## Result totals (80 rows)
- Implemented (trace-faithful over modelled fields, external callees as
  declared seams): **65**
- Partially implemented (core computation done, named remainder held): **2**
- Named holds: **13**
(Total 65 + 2 + 13 = 80.)

## Per-file results (canon file — ledger refs — outcome)
Implemented rows (65) by function:
- f3blk_006c0000_o2_3.cpp — G017:313 — renumber_form (type switch 58..64/73,
  4/17/18/42/43/57/66/67, default log+assign; type-name bound 0x67)
- f3blk_006e0000_o2_2.cpp — G017:325 — mode_category (0,1,11→3; 5,6,7→1;
  8,9,10→2; no-data→7)
- f3blk_00720000_o2_3.cpp — G018:192 — check_reach (kind 0/3 record fallback,
  kind 1/2 query argument order); G018:193 — transition_allowed
  (state+1 switch, 0xa7/0xb2, 0xff kind, current/connection checks)
- f3blk_00740000_o2_2.cpp — G019:73 — item_allowed (table value 0x35);
  G019:215 — entry_accepts (flag 0x40, type 42 aux override, action/moving)
- f3blk_00740000_o2_3.cpp — G019:99 — scale_value (default 128.0; code 47
  computes and discards, exactly as the trace's unused assignment)
- f3blk_00900000_o2_2.cpp — G025:160 — min2; G025:207 — array_add
  (grow(index+grow) then place)
- f3blk_009c0000_od_2.cpp — G029:241 — capsule_capsule_pair (monitor
  begin/end events, radius-sum square test); G029:319 —
  heightfield_collide_spheres (reverse loop, res-1 skip, projection branch)
- f3blk_00a20000_o2_2.cpp — G031:63 — layout_class_set (iterator walk);
  G031:102 — convex_face_test (index tables as parameters; sentinel
  overwrite by s sign; first positive distance or -1)
- f3blk_00a40000_od_2.cpp — G031:145 — separating_velocity (negated linear
  term, A arm added, B arm subtracted, dot3 with normal); G031:350 —
  build_hull_planes (13 literal directions, support + plane pairs)
- f3blk_00a60000_od_2.cpp — G032:90 — append_aabb_planes (6 planes, order
  and signs as traced)
- f3blk_00b20000_o2.cpp — G033:121 — build_and_dispatch (node fields,
  flags init, update, dispatch); G033:140 — register_tint_names
  (base, fixed, RGBA channels, optional source-file handle)
- f3blk_00c60000_o2.cpp — G033:450 — clear_flag_bit0; G033:451 —
  clear_flag_bit1
- small_11060551_18.cpp — G041:359 — init_pointer_table pattern A;
  G041:361 — init_pointer_table pattern B (same 1+3 copy shape, separate
  ledger rows, both drafted)
- small_11060551_19.cpp — G041:394 — zero_float_block_a (32 floats);
  G041:395 — zero_float_block_b (32 floats)
- small_11060552_39.cpp — G041:345 — store_reciprocal (1.0f / divisor)
- small_11060552_51.cpp — G041:427 — forward_registered_call
- small_11060602_13.cpp — G042:308 — SelectorRecord::new (writes 0x13);
  G042:309 — dispatch_selector (full case table incl. no-op group)
- small_11060712_01.cpp — G042:123 — count_collision_objects (flags & 2);
  G042:131 — quaternion_angle (fabs, clamped acos, ×2)
- small_11060712_06.cpp — G042:30 — resolve_reference_list (head-part
  list); G042:32 — resolve_reference_list + resolve_single_reference ×3
  (note quests + sound/topic/speaker)
- small_11060714_00.cpp — G042:51 — forward_field_at_8; G042:159 —
  dispatch_shape (flags & 0x20)
- creature_o2_variant.cpp — G043:19 — dispatch_with_count_context
  (context flags 5, callback gate); G043:38 — forward_with_local
- middlehighprocess.cpp — G043:9 — stop_actor_moving (null check)
- processlists.cpp — G043:16 — set_world_active (decrement-to-zero
  release order, flush vs clear); G043:71 — forward_to_task_queue
- interface.cpp — G046:5 — set_event_pending; G046:6 — write_state_buffer
  (write order/sizes, state-0x1c or 4, size fixed 4)
- interface_o2_variant.cpp — G046:9 — build_asset_path_and_forward;
  G046:10 — cleanup_global_pointers (exactly 4 slots)
- interfacemanager.cpp — G046:7 — construct_with_helpers (returns self);
  G046:17 — evaluate_noise (perm/gradient init with rand seam, shuffle,
  258 copy, quintic/combine seams)
- interfacemanager_o2_variant.cpp — G046:8 — forward_input_state
  (pass-through); G046:12 — set_render_state (full state switch,
  generic default with saved value)
- bipedanim_o2_variant.cpp — G051:72 — validate_texture_name (empty
  sentinel pointer identity); G051:140 — accumulate_geometry_value
  (properties 2/3, flag 0x20000000, recursion)
- tesproduceform.cpp — G051:7 — resolve_ingredient (owner predicate
  warning split); G051:159 — apply_to_range
- tesscriptcompiler.cpp — G051:46 — validate_script_name_tables
  (0x1238 / 0x1cc, literal messages); G051:165 — forward_three_args
- nianimationkey.cpp — G060:145 — update_slot_channels (save/recurse/
  restore, stride table) + count_keys_in_range
- niblendinterpolator_noehsc_variant.cpp — G060:94 — grow_blend_array
  (0 amount → false, minimum size 4)
- niboolinterpcontroller.cpp — G060:409 — create_bool_interpolator
  (0x18 alloc seam); G060:410 — create_blend_interpolator (0x34,
  arg duplicated as traced)
- niinterpolator.cpp — G061:416 — key_time_range (0.0, 0.0);
  G061:417 — create_anim_target
- nimultitargettransformcontroller_noehsc_variant.cpp — G061:107 —
  set_target_count (per-element refcount events, zeroed targets);
  G061:112 — rebuild_interpolators (element offsets 4 + i*0x30)
- nipoint3interpcontroller.cpp — G061:407 — construct_interpolator_shell;
  G061:438 — create_point_interpolator (slot value, 0x20 alloc seam)
- f3blk_00d80000_o2.cpp — S033:136 — init_descriptor_table_a (5 entries,
  IDs 13/14/16/18, categories 24/5/6/6, attributes 3 on ID 13);
  S033:187 — init_descriptor_table_b (6 entries, + ID 20 category 20).
  Entry names are opaque tokens (string contents are not in the traces).

Partial (2):
- nianimationkey.cpp — G060:144 — PARTIAL: count_keys_in_range and the
  composite-channel recursion shape are drafted; the tail (allocation
  callback table entry and output-buffer construction) is not in the
  trace (truncated at the callback lookup) — remainder held.
- niblendinterpolator_noehsc_variant.cpp — G060:93 — PARTIAL:
  BlendItem field model + grow drafted; the CopyMembers deep copy
  (per-item clone with refcount assignment) is modelled at field level
  only — the clone seam's internals are unmodelled.

Named holds (13):
- f3blk_006c0000_o2_3.cpp — G017:317 — HOLD: bound-object creation over
  the unmodelled form/reference subsystem (6+ callees, factory switch,
  ref-manager release); drafting would require inventing those bodies.
- f3blk_006e0000_o2_2.cpp — G017:328 — HOLD: 17.5 KB trace, truncated;
  state machine over unmodelled process/singleton types.
- f3blk_00740000_o2_3.cpp — G019:143 — HOLD: LowProcess package update;
  very long trace, truncated mid-body, over the unmodelled package/AI
  subsystem.
- f3blk_00780000_od.cpp — G020:390 — HOLD: player cell-transition;
  long trace over unmodelled cell/world singletons, truncated.
- f3blk_00780000_od.cpp — G020:394 — HOLD: disabled-reference list
  processing; long truncated trace over unmodelled reference types.
- f3blk_00980000_od_2.cpp — G028:447 — HOLD: multithreaded physics
  step; long truncated trace over the unmodelled Havok world
  (modern physics engine substitution area — RA to confirm boundary).
- f3blk_00980000_od_2.cpp — G028:448 — HOLD: island partitioning;
  long truncated trace, same subsystem.
- f3blk_00a40000_od_3.cpp — G031:150 — HOLD: GSK TOI iteration;
  9.7 KB trace truncated mid-loop over unmodelled GSK cache types.
- f3blk_00a40000_od_3.cpp — G031:151 — HOLD: GSK setup/process;
  truncated, same family.
- f3blk_00a60000_od_2.cpp — G032:202 — HOLD: constraint solver main
  loop; 20 KB trace truncated, SPU solver internals unmodelled.
- small_11060551_18.cpp — (none; both rows implemented)
- small_11060552_39.cpp — G041:344 — HOLD: CRT static-init family
  (global string object registration; B003 precedent).
- small_11060552_51.cpp — G041:425 — HOLD: CRT static-teardown family
  (interlocked decrement loop over the global table).
- middlehighprocess.cpp — G043:73 — HOLD: ledger trace is garbled
  (declaration fragments only, no trustworthy body).

## Notes for verification lanes (RA flags)
- Descriptor tables (S033 rows): name fields are opaque address tokens;
  RA should confirm the token representation when the string tables are
  extracted.
- Havok rows held (G028/G031/G032): several sit near the modernization
  boundary (physics internals); RA to confirm hold vs modern-layer
  classification.
- scale_value code 47: the trace's computed value is genuinely unused in
  the original; the draft preserves the computation and discards it.
- No ledger edits, no STEP2-STATUS edits, no flips (draft lane).
