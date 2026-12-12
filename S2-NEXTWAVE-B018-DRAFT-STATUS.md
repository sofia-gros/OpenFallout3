# S2-NEXTWAVE-B018-DRAFT — STATUS: COMPLETE (draft committed, VM-only)

- Lane: S2-NEXTWAVE-B018-DRAFT (STEP 2 draft-first, bundle B018 = 80 rows / 16 files).
- Worktree: ~/workspace/openfallout3/vm-drafts/b018 (git clone --local from vm-drafts/BASE, branch `nextwave-b018-draft`, identity sofia-gros <sofiagros4@gmail.com>). No PC use. No push.
- Commit: **5d1aa8d** (parent = base da77641). Tree clean. Private target dir deleted after the run.
- Extraction: step2-scratch-nextwave-b018/{extract_rows.py,rows.json,traces.txt}. The 80 queue rows are exactly the typefamily.tsv bundle=B018 set (ledger:line), each VA-verified against its ledger row during extraction.
- GEN-CLEAR check: typefamily.tsv carries NO GEN-CLEAR marking for B018 (families present: HAND, ACC-LOADRET held, SET-ARGSTORE held, FWD-CALL1). Nothing excluded on that ground.
- Placement: 14 new modules in crates/fo3_gamebryo_core/src/ (b018_havok_body, b018_shader, b018_extra_data, b018_form_load_a/b/c, b018_weapon_load, b018_types_a, b018_anim, b018_havok_solver, b018_havok_solver2, b018_misc_ui, b018_small, b018_gpu) + lib.rs registration. All files ≤400 lines. Japanese doc comments; NO decompiler identifiers in port code or comments.
- Tests: `cargo test -p fo3_gamebryo_core --lib` (flock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch): full run 1070 passed / 1 failed, the 1 failure was a wrong expectation in my own new weapon-fixup test (trace re-checked: sequential adds, not nested) — test corrected, scoped re-run `cargo test --lib b018`: **58 passed / 0 failed** (all new B018 tests; baseline 1013, total 1071). Warnings in touched files: **0** (cargo check --all-targets; remaining warnings are pre-existing in other files).
- Mode: DRAFT-MAXIMIZATION — no RA call, no PASS self-certification anywhere below.

## Result totals (80 queue rows)
- Implemented: **55**
- Partial (core computation landed, named remainder as explicit seam): **18**
- Holds: **7** (6 prep-designated HELD + 1 trace-unresolvable)

## Per-row table

### bhkrigidbody_h_unit.cpp (b018_havok_body)
- G004:8 — implemented — RigidBodyWrapper::set_position (guard seam → body set → guard seam, only when body exists)
- G004:9 — implemented — set_rotation (same guard pattern)
- G004:10 — implemented — set_position_and_rotation (single guard seam → combined set)
- G004:11 — implemented — save_rigid_body_list (data post-process only when data && mode != 1; count walk, link-id walk, tail value, in trace order)
- G004:12 — implemented — get_or_create_rigid_body_info (context-16 guard events, aligned alloc seam, init seam when body exists, was_created 1/0)

### bsshadernolighting.cpp (b018_shader)
- G007:234 — implemented — TechniqueShader::set_pass (full 30-case table incl. 0x52–0x57 → no target, 0x2dc–0x2ef group)
- G007:235 — implemented — copy_entries_to_global_buffer (count>0 → count<<4 bytes, count stored)
- G007:236 — implemented — update_material_color (opacity clamp 1.0, pointed/inline color, optional scale, reference-color replacement)
- G007:237 — implemented — update_fog (only pass 0x2d8..=0x2ef; position4 / plane4 construction)
- G007:248 — partial — prepare_shader_pass: branch/order core landed (skin transform choice, pass 82–87 copy gate, falloff rule for pass 86–87, vertex/pixel map gates, alpha blend flags, aux gates, wireframe gate); renderer callees are named event seams

### f3blk_00400000_o2_2.cpp (b018_extra_data / b018_form_load_a)
- G011:3 — implemented — RefHoldingObject::new (base kind 10, a, ref, 0)
- G011:4 — implemented — is_simple_object_kind (None→true; 16 listed kinds→false)
- G011:5 — implemented — set_charge_value (type 0x28: update existing or add new)
- G011:8 — implemented — set_region_list (type 4: remove-on-none, add-on-missing, delete-old-on-change)
- G011:9 — implemented — set_occlusion_plane (type 0x71: reserved-or-create, remove-on-none)

### f3blk_00440000_od.cpp (b018_form_load_a / b018_form_load_c)
- G011:30 — partial — load_destructible: old-format header (size!=8 → warn+reset, swapped health, stages alloc) and new-format stage transfer + subchunk loop landed; stage-model callees are event seams; disk-stage byte layout modelled from the trace's field list (RA to confirm offsets)
- G011:32 — implemented — write_id_list (field05==0 → nothing; two id writes, third seam write, per-item key array with 0 for missing)
- G011:39 — implemented — load_form_common_data (chunk read, min-copy, then uses/value/health/weight/quality/damage in order with endian swaps, attributes seam always called, clip rounds last)
- G011:42 — implemented — load_model_chunk (name/value/texture chunk kinds)
- G011:43 — implemented — build_file_entry_list (count with optional big-endian swap, per-slot count byte + count*0x18 stride, owner item walk)

