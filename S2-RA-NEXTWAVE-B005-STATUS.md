# S2-RA-NEXTWAVE-B005 — STATUS (independent re-audit, VM-side)

Lane: S2-RA-NEXTWAVE-B005. Audited 2026-12-06. Draft: branch `nextwave-b005-draft`, commits b175f69 / d30c493 / 4341f28 (base da77641), read-only — draft tree not modified.
Method: every implemented row compared element-by-element against its ledger trace in `step2-scratch-nextwave-b005/traces.txt` (computation-trace standard), cross-checked against f3_decomp canon sources where the lane used them. Scoped suite re-run independently by this lane (see Tests).

## Verdict summary
- Implemented rows audited: **41 → PASS 39 / FAIL 2**
- **Flip-eligible: 39 rows** (exact list below).
- Holds audited: **39 / 39 honestly reasoned, none flip-eligible** (see Holds).

## The two flagged modelled-layout assumptions
1. **ScalarQuad8 angular component offset (4+axis) in the powered-chain selector (G249:4) — CONFIRMED.**
   Canon `hkppoweredchainsolverutil_gs_ehsc_nogs_noehsc_variant.cpp`, struct `ScalarQuadA7B`: `m_vLinearConstraint` is declared first, `m_vAngularConstraint` second, so `m_vAngularConstraint(axis)` reads component 4+axis of the 8-wide quad. The lane's `values[4 + axis]` is canon-exact. (Caveat, non-blocking: canon packs the per-axis reference time steps as 2-bit fields of one byte via Get/SetReferenceTimeStep; the lane models them as a per-axis `[i32; 3]`. For the values this function reads/writes — gate == 0, set 1 or 3 — the per-axis get/set trace is identical.)
2. **f32::MAX as the hkReal-max reset constant in the RTM linear cast (G187:4) — REFUTED.**
   The canon global at 0x0104da48 is **not** FLT_MAX. It is literally defined in canon as `extern const float DAT_0104da48 = 3.402820018375656e+38F;` (hkpconvexlistagent3.cpp:795; identical definitions in hkpmultithreadedsimulation.cpp and blk_00d80000_o2.cpp; bits **0x7F7FFFEE**). `f32::MAX` is 3.4028234663852886e+38 (bits 0x7F7FFFFF) — a different value. The lane's `iterative_linear_cast_rtm` writes `f32::MAX` into the projected collector's separating-normal w and early-out distance on every loop iteration, where canon writes DAT_0104da48. Divergent element named; row FAILs.

## FAIL rows (2)
| row | defect |
|---|---|
| ledger-G187:4 (hkpiterativelinearcastagent_rtm_variant.cpp, VA 00a3a750) | Collector reset constant: port uses `f32::MAX` (0x7F7FFFFF); canon DAT_0104da48 = 3.402820018375656e+38f (0x7F7FFFEE). All other elements of the row match (verified against the canon body incl. AdvanceCastFraction, which is itself exact), and the start-collector / early-out / iteration order is correct — the single wrong constant blocks the flip. Fix: use the f32 with bits 0x7F7FFFEE. |
| ledger-G209:2 (hkpnullcollisionfilter.cpp, VA 00984970) | Dispatch argument conflation: canon calls `target->Dispatch(&local, this, 0)` — the second argument is the filter itself (`this`), a value distinct from the `owner` argument stored to unk0c. The port's `null_filter_record_and_dispatch` has no self-identity parameter and passes `owner_id` as the dispatch's second argument. Every other element matches (unk04/unk0c assignment order, unk08 = adjusted+0x14, unk34 gated on input flag word with adjusted+0x10, local record vec/extra/info/size 0x30/context, trailing timer record correctly excluded). Fix: add a self/filter id parameter and pass it to dispatch. |

## Modernization-layer exclusion claim (TLS monitor-stream timers) — CONFIRMED
Per affected implemented row, the excluded material is only the TLS monitor-stream record writes (name pointer + rdtsc stamp + cursor advance) that bracket the body; every game-visible computation is present:
- G177:5 — opening/closing records excluded; delta/dist2/radius-sum comparison and listener call present.
- G184:8 — `timer378` begin/end excluded; full per-ray loop present.
- G209:2 — both records excluded; record assembly and dispatch present.
- G291:5 — both records excluded; relative-path construction, cast assembly, filter-gated dispatch loop present.
- G298:10 — opening/closing records **and** the in-loop record (payload = (float)(elementCount>>4) written only into the TLS stream) excluded; lock, max/accumulation updates in canon order, command-machine call, list/leave calls and the reply/3 return present. The in-loop record touches no game state.
No exclusion swallows game-visible computation in any implemented row.

