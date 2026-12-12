# S2-NEXTWAVE-B010-DRAFT — STATUS: COMPLETE (draft committed, VM-only)

- Lane: S2-NEXTWAVE-B010-DRAFT (STEP 2 draft-first, bundle B010 = 78 rows / 26 files).
- Worktree: ~/workspace/openfallout3/step2-scratch-nextwave-b010/work
  (git clone --local from vm-drafts/BASE, branch `nextwave-b010-draft`,
  identity sofia-gros <sofiagros4@gmail.com>). No PC use. BASE has no GitHub
  origin (remote is the local BASE path), so no re-point was possible; noted here.
- Commits: abe408c (main draft) + 46c071a (test-import fix). Parent = base da77641. Tree clean.
- Row extraction: step2-scratch-nextwave-b010/rows.json + traces.txt
  (79 work rows in the 26 B010 files = 78 queue rows + 1 DATALAYOUT-excluded
  data row ledger-G028:171, skipped per SPEC).
- Placement: 12 new modules in crates/fo3_gamebryo_core/src/ (b010_ui_tiles,
  b010_shader_a/b, b010_geometry_a/b/c, b010_record_a/b, b010_actor_a/b,
  b010_staging_a/b) + lib.rs registration. All files ≤400 lines.
  Japanese doc comments; NO decompiler identifiers in port code.
- Tests: `cargo test -p fo3_gamebryo_core --lib` (flock, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR in scratch): **1041 passed / 0 failed**, of which
  **28 are new B010 tests** (baseline 1013). Expected values are independent
  literals from the traces. Warnings in touched files: **0**.
- Environment note: the shared VM disk quota was repeatedly exhausted by
  parallel lanes during this run (EDQUOT on cargo writes); builds were
  retried until quota freed. No impact on the result.

## Result totals (78 queue rows)
- Implemented: **57**
- Partial (core computation done, named remainder as explicit seam): **8**
- Named holds: **12**