### f3blk_004a0000_o2_2.cpp (b018_form_load_b)
- G012:303 — partial — select_scale_value: selector dispatch 0..=4 → table, else default landed; the five global values themselves are seam inputs (trace gives addresses, not values; the 0.25 scale note belongs to the selector callee)
- G012:304 — implemented — load_form_record (type 0x24 gate; EDID/DATA(+swap)/OBND/MODL loop)
- G012:305 — partial — load_tree_record: type 37 gate, tag loop and SNAM seed logic (size%4 gate, endian swap, positive-only) landed; data/billboard sub-loaders are seams
- G012:307 — implemented — register_entry_once (create → configure(0x1e,true) → set name → register, only when missing)

### f3blk_00500000_od.cpp (b018_weapon_load / b018_form_load_b)
- G012:306 — partial — load_weapon: type 0x28 gate, init/reset, the full enumerated tag dispatch (model paths, ~25 form-ref tags, enum clamp >3→1, short field, DATA fixup with version branches, critical, destructible/icon/texture seams) and post-loop shots/kind fixups landed; sub-loaders are event seams, data-block field offsets modelled (RA to confirm)
- G012:332 — partial — load_camera_path: type gate, root-removal pre-step, tag loop (EDID/OBND/DATA/CIDA/SNAM shot push/ANAM parents with endian swap + register seam) landed; condition/bounds callees are seams
- G012:335 — implemented — load_owner_list_record (MANL id push, OBND vtable seam, EDID vtable seam)
- G012:336 — implemented — load_owner_icon_record (type 5 gate; ICON/OBND/EDID)
- G012:337 — implemented — load_music_record (FNAM/OBND/EDID tag loop)

### f3blk_00500000_od.cpp (cont.) / f3blk_006a0000_o2_2.cpp (b018_form_load_b / b018_types_a)
- G012:343 — implemented — load_matrix_record (type 6 gate → 0; tag loop EDID/OBND/MANF byte/FLTV entry; returns 1)
- G017:304 — implemented — BoundItemEffect::new (base args, field 0, 20-field zero block, float 0.0, 5 zero bytes)
- G017:305 — implemented — RefCounted::dec_ref / destroy_ref_pointer (decrement, delete seam at 0; empty dtor chain has no body to land)
- G017:308 — partial — FixedString ctor/dtor (table-add seam, empty-token skip, refcount decrement seam) and init_name_owner (holder → attach "MagicAreaDisplay" → manager release seam) landed; the trace's remaining vtable type declarations have no bodies (seam/none)
- G017:309 — partial — heap_new/heap_delete seams and construct_form_driven (clock value, zero fields, child/position/rotation seams, form-data conditional setters) landed; the bulk of the trace is type declarations without bodies
- G017:310 — implemented — construct_owner (init seam, table set, value = valid ? source value : -1) + entry_valid (flags bit1)

### f3blk_008e0000_o2_2.cpp (b018_anim)
- G024:17 — partial — compute_effect_output: all arithmetic landed in trace order (angle difference → cos, origin formulas, displacement <0.5 zeroing, normalized light vector); scene-graph lookups are resolved-value inputs (seams)
- G024:30 — partial — apply_pose_controller: force-mode save/restore, init gate, input/no-input branches, mode 3/2/1 dispatch landed; processors are event seams
- G024:123 — partial — choose_blend_mode (heir/vel gain table incl. early-exit -1) and blend_position (f32 x/w, f64 y/z products) landed; the mode-0 body callees are seams
- G024:209 — implemented — hold_target (create/set held, refcount decrement → release at 0, use source, flags & 0x1f from chain)
- G024:228 — partial — decide_teleport: thresholds landed (pos diff² > 0.001² or |dot−1| > 1e-6; zero-velocity early return; timestep 0 return; velocity² > max² → teleport); velocity/angular setters are event seams

### f3blk_00940000_od.cpp (b018_havok_solver)
- G027:243 — partial — build_registration_array: init seam → push order (global value, struct-register value, two struct-derived values) landed; value production is seam-supplied
- G027:325 — implemented — quaternion_set_rotation_damped (damped dot, c<=0/flip gate, identity gate, cross rescale gain*0.5/cosT2, normalize)
- G027:335 — implemented — compose_pose_model (parent -1 → world, else composed parent; setMul per index in order)
- G027:371 — implemented — quaternion_set_rotation (1e-5 identity gate, flip gate, half-angle, near-−1 sin-approximation rescale branch)
- G027:381 — partial — build_skeleton: parent linear search, name resolution with warning seam, lock = (i != 0), skeleton name = first bone — landed; pose inverse-compose is an event seam

