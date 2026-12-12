# S2-NEXTWAVE-B005-DRAFT — STATUS

Lane: S2-NEXTWAVE-B005-DRAFT (VM only; PC banned — owner gaming). Started 2026-12-06 11:38 JST.
Work clone: ~/workspace/openfallout3/step2-scratch-nextwave-b005/work, branch `nextwave-b005-draft`, base da77641 (VM draft base, INI2 snapshot 8cd9ea5).
Scratch: ~/workspace/openfallout3/step2-scratch-nextwave-b005/ (rows.json = all work rows for the 80 files; queue_rows.json = the exact 80 queue rows reproduced via build_queue.py logic; traces.txt = per-row ledger traces).

## Bundle B005: 80 rows / 80 files / expected holds 2 / named-owner 36/80 / body-err 10
All Havok physics canon files, 1 queue row each.

## Result summary
- **Implemented (first-pass draft): 41 rows**
- **Named holds: 39 rows** (incl. the 2 pre-named holds from the queue)
- New port code (8 modules, all ≤400 lines per repo AGENTS.md, registered in lib.rs): `crates/fo3_physics/src/havok_b005_collide_a1.rs`, `havok_b005_collide_a2.rs`, `havok_b005_collide_a3.rs`, `havok_b005_collide_b1.rs`, `havok_b005_collide_b2.rs`, `havok_b005_solver_a.rs`, `havok_b005_solver_b.rs`, `havok_b005_solver_c.rs`. Japanese doc comments per repo AGENTS.md; descriptive names only; no decompiler identifiers in port code.
- Method notes: TLS monitor-stream timer records that bracket many bodies are Havok's internal timing instrumentation (threading/measurement substrate) — treated as modernization layer per RULES.md and excluded from the drafted computation; the game-visible computation is drafted in full. Unmodelled-but-identified operations (e.g. dispatcher getClosestPoints, shape radius getters, contact-manager add/remove) are received as closures/traits, never invented. Cross-row identified callees used: G214:3 sort body serves G214:2's entry; G246:2 collect-reversed serves G214:4; G293:2 command machine serves G298:10. Canon f3_decomp sources were read per file; two rows were decided from canon where the ledger trace was incomplete in opposite directions (G187:4's AdvanceCastFraction is fully defined in its canon file → implemented; G252:2's ScalarMotionReport is not → hold).

