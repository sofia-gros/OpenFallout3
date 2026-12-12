# S2-NEXTWAVE-B003-DRAFT — STATUS (final)

Lane: S2-NEXTWAVE-B003-DRAFT (VM only; PC banned — owner gaming)
Bundle B003: 80 files × 1 queue row (80 rows). Base: vm-drafts/BASE local clone.
Work clone: ~/workspace/openfallout3/step2-scratch-nextwave-b003/work, branch nextwave-b003-draft
Commit: 89a604d "B003 draft: first-pass implementations for bundle B003 single-row files"
Ledger extraction: step2-scratch-nextwave-b003/rows.txt (all 80 files have ≥1 work row;
some files carry extra work rows beyond the queue count — data rows are DATALAYOUT-excluded;
for multi-row files the queue row cannot be distinguished from queue.tsv alone, noted per file).

## Deliverable code
crates/fo3_gamebryo_core/src/nextwave_b003_{a,b,c,d,e}.rs + nextwave_b003_tests.rs,
registered in lib.rs. Each file ≤ 400 lines, Japanese doc comments (repo AGENTS.md rules).
Tests: cargo test -p fo3_gamebryo_core nextwave_b003 → 20 passed / 0 failed.
Warnings in touched files: 0 (crate has 5 pre-existing warnings in unrelated files).

## Totals
- Files fully drafted: 42
- Files partially drafted (1 of ≥2 ledger work rows): 4
- File drafted but flagged fully-held by SPEC §7: 1 (see caveat)
- Files held (named reasons): 33
- Queue rows: 80. Implemented rows ≥ 46 (42 full files + ≥1 row in each partial file).

## Per-file results
IMPL = drafted, HOLD = named hold, PART = partial.
- src/f3twins/small_11060551_26.cpp — IMPL allocate_eight_byte_elements (n*8 thunk)
- src/f3twins/small_11060551_27.cpp — IMPL allocate_four_byte_elements (n*4 thunk)
- src/f3twins/small_11060551_28.cpp — HOLD: self-recursive pointer chase; the recursive
  call passes the dereferenced int where a pointer is expected — element/termination
  semantics undecidable from the trace.
- src/f3twins/small_11060552_40.cpp — HOLD: CRT static-init — constructs a global object,
  rewrites its vtable pointer and registers an atexit handler; global owner unmodelled.
- src/f3twins/small_11060552_41.cpp — HOLD: same CRT static-init family.
- src/f3twins/small_11060552_43.cpp — HOLD: same CRT registration family (3-arg register call).
- src/f3twins/small_11060552_46.cpp — PART: zero_eleven_entry_table drafted (the
  11-entry × 4-float zeroing loop); the other 3 ledger rows are CRT registration calls — HOLD as above.
- src/f3twins/small_11060552_47.cpp — PART: zero_thirty_seven_floats drafted (37-float
  zeroing); the second row is a CRT registration call — HOLD as above.
- src/f3twins/small_11060602_02.cpp — HOLD: body dispatches through vtable slots of three
  global singletons; owners unidentified, several callees unmodelled.
- src/f3twins/small_11060602_03.cpp — IMPL ensure_child_created_a (lazy create; does NOT
  store back — the A/B difference is exactly that assignment, per both traces)
- src/f3twins/small_11060602_04.cpp — IMPL ensure_child_created_b (stores back before init)
- src/f3twins/small_11060602_07.cpp — PART: forward_adjusted_call drafted (this-0x10 base,
  producer call, returns a1); second row HOLD: node allocation + registration unmodelled.
- src/f3twins/small_11060602_14.cpp — IMPL dispatch_mode_switch (full case table)
- src/f3twins/small_11060603_00.cpp — HOLD: TLS monitor-stream timing internals
  (Havok monitor stream) unmodelled; body is three timed-command emissions around two calls.
- src/f3twins/small_11060712_04.cpp — HOLD: large form-resolution loop; trace truncated,
  dynamic_cast target types and warning subsystem unmodelled.
- src/f3twins/small_11060712_05.cpp — HOLD: same resolution-loop family; list-removal
  semantics depend on unmodelled list type.
- src/fallout/ai/combat/explosion_o2_nood_variant.cpp — HOLD: liquid-action physics step;
  long truncated trace over unmodelled Havok body/constraint types.
- src/fallout/ai/combat/missileprojectile_o2_variant.cpp — IMPL set_collision_enabled
- src/fallout/ai/combatcontroller.cpp — IMPL combat_controller_shell_active
- src/fallout/ai/creature.cpp — IMPL creature_setup_member
- src/fallout/ai/middlehighprocess_o2_variant.cpp — IMPL set_selection_state (packet opcode 0xd)
- src/fallout/ai/movement/detailedactorpathhandler_o2_variant.cpp — HOLD: returns pointers
  to eight string globals identified only by address in the trace; drafting the table
  would require inventing the string contents.
