# S2-NEXTWAVE-B001-DRAFT — STATUS: COMPLETE (draft committed, VM-only)

- Lane: S2-NEXTWAVE-B001-DRAFT (STEP 2 draft-first, bundle B001 = 80 rows / 80 files).
- Worktree: ~/workspace/openfallout3/step2-scratch-nextwave-b001/work
  (git clone --local from vm-drafts/BASE, branch `nextwave-b001-draft`,
  identity sofia-gros <sofiagros4@gmail.com>). No PC use (owner gaming ban).
- Commits: 93129f2 (part 1) + 35a3f54 (part 2) + e198acd (line-limit trim).
  Parent = base da77641. Tree clean.
- Row extraction: step2-scratch-nextwave-b001/rows.json + traces.txt
  (ledger work rows in the 80 B001 files minus prep-lane exclusion sets =
  exactly 80 queue rows; the 3 extra data rows in those files are DATALAYOUT
  exclusions: G003:4, G003:5, G008:410).
- Placement: 10 new modules in crates/fo3_gamebryo_core/src/ (b001_core_rows,
  b001_shader_rows, b001_image_space_rows, b001_pipboy_rows, b001_shader_init,
  b001_staging_tables, b001_staging_logic, b001_staging_logic2,
  b001_staging_nav, b001_serializer) + lib.rs registration lines.
  All files ≤400 lines (repo house rule). Japanese doc comments throughout;
  NO decompiler identifiers (FUN_/DAT_/Cls_/f3m_) in port code — canon
  identifiers appear only in this STATUS.
- Tests: `cargo test -p fo3_gamebryo_core --lib` (flock, CARGO_BUILD_JOBS=2,
  private CARGO_TARGET_DIR in scratch): **1077 passed / 0 failed**, of which
  **64 are new B001 tests** (baseline 1013). Expected values are independent
  literals from the traces (tag bytes, codes, counts), never computed from
  the implementation. Warnings in touched files: **0** (pre-existing warnings
  in fo3_esm / geometry.rs untouched).

## Result totals (80 rows)
- Implemented (trace-faithful over modelled fields, external callees as
  declared event seams): **68**
- Partially implemented (core computation done, named remainder held): **4**
- Named holds: **8**