## Implemented rows (41) — per canon file
| canon file | ledger | VA | drafted as |
|---|---|---|---|
| hkpspheresphereagent_gs_ehsc_nogs_noehsc_variant.cpp | G177:5 | 009c9820 | sphere_sphere_agent_process |
| hkpmultirayconvexagent_gs_ehsc_nogs_noehsc_variant.cpp | G184:8 | 009c01f0 | multi_ray_convex_agent_process |
| hkpiterativelinearcastagent_gs_ehsc_nogs_noehsc_variant_rtm_variant.cpp | G187:2 | 00a3ab70 | iterative_linear_cast |
| hkpiterativelinearcastagent_rtm_variant.cpp | G187:4 | 00a3a750 | iterative_linear_cast_rtm (+ advance_cast_fraction from canon) |
| hkppredgskagent3_gs_nogs_variant.cpp | G197:11 | 009cc140 | pred_gsk_agent3_process |
| hkp3axissweep_rtm_variant.cpp | G200:23 | 00993a20 | sweep_update_boxes |
| hkpbroadphase.cpp | G201:2 | 0066afb0 | broadphase_query_dimensions |
| hkpnullcollisionfilter.cpp | G209:2 | 00984970 | null_filter_record_and_dispatch |
| hkpworldlinearcaster.cpp | G210:2 | 0098aaa0 | world_linear_caster_invoke_slot_handler |
| hkpkdtreecollidableraycaster.cpp | G212:2 | 004582e0 | KdTreeRayCasterState::reset_fields |
| hkpkdtreeworldlinearcaster.cpp | G212:4 | 005740c0 | write_threshold_flag |
| hkpallrayhitcollector.cpp | G214:2 | 008f7110 | all_ray_hit_collector_sort |
| hkpallrayhitcollector_gs_nogs_variant.cpp | G214:3 | 008f7140 | ray_hit_quicksort |
| hkpclosestrayhitcollector_o2_nood_variant.cpp | G214:4 | 00924050 | closest_ray_hit_collector_add |
| hkprayhitcollector.cpp | G246:2 | 009712f0 | collect_values_reversed |
| hkpstorageextendedmeshshape.cpp | G220:2 | 009d5090 | storage_extended_mesh_finish |
| hkpconvextransformshape.cpp | G225:3 | 009ecfb0 | convex_transform_shape_get_aabb |
| hkpcylindershape.cpp | G228:5 | 009e5500 | CylinderShapeFields::set_value |
| hkpconvexshape.cpp | G229:3 | 00916f60 | convex_shape_dot_product_offset |
| hkpfastmeshshape.cpp | G234:2 | 00a76c20 | fast_mesh_get_child_shape |
| hkpshapecontainer.cpp | G241:5 | 0099ef90 | shape_container_count_children |
| hkpshapetype.cpp | G241:7 | 009d45d0 | register_shape_type_agents (18 literal pairs) |
| hkppoweredchainsolverutil_gs_ehsc_nogs_noehsc_variant.cpp | G249:4 | 00a7b050 | powered_chain_select_worst_constraint |
| hkpbinaryaction.cpp | G254:2 | 00979d80 | binary_action_process |
| hkpconstraintcollisionfilter.cpp | G257:2 | 005512f0 | ConstraintFilterState::set_flag |
| hkpragdollconstraintdata.cpp | G266:3 | 00959c60 | ragdoll_constraint_api_version |
| hkpragdollconstraintdata_decl_variant.cpp | G266:7 | 00959cb0 | ragdoll_constraint_data_is_valid |
| hkpentityaabbutil.cpp | G288:2 | 0099d0f0 | entity_aabb_quicksort |
| hkpaabbphantom_gs_ehsc_nogs_noehsc_variant.cpp | G291:5 | 00978d20 | aabb_phantom_linear_cast |
| hkpphysicscommandmachine.cpp | G293:2 | 00a7cd10 | physics_command_machine_execute |
| hkpcpupostcollidejob.cpp | G298:10 | 00a22490 | post_collide_accumulate_shapes |
| hkpcpusplitsimulationislandjob.cpp | G298:11 | 00a23320 | split_island_job_prepare |
| hkpmoppcostfunction.cpp | G312:2 | 00a54620 | mopp_buffer_required_size |
| hkpangulardashpotaction.cpp | G315:2 | 009da8b0 | AngularDashpotAction::new (canon: spring 0.1, damping 0.01, rotation identity) |
| hkpmotoraction_ehsc_noehsc_variant.cpp | G317:2 | 009da400 | MotorActionState::clone_init |
| hkpreorientaction.cpp | G319:2 | 00a73310 | ReorientActionState::clone_init |
| hkpcharactercontext.cpp | G322:5 | 00919f00 | CharacterContextState::set_state |
| hkppoweredchainmapper_decl_variant.cpp | G326:8 | 00a6f940 | powered_chain_mapper_set_motor |
| hkpinertiatensorcomputer_gs_ehsc_nogs_noehsc_variant_rtm_variant.cpp | G329:19 | 00972d20 | accumulate_mesh_integrals |
| hkmap.cpp | G343:18 | 00a76e00 | check_manifold_edges |

Modelled-layout assumption (flagged for verification lanes): in powered_chain_select_worst_constraint, ScalarQuad8 is modelled as [linear(4), angular(4)] and angular_constraint(axis) reads component 4+axis. In iterative_linear_cast_rtm, the collector reset distance constant (a named hkReal-max global in canon) is modelled as f32::MAX.