- src/fallout/ai/spectatorpackage.cpp — IMPL spectator_package_is_complete (0x8007000e path)
- src/fallout/interface/forenderedmenu_o2_variant.cpp — HOLD: constructor over spawned-sub
  object + refcounted reference types, both unmodelled. (Data row = DATALAYOUT exclusion.)
- src/fallout/interface/fovatseffectmanager.cpp — IMPL set_target_mask_for_selection
- src/fallout/interface/hotkeyswheel.cpp — IMPL hotkey_wheel_available (probe order 2,1,4,3)
- src/fallout/interface/menus/chargenmenu.cpp — IMPL chargen_register_skill
- src/fallout/interface/menus/computersmenu.cpp — IMPL explosion_query_sub_object
  (offset-0x90 member). (Data row = DATALAYOUT exclusion.)
- src/fallout/interface/menus/containermenu.cpp — HOLD: tile text/trait update chain over
  unmodelled tile string system (format "%s (%d)", trait ids 0xfa3/0xfb0/0xfc4).
- src/fallout/interface/menus/levelupmenu.cpp — HOLD: tile float-trait arithmetic over a
  global entry list; tile trait system unmodelled.
- src/fallout/magic/bhktelekinesislistener_o2_variant.cpp — HOLD: markerless body; the
  ledger trace for this VA is garbled/incomplete (no trustworthy full body).
  (Data row = DATALAYOUT exclusion.)
- src/fallout/misc/calendar.cpp — IMPL calendar_cleanup_and_sunday
- src/fallout/misc/saveload/bgssaveloadfile.cpp — IMPL save_load_forward
- src/fallout/misc/scenegraph.cpp — HOLD: vtable-pointer write plus a two-level camera
  field chain (camera+0x14 → +0x60); scene-graph/camera types unmodelled.
- src/fallout_shared/bgsdecalmanager.cpp — IMPL decal_manager_lookup
- src/fallout_shared/bgsragdoll_o2_variant.cpp — IMPL ragdoll_records_differ (full field order)
- src/fallout_shared/bsanimgroupsequence.cpp — HOLD: writes a vtable pointer and forwards
  (a, field3c, callee result) to a table function; owner/table types unmodelled.
- src/fallout_shared/distant terrain system/bgsdistanttreeblock_o2_nood_variant.cpp —
  CAVEAT: body drafted (distant_tree_block_field_at_0x80, returns field at +0x80), but
  SPEC §7 lists this file as fully-held (SHORT-family hold). Coordinator decision needed:
  keep the draft or revert to hold.
- src/fallout_shared/distant terrain system/bgsdistanttreeblock_o2_variant.cpp —
  IMPL distant_tree_cached_count (40 + 74 when level ≥ 2, cached)
- src/fallout_shared/extradatalist_o2_variant.cpp — HOLD: NiPointer list traversal with
  head-position iteration and AddBound on the unmodelled extra-data list type.
- src/fallout_shared/extradataobjects_o2_variant.cpp — IMPL first_non_null_entry
- src/fallout_shared/facegen/bsfacegenninode.cpp — HOLD: pool allocation plus a vtable
  copy function (slot 0x44) and field block copy; face-gen node type unmodelled.
  (Data row = DATALAYOUT exclusion.)
- src/fallout_shared/magic/effectitem.cpp — IMPL effect_item_is_hostile (byte cleared after read)
- src/fallout_shared/modelloader_o2_variant.cpp — IMPL assign_string_handle (interlocked inc/dec, empty-string sentinel)
- src/fallout_shared/pathfinding/navmesh_util.cpp — HOLD: vtable-pointer write + base
  table call (same unmodelled-owner family as bsanimgroupsequence).
- src/fallout_shared/pathfinding/navmeshobstaclemanager_o2_variant.cpp — HOLD:
  function-local static singleton whose construction allocates 148 bytes via unmodelled
  allocator/memset helpers. (Data row = DATALAYOUT exclusion.)
- src/fallout_shared/sky/sky.cpp — IMPL store_sky_entry
- src/fallout_shared/speedtree/bstreemodel_o2_nood_nogf_variant.cpp — HOLD: capsule
  descriptor/block construction; one scale constant is known only by address and the
  node/descriptor types are unmodelled.
- src/fallout_shared/tesimagespacemodifier.cpp — HOLD: form-ID remap + form lookup +
  warning emission over the unmodelled TESForm system.
- src/fallout_shared/tesland_iso_variant.cpp — IMPL set_specular_exponents (count==9 gate)
- src/fallout_shared/tesobjectweap_o2_variant.cpp — IMPL rotation_matrix_to_euler
- src/fallout_shared/tesscript_ctx_variant.cpp — HOLD: script chunk loader; trace is
  truncated mid-SCRO case and the chunk/file types are unmodelled.
- src/fallout_shared/tesscriptfunctions_o2_variant.cpp — IMPL construct_string_map_holder
- src/fallout_shared/tesscriptrunmanager.cpp — IMPL run_with_swapped_position
- src/fallout_shared/tesworldspace.cpp — HOLD: the two predicate callees gating the
  sentinel return are identified only by address; their exact semantics (finite/NaN
  class) are undecidable from the trace, and drafting the packing half alone would be
  a partial fake.