## Per-file results (canon file — ledger ref — outcome)
Implemented (68):
- effectsetting_o2_variant.cpp — G001:8 — CollisionEffectSetting (inv radius sq, INFINITY fields)
- bsaudio.cpp — G002:2 — AudioUpdateStand::update (TLS guard, receiver byte (value>>16), restore)
- bsaudiomanager.cpp — G002:3 — AudioManagerElement (base gets literal 0, mode 3)
- bssimplelist_o2_variant.cpp — G003:2 — find_node_by_rtti (node×RTTI-chain walk)
- memorymanager.cpp — G003:3 — ElementManager::remove_at (refcount, destroy at 0, swap-remove)
- shader_o2_variant.cpp (bsmenu) — G006:2 — log_message (sink/output presence rules)
- texture.cpp (bsmenu) — G006:3 — create_wrapper_from_geometry (arg order incl. root slot)
- tile_o2_variant.cpp — G006:5 — GeometryArrays::set_arrays (release order, bound, bit merge 0xffe)
- boltshaderproperty.cpp — G007:17 — RingAccumulator::add_value
- bscubemapcamera.cpp — G007:18 — update_cube_camera + face mask bits + rotation angles (scene/water = seams)
- bsfadenodeculler.cpp — G007:55 — fade_node_cull (dot order ny*vz+nx*vy+nz*vw, flags 0x1000/0x100000)
- bsorderednode.cpp — G007:65 — update_culling_bound (static/dynamic, then continue+dispatch)
- bsshader.cpp — G007:81 — shader_add_passes (0x22f/0x61/0x63/0x62, lighting 10/1/4/0)
- bsshaderdata.cpp — G007:155 — add_properties (bits 1/2/4 in order)
- bsshadernolightingproperty_o2_variant.cpp — G007:251 — apply_no_lighting_value (kind 0x14, flag 0x40)
- bsshaderpplightingproperty_passes_1x.cpp — G007:286 — pp_lighting_add_pass (330–338 table, first=false always)
- bsshaderutil.cpp — G007:321 — set_alpha_on_node (root bound gate, fade index -1 rule, recursion)
- imagespaceeffectbloom.cpp — G007:382 — setup_bloom
- imagespaceeffectblur.cpp — G007:383 — setup_blur (incl. null param slot 1)
- imagespaceeffecthdr.cpp — G007:388 — setup_hdr (slot order 7,5,12,11,6,10,9,8,2,3,4; 64/256 copy branch)
- imagespaceeffectinterface.cpp — G007:389 — setup_scanline_distortion (2 constant blocks, texel×scale)
- imagespaceeffectmenubg.cpp — G007:392 — setup_menu_background (sepia branch)
- imagespaceeffectnoise.cpp — G007:394 — setup_noise
- imagespaceeffectrefraction.cpp — G007:402 — setup_refraction (effect slot 41)
- imagespaceeffecttv.cpp — G007:405 — setup_pipboy_passes_tv (load order reversed vs interface)
- imagespaceeffectvatsscan.cpp — G007:408 — setup_vats_scan
- imagespaceeffectvolumetricfog.cpp — G007:409 — setup_volumetric_fog
- imagespaceeffectwaterfft.cpp — G007:415 — setup_water_fft (1/w, 1/h reference vector)
- shadowscenenode_h_unit.cpp — G008:34 — set_fog_property_for_index (500000 defaults)
- particleshader.cpp — G008:280 — ParticleShaderCount (26 + level>=2 ? 52, cached)
- f3blk_00400000_o2_3.cpp — G011:6 — remove_all_default_extra (keep-kinds, presence bits)
- f3blk_00400000_od.cpp — G011:7 — save_extra_data_list serializer (all switch cases as write events, swap pairs)
- f3blk_00440000_o2_3.cpp — G011:31 — form_type_field_value
- f3blk_00440000_o2_7.cpp — G011:33 — object_data_offset
- f3blk_00440000_o2_9.cpp — G011:35 — form_filter_bit (uses the o2_3 inner value)
- f3blk_00440000_o2_8.cpp — G011:37 — destroy_by_type
- f3blk_00440000_o2_4.cpp — G011:41 — object_data_offset_b
- f3blk_00440000_o2_10.cpp — G011:44 — set_icon_or_name (leading-backslash strip loop)
- f3blk_004e0000_o2_3.cpp — G012:323 — reference_node_category
- f3blk_004e0000_o2_4.cpp — G012:325 — owner_check (child-cell/reference resolution; RTTI names from trace RESOLUTION)
- f3blk_00500000_o2_7.cpp — G012:334 — category_for_type
- f3blk_00500000_o2_5.cpp — G012:338 — set_string_by_selector (fields 0x0c/0x18/0x30/0x3c/0x48/0x24 order)
- f3blk_00500000_o2_6.cpp — G012:339 — condition_state_score (fallthrough +4/+3/+2/+1)
- f3blk_00500000_o2_4.cpp — G012:340 — condition_actor_state_score (separate entry, own table)
- f3blk_00500000_o2_3.cpp — G012:341 — condition_process_mode
- f3blk_00500000_o2_8.cpp — G012:346 — validate_token_stream (kinds 16/17 state machine)
- f3blk_00540000_o2_3.cpp — G012:361 — set_stat_by_selector
- f3blk_00540000_od_2.cpp — G012:365 — set_name_if_changed (case-insensitive)
- f3blk_00560000_o2_4.cpp — G012:370 — handle_tagged_message
- f3blk_00580000_o2_6.cpp — G012:383 — apply_mood (create/init/blocked, mood+5)
- f3blk_00580000_o2_5.cpp — G012:387 — dispatch_by_group (limits 14/16/15/0)
- f3blk_00580000_o2_4.cpp — G012:388 — scan_animation_weights (pairs 8/11, 9/10; 14–16 skip)
- f3blk_005a0000_o2_11.cpp — G012:391 — small_category_for_type
- f3blk_005a0000_o2_9.cpp — G012:393 — is_in_special_set
- f3blk_005a0000_o2_3.cpp — G012:394 — char_code_offset
- f3blk_005a0000_od.cpp — G012:396 — read_description_chunks ('Y' gate, ANAM empty-name rule)
- f3blk_005a0000_o2_5.cpp — G012:398 — codex_resolve_selection
- f3blk_005a0000_o2_6.cpp — G012:402 — state_in_range_set
- f3blk_005a0000_o2_10.cpp — G012:404 — weekday_condition
- f3blk_005a0000_o2_13.cpp — G012:407 — create_object_by_type
- f3blk_005a0000_o2_14.cpp — G012:410 — copy_package_location
- f3blk_005a0000_o2_15.cpp — G012:411 — select_context
- f3blk_00600000_o2_3.cpp — G014:357 — menu_transition (mode 0 → default + 1003)
- f3blk_00600000_o2_4.cpp — G014:358 — ui_sound_name (full switch, -1 = silent)
- f3blk_00620000_o2_8.cpp — G014:363 — nav_select_variant1
- f3blk_00620000_o2_6.cpp — G014:365 — nav_select_variant2
- f3blk_00620000_o2_7.cpp — G014:367 — nav_select_variant3
  (3 entries: bodies element-identical per traces — verified element by
  element; only the self-check seam and string keys differ — shared core +
  3 thin entries, NOT a naming-difference claim)