## Named holds (39) — per canon file with concrete reason
| canon file | ledger | reason |
|---|---|---|
| hkpshape.cpp | G241:2 | Pre-named hold in queue (SHORT/DELDTOR hold set). |
| hkpphantomcallbackshape.cpp | G244:3 | Pre-named hold in queue. |
| hkpspheresphereagent_gs_nogs_variant_rtm_variant.cpp | G177:7 | Fallback-normal constant value is extern-only in canon; not recoverable on VM. |
| hkpconvexlistagent_rtm_variant.cpp | G179:21 | Body is a sequence of unmodelled workspace/collision FO callees. |
| hkpagent1nmachine_gs_nogs_variant.cpp | G194:11 | Core callees unmodelled (contact-pair validator, conflict merge, dispatcher zombie/commit functions). |
| hkppredgskcylinderagent3_gs_nogs_variant.cpp | G198:6 | Core callees unmodelled (feature check, TOI solver, manifold process, contact release). |
| hkp3axissweep_gs_nogs_variant.cpp | G200:22 | Ledger trace abbreviates repeated per-ray loops ("same per-ray loop"); helpers (ray key conversion, endpoint search, ray allocator) unmodelled. |
| hkpagent3bridge.cpp | G202:2 | Callback table is built from unidentified function addresses; entries cannot be named honestly. |
| hkpagentregisterutil.cpp | G204:2 | Ordered call sequence of registration functions identified only by address (1 of 10 cross-identified). |
| hkpcollisiondispatcher_gs_ehsc_nogs_noehsc_variant.cpp | G204:13 | Header-formatting helper's output format is unmodelled; debug-log routine. |
| hkpallcdpointcollector.cpp | G213:2 | Whole body is one call to an unmodelled sort helper (different address from the ray-collector sort). |
| hkpsampledheightfieldshape_gs_nogs_rtm_variant.cpp | G239:6 | Ledger trace abbreviates the clip loops and normal construction in brackets; element record incomplete. |
| hkptransformshape.cpp | G245:3 | Second callee is an unidentified vtable slot. |
| hkpsimplecontactconstraintinfo.cpp | G250:2 | Tree-walk callees that do the actual work are unmodelled. |
| hkpsimplexsolver_gs_ehsc_nogs_noehsc_variant_rtm_variant.cpp | G252:2 | Post-plane processing callee (ScalarMotionReport) unmodelled — canon confirms it is called but its body is not in the file. |
| hkpcollisioncallbackutil.cpp | G255:2 | Three receiver callees + destroy are unmodelled. |
| hkppositionconstraintmotor.cpp | G281:2 | Trace records only the allocator call; clone body not in the element record. |
| hkpspringdamperconstraintmotor.cpp | G282:2 | Same: trace records only the allocator call. |
| hkpvelocityconstraintmotor.cpp | G283:2 | Same: trace records only the allocator call. |
| hkpconstraintsolversetup_gs_nogs_variant.cpp | G285:9 | Trace truncated to a struct declaration + one callee. |
| hkpconstraintdatacloningutil.cpp | G286:2 | Trace records only a vtable declaration. |
| hkpfixedrigidmotion.cpp | G290:10 | Init callee unmodelled; remaining assignment is a vtable pointer (RTTI substrate). |
| hkpcpufirejacobiansetupcallbackjob.cpp | G298:6 | Job-queue substrate (threading = modernization layer) + unmodelled node-processing callee. |
| hkpcpuintegratemotionjob.cpp | G298:9 | Body is unmodelled callees + job reply substrate. |
| hkpaabbtreeworldmanager.cpp | G300:3 | Two unmodelled callees, opaque semantics. |
| hkpworldmemoryutil.cpp | G302:18 | Trace truncated mid-function. |
| hkpworldoperationutil_rtm_variant.cpp | G302:44 | Island split depends on unmodelled union-find / island helpers. |
| hkpkdtreeworldmanager.cpp | G303:5 | Symbol "GetAudioPair" is misattributed to this physics file (VA in import region); owner unidentified. |
| hkpcontinuousgsk_gs_nogs_variant.cpp | G304:4 | Canon body is complete but five named float constants are extern-only; values unrecoverable on VM. |
| hkpmoppdefaultassembler_rtm_variant.cpp | G308:42 | Two stretch constants are extern doubles; values unrecoverable on VM. |
| hkpmoppcompiler_gs_ehsc_nogs_noehsc_variant.cpp | G309:2 | Pipeline of unmodelled builder components + allocator substrate. |
| hkpmoppdefaultsplitter.cpp | G312:14 | Recursive core callees (split evaluation, partitioning) unmodelled. |
| hkpmoppearlyexitobbvirtualmachine.cpp | G313:2 | Setup callees (stub initialisation) unmodelled. |
| hkpmoppearlyexitobbvirtualmachine_gs_nogs_variant.cpp | G313:3 | Ledger trace for case 0x13 is garbled/contradictory (duplicated fragments, stray try/catch). |
| hkpdashpotaction.cpp | G316:2 | Spring/damping defaults are named globals whose values are extern-only in canon. |
| hkpdashpotaction_rtm_variant.cpp | G316:3 | Time-step scale constant is a named global with unrecoverable value; vector callees unmodelled. |
| hkpmotoraction_gs_ehsc_nogs_noehsc_variant_rtm_variant.cpp | G317:3 | Quaternion/inertia callees that carry the computation are unmodelled. |
| hkpspringaction_rtm_variant.cpp | G320:5 | Length epsilon gate constant is a named global with unrecoverable value. |
| hkpconstraintutils_gs_ehsc_nogs_noehsc_variant.cpp | G325:3 | Body is a tail call to an unmodelled implementation function. |
| cellmopp_o2_variant.cpp | G343:10 | Constructs unidentified classes and calls unmodelled v35/v47. |

## Tests / warnings
- Scoped: `cargo test -p fo3_physics --lib` (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR in scratch; toolchain = ~/.rustup 1.99.1 — cargo is not on PATH on this VM). Result: **58 passed / 0 failed** (18 new B005 tests + 40 pre-existing fo3_physics tests, no regressions).
- Warnings on touched files: **0** (verified via `cargo check -p fo3_physics` grep for havok_b005 = 0 hits; pre-existing warnings in other files untouched).

## Commits (branch nextwave-b005-draft, base da77641)
- b175f69 — collide agents part 1 (7 rows)
- d30c493 — collide agents part 2 (16 rows)
- 4341f28 — solver/actions/utilities (18 rows)