## Per-row verdicts — implemented (41)
| row | verdict | note |
|---|---|---|
| G177:5 sphere_sphere_agent_process | PASS | delta = B−A, dist2, sum-radius² comparison, listener only on overlap; TLS excluded (confirmed above) |
| G184:8 multi_ray_convex_agent_process | PASS | per-ray loop order, miss→remove+0xffff, hit→lerp(4 comps)/place/normal.w=(fraction−1)·from.w+radius, add-then-push order all match; ray filter/userData zero-init and hit defaults live inside the modelled seams |
| G187:2 iterative_linear_cast | PASS | tolerance += cachedPathLength (adjusted copy used for both calls, original tolerance for the start-collector gate), early-out branches, fraction update, loop i = maxIter−1 → 0, setNormalWithDistance(currentFraction) all match |
| G187:4 iterative_linear_cast_rtm | **FAIL** | reset constant f32::MAX ≠ DAT_0104da48 (see above) |
| G197:11 pred_gsk_agent3_process | PASS | dim/num extraction (&0xf, >>4), B keys offset by dimA, cache-write gate, rotation rows rot[4,0,8]/[5,1,9]/[6,2,10], volatile 0.0 write then norm.w−(rB+rA) all match |
| G200:23 sweep_update_boxes | PASS | low>>15, high ((v>>15), ++v unless 0xffff, \|1), low &= 0xfffe, axis calls 0,1,2 in order |
| G201:2 broadphase_query_dimensions | PASS | provider-gated, codes 0x1006 then 0x1007 |
| G209:2 null_filter_record_and_dispatch | **FAIL** | dispatch 2nd argument = owner_id, canon = `this` (see above) |
| G210:2 world_linear_caster_invoke_slot_handler | PASS | target≠0 and current≠slot gates, index ((base+0xd)<<5)+target_code, code lookup, handler invocation, returns result field. Seam caveat: handler args m_0c/m_10 and table base are not modelled fields; selection-by-code is preserved |
| G212:2 KdTreeRayCasterState::reset_fields | PASS | base-destroy then fields 04/08/0c/10 = 0 in order, returns self |
| G212:4 write_threshold_flag | PASS | *(this+16) < 1.0 → 1 else 0, writes and returns output |
| G214:2 all_ray_hit_collector_sort | PASS | count > 1 gate, sort(0, count−1); the flag argument is 0 in canon and unused in the body |
| G214:3 ray_hit_quicksort | PASS | mid pivot copy, Hoare partition with j==i special case, recursion (low,j) then (i,high) |
| G214:4 closest_ray_hit_collector_add | PASS | strict < gate; copy order position→distance→fields 24/28/2c→collect-reversed(8)→last-node walk→m_04 copy |
| G246:2 collect_values_reversed | PASS | tail node excluded, capacity−1 limit, reversed write, −1 sentinel, returns written+1 (also serves G214:4, as the lane claimed) |
| G220:2 storage_extended_mesh_finish | PASS | finishing gate; triangle parts (vertex/index ternary/material-index ternary/material) then shape parts (material-index/material only), init seam called per part in order |
| G225:3 convex_transform_shape_get_aabb | PASS | combine(transform, motion_transform) in canon argument order, child AABB delegation with tolerance |
| G228:5 CylinderShapeFields::set_value | PASS | f14 = v; f2c = f10+v; f3c = v+f10, in order |
| G229:3 convex_shape_dot_product_offset | PASS | dot term order a[1]·v[1] + a[0]·v[0] + a[2]·v[2], + offset field |
| G234:2 fast_mesh_get_child_shape | PASS | tri offset, odd = flip & key, i1/i2 offsets 2+2·odd / 2+2·(odd^1), welding (empty→0 else [triangle_offset+key]), scaled vertices A/B/C; None when no output buffer |
| G241:5 shape_container_count_children | PASS | first/next seam, −1 terminator, count |
| G241:7 register_shape_type_agents | PASS | all 18 (shape, agent) literal pairs in canon call order — verified pair-by-pair |
| G249:4 powered_chain_select_worst_constraint | PASS | assumption (1) confirmed; reverse iteration, accum = target[i+1] − product, gate ==0, breach = max(value − limit·1.0499999523162842, −value + minImpulse·1.0499999523162842), strict >, final state 1/3 and outputs only when selected |
| G254:2 binary_action_process | PASS | target present → process(this) only |
| G257:2 ConstraintFilterState::set_flag | PASS | mode ? \|= : &= ~, then notify(2) |
| G266:3 ragdoll_constraint_api_version | PASS | out[1] = 0xc then out[0] = 0x80 |
| G266:7 ragdoll_constraint_data_is_valid | PASS | short-circuit && chain in canon order, tolerance 0.001, cone −100 / ≥0 / <3.1415927410125732, plane and twist min≤max |
| G288:2 entity_aabb_quicksort | PASS | mid-pivot partition, swap only when hi≠lo, recurse (low,hi), tail-continue on (lo,high) — matches the canon goto structure |
| G291:5 aabb_phantom_linear_cast | PASS | relative = to − motion translation (4 comps), length = sqrt of 3-comp squares, filter called before the shape/self/enabled skip checks, index (self_type+13)·32 + other_type; TLS excluded (confirmed). Seam caveat: cast init field u68 not modelled; the overwritten first f60 assignment (DAT_00de6e70) is dead in canon and correctly absent |
| G293:2 physics_command_machine_execute | PASS | tag 0 → prepare then flags \|= (u8)value; tag 1 → remove; default → return immediately (serves G298:10, as claimed) |
| G298:10 post_collide_accumulate_shapes | PASS | max update, then += word04 / field08 / third in canon order, command machine when element count nonzero, reply when target present else 3; TLS excluded (confirmed). Seam caveat: the shape-list release call after the loop is a list-lifecycle callee not modelled on the borrowed slice |
| G298:11 split_island_job_prepare | PASS | flags &= ~3, markDirty, split call (G302:44 body) as seam, in order |
| G312:2 mopp_buffer_required_size | PASS | count = provider + additional; capacity = fixed ? 4096 : count; capacity·224 + count·20 |
| G315:2 AngularDashpotAction::new | PASS | rotation (0,0,0,1); spring 0.1 / damping 0.01 are **canon-defined** in the ctor initializer list (hkpangulardashpotaction.cpp:50), not merely the lane's claim — the ledger trace alone shows only the rotation, canon completes it |
| G317:2 MotorActionState::clone_init | PASS | gates entities == 1, phantoms == 0; init (body, axis, spin, gain), then slot_enabled, then user_data |
| G319:2 ReorientActionState::clone_init | PASS | same gates; init (body, rotation axis, up axis, spring, damping), then user_data |
| G322:5 CharacterContextState::set_state | PASS | leave(previous, new) → previous = new → enter(new, previous) |
| G326:8 powered_chain_mapper_set_motor | PASS | per-target loop from first_target, old≠null → removeReference, assign, new≠null → retainReference, in order |
| G329:19 accumulate_mesh_integrals | PASS | zeroed accumulators, per-face shifted verts, cross via canon shuffle-equivalent, volume (p·n)/6, first /4, second /10, product /20 with all cross terms in canon order |
| G343:18 check_manifold_edges | PASS | key = ordered (min<<16)\|max, key+1 slot key, orientation 1+(prev<curr), duplicate-orientation → false, final all-values == 3 scan (hash-map seam preserves presence/value semantics) |