- f3blk_00660000_o2_3.cpp — G016:361 — menu_update (numbering skips flagged items)

Partial (4):
- bsshadermanager_nogf_variant.cpp — G007:230 — pixel generation implemented
  (cube_normal_face all 6 faces with per-face component order,
  DEFAULT_TEXTURE_FILLS, attenuation_shade). HELD remainder: texture
  registration sequence — texture names are string-address references whose
  contents are not in the trace.
- debugshader.cpp — G007:338 — slot layout/origin/frame-scale math implemented;
  the 16-slot draw loop over the render context is a seam (renderer model).
- geometrydecalshader.cpp — G007:369 — decal_color_for_kind + power_of_ten
  implemented; the two dispatch calls and manager field reads are seams.
- f3blk_005e0000_od.cpp — G014:266 — path_early_branch (all 5 early exits with
  InlineLength distance) + path_total_distance implemented; the A* search and
  funnel/string-pulling middle section is a seam (navmesh search model).

Named holds (8):
- f3blk_00460000_o2_3.cpp — G012:15 — HOLD: form-id-to-string returns contents
  of binary string tables; trace carries only table addresses, string
  contents not extracted.
- f3blk_004e0000_od_2.cpp — G012:320 — HOLD: physics-world creation constructs
  6+ unmodelled subsystem objects (world, listeners, solvers, runtime) with
  no existing models; singleton-branch-only return path.
- f3blk_00520000_od.cpp — G012:355 — HOLD: RemoveItem script function — deeply
  nested trace over the unmodelled actor/container inventory subsystem;
  several branch nestings are ambiguous in the ledger trace.
- f3blk_00540000_od.cpp — G012:357 — HOLD: ScriptRunner execute-line — ledger
  trace control-flow nesting is ambiguous (unbalanced ENDIF sequence) and it
  depends on the unmodelled script expression evaluator / block table.
- f3blk_00560000_o2_5.cpp — G012:372 — HOLD: returns contents of 5 binary data
  cells (one per type 1–5); values are not in the trace (addresses only).
- f3blk_00580000_o2_3.cpp — G012:382 — HOLD: HealRate selector returns 5 float
  table values stored in the binary; trace gives addresses only, values not
  extracted.
- f3blk_00580000_od.cpp — G012:389 — HOLD: SpeedTree leaf-geometry build is a
  multi-stage allocation pipeline over the unmodelled SpeedTree runtime
  geometry model.
- f3blk_005a0000_o2_7.cpp — G012:412 — HOLD: returns contents of 4 binary data
  cells (indices 1–4); values not in the trace (addresses only).

## Notes for verification lanes
- Model seams are explicit: every external callee is an event or an injected
  closure/parameter, never a fabricated body. Verification should check the
  event sequences and field mutations against the traces row by row.
- Serializer tag bytes were derived from the trace's hex tag constants
  (little-endian ASCII), e.g. 0x54434158 → "XCAT".
- No ledger edits, no STEP2-STATUS edits, no flips (draft lane).