### f3blk_00a00000_od.cpp (b018_havok_solver2)
- G030:426 — implemented — integrate_velocity_step (isLast = step >= num_steps−1, finished flag, sum factor = inv_num_steps * factor0, returns 1)
- G030:427 — partial — build_powered_chain_info: info assembly from chain tokens, angular RHS += motor_velocity * integrate_positions (constraints×3), calculate-velocities seam, motor-state handling (disabled → 0, broken/other → overwrite seam), enable/disable scan loops and reverse impulse application as event seams
- G030:428 — implemented — step_jacobian_initial (temp integrate=0.0, step=0, drive seam)
- G030:429 — implemented — step_jacobian_flying (create-if-missing gate → 0 on failure, integrate = microstep==0 ? 1.0 : 0.0, returns 1)
- G030:430 — partial — collapse_transform_shape_precheck: transform extraction by kind, sphere rotation reset, identity-approx → replacement + counter, shared-behaviour allow decision landed; list-shape propagation onward is a seam

### f3blk_00bc0000_o2_2.cpp (b018_misc_ui)
- G033:343 — implemented — LayoutState::new (0 sizes, both buffers init, text→own buffer, dimensions token, zeros)
- G033:345 — implemented — reset_display_object (1.0 / 1500.0 / 50.0 / f32::MAX / 0x100 and 26 zero assignments in trace order)
- G033:346 — implemented — set_volume (store value, update seam with aux)
- G033:347 — partial — close_audio_file: trace is only the closing fragment (no-file → warning + return 0x104); success path is a seam
- G033:348 — implemented — TableHolder::default (zeroed table, dirty=false, count=0, init fields 0)

### f3twins/f038_0.cpp — HELD (prep-designated)
- G040:319, 321, 322, 323, 324 — HOLD — family ACC-LOADRET, held=HELD in typefamily census (single-byte global load/return rows). Not drafted per the bundle rule for held rows.

### f3twins/small_11060551_24.cpp (b018_small)
- G041:3 — implemented — destroy_with_counter (vtable seam, counter -= 1)
- G041:8 — implemented — forward_with_flag (forward (a, b, 1))
- G041:9 — implemented — TripleZero::new (c, a, b = 0)
- G041:12 — implemented — alloc_triple (alloc 12; on success element [2] = 0; else None)
- G041:15 — implemented — string_ref_offset (Some(r) → r−4, None → 0)

### f3twins/small_11060552_50.cpp (b018_small)
- G041:404 — implemented — clear_global_floats (24 f32 globals → 0.0; count verified from trace)
- G041:410 — implemented — clear_vec_array_164 (indices 163 down to 0, all components 0)
- G041:411 — implemented — clear_quad_array_63 (indices 62 down to 0)
- G041:412 — HOLD — family SET-ARGSTORE, held=HELD (prep-designated). Not drafted.
- G041:413 — implemented — clear_quad_array_16 (indices 15 down to 0)

### f3twins/small_11060551_02.cpp (b018_small, FWD-CALL1)
- G041:422 — implemented — import_forward_a (global token → import seam A)
- G041:424 — implemented — import_forward_a (second token)
- G041:434 — implemented — import_forward_b (global token → import seam B)
- G041:435 — implemented — import_forward_b (second token)
- G041:436 — implemented — import_forward_b (third token)

### (ghidra-only) (b018_gpu)
- H001:14 — partial — register_menu_items: per-item alloc(0x10) → fields [1]=name [2]=handler [3]=kind → register seam landed; the item list itself (names/handlers in the binary) is a seam input — the trace's first items are a long repetitive registration sequence
- H001:16 — implemented — gpu_vendor_third (first-2-chars | 0x2020 == "ig" gate; instructions >0x60 → level 5 + aux 5, >0xff → flag_296; else aux 5 / level stays 3; non-match → aux 2, level 2)
- H001:42 — HOLD — trace is a ~95k-char raw decompiled body with unresolved locals and no resolved structure; drafting it would require inventing behaviour, so it is held with reason rather than stubbed
- H001:46 — implemented — detect_gpu_generation (version high-byte gates, low-version path, ati/nv vendor branches with instruction thresholds 0x60/0xff, fallthrough to vendor_third, shared epilogue entries)
- H001:47 — implemented — gpu_epilogue (entry variants; level<2 → flags &= ~0x10; use-shader byte && level!=0 → level=1; triple-condition → enabled + byte copy, else disabled + byte copy)

## Notes for verification lanes
- All external callees are events or injected closures; verify event order and field mutations row by row against step2-scratch-nextwave-b018/traces.txt.
- Seamed global constants (shader pass table values, scale-value globals, GPU float constant) are inputs, not invented values; RA should supply the binary values.
- load_destructible / load_weapon data-block field offsets are modelled from the traces' field lists and flagged partial for that reason.
- No ledger edits, no STEP2-STATUS edits, no flips (draft lane).