## Per-file results (canon file — ledger refs — outcome)
Implemented rows:
- tile3d.cpp — G006:4 — init_tile_3d (property sets 0xff5/0xfb2/0xfb3/0xfb4/0xfa9=255, 0xfa3=1, type 3, timer)
- boltshader.cpp — G007:10 — scan_bolt_owner (kind 0xe match, shared counter release); G007:13 — build_bolt_shape + bolt_segment_count ((level<2?0:0xa0)+0x4b); G007:14 — attach_bolt_property
- bsdistanttreeshader.cpp — G007:23 — distant_tree_select_program (0x236/0x237); G007:26 — distant_tree_lighting (fog 500000 default branch, mode-15 branch, negated light dir); G007:29 — copy_particles_from_source (fill (0,0,-100000,0), max 114/40)
- bsshaderbloodsplatterproperty.cpp — G007:150 — blood_splatter_acquire (key (a4<<8)|a2, +0x2f0, 100-record cap); G007:151 — for_each_child; G007:152 — set_value_recursive (request 0x16)
- bsshaderproperty.cpp — G007:293 — ShaderAlpha::set_alpha (1.0-boundary work reset); G007:296 — forward_and_apply_depth (0x4000000 → 1.0); G007:308 — select_pass_list (arg4=7 none, 0xf special 0x237/light 0, normal 0x236/light 0xa, pass=(arg4<<8)|arg2)
- tallgrassgroup.cpp — G008:403 — reset_grass_group (-10.0 component, shared counter); G008:405 — destroy_grass_group (insert chain, frees)
- f3blk_004e0000_od.cpp — G012:324 — find_nearest_entry (kind 0x27 gate, nearest by sqrt distance, angle/1000+self angle, fallback); G012:329 — load_generic_record; G012:330 — load_reference_record (all chunk offsets/swaps incl. DATA 0xc + 0xff fill)
- f3blk_00540000_o2_4.cpp — G012:359 — load_model_record (type 9); G012:362 — load_target_record (type 0xb); G012:364 — load_iterator_record (type 10)
- f3blk_00580000_o2_2.cpp — G012:384/385 — KeyframeSet::new_typed / copy_from; G012:386 — facegen_keyframe_code (1,2→0; 3→1; 5→2; 4→3; 6→4; 7→13; else -1)
- f3blk_005e0000_o2_2.cpp — G014:160/174 — pool_add / pool_add_with_link; G014:283 — falloff_value (kinds 0/2 point, 1 segment projection)
- f3blk_00640000_o2_2.cpp — G015:23 — update_typewriter (13 entries, +1000/+500 timers, per-char delays); G015:49 — ReferenceHolder::set_target
- f3blk_00760000_o2_2.cpp — G020:57 — apply_facing_angle (states 4/5/9/10 gate, [-pi,pi) wrap with 6.2831854820251465)
- f3blk_007a0000_o2_2.cpp — G020:402 — OwnedReference::destroy; G020:403 — IndexedReference::new; G020:404 — actor_height_factor (0.1 / 0.9 / 0.75 / 0.5 / 0.25 table)
- f3blk_007a0000_od.cpp — G020:400 — sort_entries_by_centroid_distance (selection sort, entries+distances swapped together)
- f3blk_007c0000_o2_2.cpp — G021:103 — projectile_factors (partial-field model: ratio/base, divisor, spread add, 0x80000 flag); G021:141 — scan_broadphase_layers (layers 0x17/0x18, register 0x80/0x100); G021:288 — EmptyLifecycle (empty dtor)
- f3blk_00800000_o2.cpp — G022:328 — clip_point_to_box_axis; G022:329 — segment_obb_sqr_distance (reflect, 7-way branch, [lower,1] gate, endpoint re-eval; face/edge/point helpers as seams)
- f3blk_008a0000_o2.cpp — G023:195 — apply_transform_to_selected (RTTI chain); G023:206 — cast_and_forward; G023:420 — allocate_via_pool (operator new forwards to pool allocator)
- f3blk_00900000_od.cpp — G025:2 — object_bounds (shape query 0.001; no-shape writes nothing — trace's fallback is unreachable after RET); G025:254 — box_shape_corner_spheres (8 sign combos, w=radius)
- f3blk_00920000_od_2.cpp — G026:385 — body_reference_point; G026:386 — copy_animation_state (startState→startStateId, mode 3/1 rules, transitions copy); G026:387 — copy_wrapper_fields (keys 1..4)
- f3blk_00960000_o2_2.cpp — G028:167 — swept_transform_update (matrix×offset, w = input w + seam addend, save/restore w); G028:169 — collect_shape_aabbs (key walk to 0xffffffff, invalid→invalidate, min/max + expanded, convert/compress seams)
- f3blk_00b40000_o2.cpp — G033:155 — bolt_midpoint_step (dir.y<0 → zero vector seam, +1, jitter rand/32767, pull-back); G033:159 — particle_bounds (limit 5000000000, z > -2147483648 gate); G033:225 — particle_bounds_worker
- f3blk_00ba0000_o2_2.cpp — G033:330 — transform_point_by_matrix; G033:336 — stitch_strip_group (parity +2/+3, normal 2(n-1), count=total-2); G033:340 — parse_lod_parameters (tokens 0x232f..0x2336, transition 0→0.1, end 0x232e, unknown = error)
- f3blk_00bc0000_od.cpp — G033:341 — sample_random_table (sign flip >0.5, rejection loop); G033:342 — clear_archive_entry_flag (flags & 0x80000000, first match true); G033:344 — register_sound (update-or-insert under lock events, debug filename default "NotTESSound")

Partial (8):
- f3blk_00560000_od.cpp — G012:368 — save_race_record: full event sequence
  (tags/order/loops) implemented; per-part writer bodies are seams.
  G012:369 — load_race_record: chunk dispatch + state (sex/face/new flags,
  size gates) implemented; per-chunk reader bodies (relation struct, facegen
  coefficient fill, model/icon routing) are seams.
  G012:371 — load_topic_record: dispatch implemented; quest-info reserve
  (+100, grow-by 10) and default-topic table scan are seams, and the
  post-loop placement of the default scan follows the trace's ENDIF layout
  approximately — RA to verify placement.
- f3blk_00640000_o2_2.cpp — G015:269 — map menu: mode cycle (28..=32 wrap) and
  scroll step implemented as helpers; the full gamepad/event handler over the
  unmodelled menu/input subsystem is a seam.
- f3blk_00660000_o2_2.cpp — G016:10 / G016:320 — list_move_delta +
  list_move_current (clamp [0,last], no-selection ends) implemented; the
  goto-structured hidden-item rescan over the tile list is a seam.
- f3blk_00760000_o2_2.cpp — G020:358 — target acquisition: span
  (range × 0.004999999888241291) and the 6-condition visibility predicate
  implemented; the actor loop, pick raycast and post-pick branches are seams.
- f3blk_00900000_od.cpp — G025:76 — world_init_values + deactivation_tiers
  (threshold/speed table, 9.81 fallback, tier distances) implemented; the
  object-graph construction (dispatcher, filters, simulation, islands) is a seam.

Named holds (12):
- tallgrassgroup.cpp — G008:404 — HOLD: grass-group construction is a multi-object
  scene-graph assembly pipeline (style objects, geometry, grid buffer, node
  hierarchy) over the unmodelled scene-graph runtime; only its flag arithmetic
  (bits 4 / 0x2000 with m38 resets) is trace-local, which is not enough to draft
  the row honestly.
- tile3d.cpp — G006:7 — HOLD: markerless trace is a self-referential
  function-pointer declaration with garbled statement order; no trustworthy body.
- tile3d.cpp — G006:8 — HOLD: trace contains only a padding struct declaration; no body.
- f3blk_00660000_o2_2.cpp — G016:216 — HOLD: sleep-menu creation formats captions
  from binary string tables whose contents are not in the trace.
- f3blk_006a0000_od.cpp — G017:306 / G017:307 / G017:311 — HOLD (3 rows): traces
  are file-scope type/vtable declarations only; no function body to draft.
- f3blk_00760000_o2_2.cpp — G020:117 — HOLD: scene construction/update pipeline
  over dozens of unmodelled scene-graph callees and the global player singleton.
- f3blk_007a0000_od.cpp — G020:405 — HOLD: explosion spawn pipeline over
  unmodelled physics/animation subsystems (body/action/sequence construction).
- f3blk_007a0000_od.cpp — G020:406 — HOLD: projectile collision processing over
  unmodelled world/physics; trace nesting is ambiguous in the hit loop.
- f3blk_00800000_o2.cpp — G022:326 — HOLD: volume creation passes contents of
  binary global vectors (extent/default arguments) that are not in the trace.
- f3blk_00960000_o2_2.cpp — G028:168 — HOLD: kind-name function returns contents
  of binary string tables; trace gives only table addresses.

## Notes for verification lanes
- All external callees are events or injected closures; verify event order and
  field mutations row by row against the traces in
  step2-scratch-nextwave-b010/traces.txt.
- Chunk codes are little-endian ASCII (e.g. "DATA" = 0x41544144).
- No ledger edits, no STEP2-STATUS edits, no flips (draft lane).