## Holds (39) — all honestly reasoned, none flip-eligible
Every hold reason was checked against its ledger trace (and canon where the lane cited it). Spot-verified from canon: G177:7 fallback normal DAT_010f3370 is `extern` only in its canon file (no value in tree); G304:4's five constants are `extern const double` in canon; G316:2's spring/damping globals and G320:5's epsilon global are extern-only in canon; G316:3 / G308:42 likewise name extern constants visible in their traces. The remaining holds rest on grounds directly visible in the traces: unmodelled core callees carrying the computation (G179:21, G194:11, G198:6, G202:2, G204:2, G213:2 — its sort helper is at a different address than G214:3's, G245:3, G250:2, G252:2 — FUN_009a5680/ScalarMotionReport post-processing, G255:2, G290:10, G298:6, G298:9, G300:3, G302:44, G309:2, G312:14, G313:2, G317:3, G325:3, G343:10), abbreviated/truncated element records (G200:22 "same per-ray loop", G239:6 bracketed clip loops, G285:9, G286:2, G302:18 truncated mid-function, G281:2/G282:2/G283:2 allocator call only), a garbled trace (G313:3 case 0x13 duplicated/contradictory — confirmed in the trace text), an unmodelled debug-format helper (G204:13), a misattributed symbol (G303:5), and the 2 pre-named queue holds (G241:2, G244:3). No hold was found to be flip-eligible.

## Tests
- Independent re-run by this lane: `cargo test -p fo3_physics --lib` (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, private CARGO_TARGET_DIR under step2-scratch-ra-b005/, toolchain 1.99.1): **58 passed / 0 failed** — confirms the lane's reported 58/0.
- Test-literal independence: B005 tests assert against independent literals (registration pairs, sweep quantization tuples, dashpot 0.1/0.01, command-machine flags, reversed-collect values, threshold boundary), not values recomputed through the port. Two tests are weaker (mesh-integrals volume sign only; mopp formula restated arithmetically) but neither is circular.

## Flip-eligible list (39) — ledger:line identity
ledger-G177:5, ledger-G184:8, ledger-G187:2, ledger-G197:11, ledger-G200:23, ledger-G201:2, ledger-G210:2, ledger-G212:2, ledger-G212:4, ledger-G214:2, ledger-G214:3, ledger-G214:4, ledger-G246:2, ledger-G220:2, ledger-G225:3, ledger-G228:5, ledger-G229:3, ledger-G234:2, ledger-G241:5, ledger-G241:7, ledger-G249:4, ledger-G254:2, ledger-G257:2, ledger-G266:3, ledger-G266:7, ledger-G288:2, ledger-G291:5, ledger-G293:2, ledger-G298:10, ledger-G298:11, ledger-G312:2, ledger-G315:2, ledger-G317:2, ledger-G319:2, ledger-G322:5, ledger-G326:8, ledger-G329:19, ledger-G343:18

NOT flip-eligible: ledger-G187:4 (wrong reset constant), ledger-G209:2 (dispatch argument conflation), and all 39 holds.