- src/gamebryo2.2/corelibs/nianimation/bsanimnotelistener.cpp — IMPL propagate_anim_note_values
- src/gamebryo2.2/corelibs/nianimation/bsmultitargettreadtransfcontroller_ehsc_noehsc_variant.cpp —
  HOLD: sized array allocation with per-entry interlocked refcount and node construction
  over unmodelled entry/node types.
- src/gamebryo2.2/corelibs/nianimation/bstreadtransfinterpolator_decl_variant_ehsc_noehsc_variant.cpp —
  IMPL copy_tread_transform_interpolator
- src/gamebryo2.2/corelibs/nianimation/bstreadtransfinterpolator_noehsc_variant.cpp —
  HOLD (divergent row): LoadBinary over an unmodelled stream type; per-entry name-string
  and transform LoadBinary callees unmodelled.
- src/gamebryo2.2/corelibs/nianimation/niblendaccumtransforminterpolator_decl_variant.cpp —
  HOLD: accumulation-data layout and base remove operation unmodelled.
- src/gamebryo2.2/corelibs/nianimation/niblendinterpolator_ehsc_noehsc_variant.cpp —
  IMPL new_blend_interpolator (constructor field initialisation)
- src/gamebryo2.2/corelibs/nianimation/niblendtransforminterpolator_decl_variant.cpp —
  IMPL update_single_interpolator
- src/gamebryo2.2/corelibs/nianimation/niboolinterpolator_noehsc_variant.cpp —
  IMPL create_copy_with_interpolator (copy-generation pattern)
- src/gamebryo2.2/corelibs/nianimation/nicolorkey.cpp — IMPL interpolate_color
- src/gamebryo2.2/corelibs/nianimation/nicontrollermanager.cpp — HOLD: temp blend
  sequence pool search/create; trace truncated, sequence-set types unmodelled.
- src/gamebryo2.2/corelibs/nianimation/nicontrollersequence_h_unit.cpp — IMPL assign_id_tag
- src/gamebryo2.2/corelibs/nianimation/nicontrollersequence_rtm_variant.cpp — HOLD:
  LinkObject; long trace truncated mid-body, stream/palette types unmodelled.
- src/gamebryo2.2/corelibs/nianimation/nieulerrotkey.cpp — IMPL set_euler_channel_values
- src/gamebryo2.2/corelibs/nianimation/nifloatinterpcontroller.cpp — PART:
  create_fade_node_from_value drafted (vtable slot 59); the string-array grow row is
  HOLD: global string interning table unmodelled.
- src/gamebryo2.2/corelibs/nianimation/nigeommorphercontroller_h_unit.cpp —
  IMPL clear_morph_interpolator_array
- src/gamebryo2.2/corelibs/nianimation/nigeommorphercontroller_noehsc_variant.cpp —
  HOLD (divergent row): versioned LoadBinary over unmodelled stream reader.
- src/gamebryo2.2/corelibs/nianimation/nigeommorphercontroller_od_variant_o2_nood_variant.cpp —
  HOLD: viewer string-list formatting; trace truncated mid-sprintf sequence.
- src/gamebryo2.2/corelibs/nianimation/nigeommorpherupdatetask_ehsc_noehsc_variant.cpp —
  IMPL allocate_morph_update_tasks
- src/gamebryo2.2/corelibs/nianimation/nimorphdata_noehsc_variant.cpp —
  HOLD (divergent row): LoadBinary with morph-key helper table (size/create/fill
  function pointers) unmodelled.
- src/gamebryo2.2/corelibs/nianimation/nipathinterpolator_noehsc_variant.cpp —
  IMPL create_copy_with_interpolator (same pattern as niboolinterpolator; both traces
  are element-identical, verified against both ledger rows)
- src/gamebryo2.2/corelibs/nianimation/niquattransform_h_unit.cpp — IMPL quat_transform_is_invalid
- src/gamebryo2.2/corelibs/nianimation/nitextkey.cpp — HOLD: stream read + object-link
  write over the unmodelled FNV stream type (two-call body; needs the stream model).
- src/gamebryo2.2/corelibs/nianimation/nitransformdata_h_unit.cpp — IMPL quaternion_conjugate
- src/gamebryo2.2/corelibs/nicollision/nicollisionutils.cpp — IMPL intersect_ray_triangle
- src/gamebryo2.2/corelibs/nicollision/nisegment.cpp — IMPL segment_point_at

## Notes for the coordinator
- No PC use; VM cargo via flock + CARGO_BUILD_JOBS=2 + private target dir in scratch.
- The distant-tree nood caveat above is the one place this draft disagrees with the
  prep lane's expected-holds count (B003 expected holds 1 = that file).
- Extra ledger work rows found in multi-row files were drafted or held as listed;
  data-verdict rows were left to the DATALAYOUT exclusion throughout.
