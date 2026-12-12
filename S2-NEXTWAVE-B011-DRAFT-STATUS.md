# S2-NEXTWAVE-B011-DRAFT — STATUS

Lane: S2-NEXTWAVE-B011-DRAFT (VM only; NO PC work). Started 2026-12-06 12:04 JST, finished 2026-12-06 ~13:10 JST.
Work clone: ~/workspace/openfallout3/vm-drafts/B011, branch `nextwave-b011-draft`, base da77641 (VM draft base).
Scratch: ~/workspace/openfallout3/step2-scratch-nextwave-b011/ (queue_rows.json = exact 78 queue rows reproduced via build_queue.py logic; traces.txt = per-row ledger traces; rows_all_work.json = all 95 ledger work rows for these files, 17 of which are in exclusion sets and not in the queue).
Git identity: sofia-gros <sofiagros4@gmail.com>. Origin note: BASE's config carries no GitHub remote (prior lanes B005/B008/B009 likewise keep origin = local BASE path); origin left as the local BASE path, no GitHub URL existed to re-point to.
Execution-risk note: a system execution-risk notice was attached to the clone exec result (this project's OWN git output). Per the lane brief's binding rule and the owner's standing pre-authorization (2026-12-06 11:48 JST), the lane CONTINUED under that authorization; noted here, not parked. A later full test run was SIGTERM-killed once by the runtime (resource), and a transient disk-quota error hit one shell write; both recovered on retry — no work lost.

## Result summary
- **Implemented (first-pass draft): 65 of 78 rows**
- **Named holds: 13 rows** (incl. the 2 pre-named holds from the queue)
- New port code (10 modules, all ≤400 lines, Japanese doc comments, descriptive names only, no decompiler identifiers in code/comments):
  - fo3_gamebryo_core: `b011_anim_keys.rs`, `b011_anim_controllers.rs`, `b011_anim_blend.rs`, `b011_anim_sequence.rs`, `b011_collision_bound.rs`, `b011_shared.rs`, `b011_twins_a.rs`, `b011_twins_b.rs`, `b011_twins_c.rs` (registered in lib.rs)
  - fo3_combat: `b011_melee.rs` (registered in lib.rs)
- Method: unmodelled-but-identified callees are received as closures/traits, never invented. Named global constants whose values are not in the element record are taken as inputs where the computation is otherwise complete; rows whose core value/callee is unrecoverable became holds (B005 precedent).

## Implemented rows (65) — per canon file
| canon file | ledger rows | drafted as |
|---|---|---|
| small_11060551_07.cpp | G041:163,165,168 | dispatch_with_descriptor (3 dispatch targets differ only by callee, taken as closure) |
| small_11060551_09.cpp | G041:340,349,350 | run_static_init |
| small_11060552_34.cpp | G041:132,135 | construct_chained_object / detach_reference |
| small_11060552_44.cpp | G041:368,370,371 | init_flag_from_compare / make_color (200,200,255,80) / (200,255,200,150) |
| small_11060602_12.cpp | G042:303,304,305 | forward_value_a / forward_value_b / call_three_slots |
| small_11060602_15.cpp | G042:315,317,318 | composite_update / EightFloatData::new / new_with_arg (count 8 → 5) |
| small_11060602_18.cpp | G042:324,326,327 | derived_destroy / forward_call_a (0x14+d) / forward_call_b (8 / 6+c) |
| small_11060712_00.cpp | G042:28,56,134 | construct_chained_object_with_arg / triangle_triangle_distance (6-edge evaluation) / construct_single_counter_object |
| small_11060712_03.cpp | G042:7,11,15 | EndianWriteState::write_swapped / acquire_object_a / acquire_object_b |
| small_11060712_07.cpp | G042:34,45 | ragdoll_load (full chunk-type dispatch) / list_remove (kinds 0x0c/0x16/0x18) |
| combatprocedureattackmelee.cpp | G044:2,10 | run_melee_combat_procedure / determine_attack_type (0x33→0x26 … 0x6c→0x1a, default weapon byte or 0x20) |
| bgstextureset_o2_variant.cpp | G051:147,148,149 | texture_set_rebind / texture_fade_factor_a / texture_fade_factor_b (fade-out priority) |
| bsfacegenmanager_o2_variant.cpp | G053:2,4 | facegen_get_morph_data (default size 12) / facegen_get_stream |
| tes_o2_variant.cpp | G051:152 | manager_dispatch_item (types 42/17/9/19, negative → pending search) |
| nialphacontroller.cpp | G060:405,408,422 | FloatInterpControllerState::update / create_float_interp_controller (0x38) / rtti_chain_contains |
| niblendtransforminterpolator.cpp | G060:177,178 | blend_transform_update / BlendInterpolatorDispatch::update |
| niboolkey.cpp | G060:68,69,70 | save_boolean_keys / interpolate_boolean_key / write_enabled_flag |
| nibsplinebasisdata.cpp | G060:304,318,319 | BSplineBasisData::new / create_spline_object / create_spline_impl (defaults 0,-1.0,0,3) |
| nicontrollersequence_noehsc_variant.cpp | G061:140,151 | grow_sequence_arrays / clone_sequence |
| niinterpcontroller.cpp | G061:73,439 | InterpControllerFlagState::reset_if_flag_clear / InterpControllerTriple::reset |
| nioldanimationconverter.cpp | G061:269,270 | OldConverterState::ensure_target / copy_controller_settings |
| nirollcontroller.cpp | G062:174,175,176 | roll_controller_update / roll_controller_clone / create_roll_controller (0x3c) |
| nisequence.cpp | G062:20,166 | SentinelRefArray::set_item / add_sequence |
| niobbroot.cpp | G063:150,151,187 | ObbRootState::compare_bounds / test_against / forward_to_child |
| niunionbv.cpp | G063:44,53 | UnionBvState::delete_all / create_union_bv (0x18) |
| nibound_console.cpp | G071:23,25 | packed_geometry_equals / BoundingSphere::compute_from_points |

## Named holds (13) — per canon file with concrete reason
| canon file | ledger | reason |
|---|---|---|
| small_11060552_34.cpp | G041:130 | Pre-named hold in queue (short2_slice_holds). Element record is only "RET 96" — no body to draft. |
| tes_o2_variant.cpp | G051:161 | Pre-named hold in queue (short3_reject_holds). |
| combatprocedureattackmelee.cpp | G044:11 | Ledger trace truncated mid-body (ends inside nested IFs, no closing/RET). |
| tes_o2_variant.cpp | G051:145 | Ledger trace truncated ("[body continues: same query/free pattern over holder list]"); tail assignments not in the record. |
| nicontrollersequence_noehsc_variant.cpp | G061:155 | Ledger trace truncated inside the notes loop; closing assignments not in the record. |
| nioldanimationconverter.cpp | G061:271 | Body is a pipeline of unmodelled object factories (controller/interpolator/keys constructors identified only by address) plus RTTI checks against unidentified type records. |
| niblendtransforminterpolator.cpp | G060:172 | Element record gives only the base-constructor call; the base ctor's own trace is not in this row (priorities/sentinel sums only summarised). |
| niunionbv.cpp | G063:215 | Body returns an address-arithmetic value on an unidentified global anchor ((&anchor)+4); no computation to draft honestly. |
| nibound_console.cpp | G071:26 | Sphere-merge epsilon constant is extern-only in canon (checked f3_decomp: declared `extern const float kSphereEpsilon`, defined nowhere in the tree); value unrecoverable on VM. |
| small_11060712_07.cpp | G042:57 | Result depends on an extern data constant (scale/offset value not in the record) and on unidentified pair/triple layouts. |
| bsfacegenmanager_o2_variant.cpp | G053:3 | Body is a lock-free pool-allocator return with interlocked CAS on the allocator lock — allocator/threading substrate (modernization layer), not game-visible computation. |
| niinterpcontroller.cpp | G061:75 | Ledger trace truncated: the second SetAt block is cut off mid-sequence; the full write sequence is not in the record. |
| nisequence.cpp | G062:167 | One getter is recorded in three distinct roles (data pointer, element count source, per-element next object); the roles cannot be distinguished from the element record. |

## Flags for the RA / verification lanes
- blend_transform_update (G060:177): the translation accumulator's initial constant and the result invalid-marker constant are referenced only by address in the trace; modelled as zero point / INVALID_TIME (-FLT_MAX) respectively. Verify against canon data.
- clone_sequence (G061:151) and OldConverterState::ensure_target (G061:269): branch nesting in the ledger traces is ambiguous; the readings used are documented in the code comments. Verify nesting against canon.
- ragdoll_load (G042:34): RAFB element count is taken as an explicit input (canon reads the held array's own size ×2 bytes); DATA endian swap applies the recorded swap call to the whole saved struct — modelled on the four u16 fields.
- texture_fade_factor_a/b (G051:148/149): threshold globals are inputs (values not in the element record).
- SentinelRefArray::set_item (G062:20): sentinel is modelled as the None slot value; the one-time static-init block at the head of the trace (lazy sentinel creation) is not modelled.
- acquire_object_a (G042:11): the template's three 1.0f components are modelled as [1.0; 3].

## Tests / warnings
- Scoped: `cargo test -p fo3_gamebryo_core -p fo3_combat --lib` (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch; toolchain ~/.rustup 1.99.1). Full run: **fo3_combat 152 passed / 0 failed**; fo3_gamebryo_core b011-filtered run **40 passed / 0 failed** (43 new B011 tests total incl. fo3_combat's 3), no regressions observed in the full gamebryo run's b011 section. A final re-run after the last test-only warning fix was SIGTERM-killed by the runtime; the affected single test was re-run scoped and passed (1 passed), and that rebuild emitted no b011 warnings.
- Warnings on touched files: **0** (pre-existing warnings in other crates/files untouched).

## Commits (branch nextwave-b011-draft, base da77641)
- 9de244e — animation keys, spline basis, float/roll controllers (17 rows; message says 16, actual count 17 incl. G061:269)
- 0aa3cea — blend transform update, sequence arrays, OBB/union BV, bounding sphere (12 rows)
- e8decef — texture fades, FaceGen streams, manager dispatch, f3twins small files (34 rows)
- 0ad219b — melee combat procedure and attack type table (2 rows)
- cdf29c0 — split modules to satisfy the 400-line limit (b011_anim_sequence.rs, b011_twins_c.rs); b011-filtered retest after split: fo3_combat 3 passed, fo3_gamebryo_core 40 passed, 0 failed, no b011 warnings
