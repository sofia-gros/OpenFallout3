# S2-VV-05I STATUS — implementation of 00785750 main placement body

Lane: VV-05I (implementation lane; does NOT judge — separate RA lane will).
Clone: ~/workspace/openfallout3/vm-drafts/vv-05, base 79c763a, commit **d71013e** (local only, never pushed). Working tree clean.
Target: canon src/f3staging/f3blk_00780000_o2_2.cpp, VA 00785750 placement function.
**Result: implemented — awaiting independent re-audit.**

## What was written
New module `crates/fo3_gamebryo_core/src/b031_staging_d.rs` (335 lines; registered
in lib.rs after b031_staging_c — b031_staging_b.rs at 309 lines could not take the
body under the clone's 400-line file rule). Entry point `try_place_item`, spin
state in `PlacementSpinState { angle, saved_angle }`. It connects the six helpers
VV-05 verified (advance_spin_angle, placement_tries, placement_step_angle,
placement_pullback, placement_lift, placement_clear) in canon order.

## Element-level self-correspondence (canon ↔ port)
| Canon element | Port element |
|---|---|
| span = item extent call * 2.0f | `span = item_extent * 2.0` (callee result passed in as value input) |
| minGap = ToGame(ctrl value); ToGame: (float)(v * 6.999040126800537) double product | `min_gap = (gap_setting as f64 * 6.999_040_126_800_537) as f32` — inline, same widening/truncation |
| placeDist = base call * global scale float | `place_dist = dist_base * dist_scale` (both value inputs; scale is extern-only in canon, no value invented) |
| eye/aim call with third arg true | seam `eye_and_aim()` called once, before spin block |
| advance branch: IF(angle!=0) angle+=asin(min(1, span*0.5/placeDist)); MakeZ(angle); saved=angle; angle+=asin(...); IF(angle>full turn) angle-=full turn | existing verified helper `advance_spin_angle(angle, span, place_dist, FULL_TURN=6.2831855)`; `spin.saved_angle = used; spin.angle = next;` rotation uses `used` |
| non-advance: MakeZ(saved angle), no state change | `spin_used = spin.saved_angle` |
| rotation apply: x'=c*x+s*y, y'=-s*x+c*y, z'=z (MakeZ matrix as defined in this canon file) | `rotate_z` inline, `sin_cos` |
| placed=false; tries = tryAround?10:0; FOR i=0; !placed && i<=tries; ++i | helper `placement_tries`; `while !placed && i <= tries` same short-circuit order |
| dir = spin * aim | `dir = rotate_z(spin_used, aim)` |
| IF(i!=0): dir.z=0; unitize (body in this canon file: len>1e-6 → scale by 1/len, else zero); step=(i-1)*(6.2831855f/tries); stepMat; dir=stepMat*dir | `unitize` inline identical constants/branches; helper `placement_step_angle`; `rotate_z(step, dir)` |
| cast: layer=MakeFilter(42, global group call #1); start=eye; delta=dir*(placeDist+span); sink; space=global area space; CastRay | `make_filter` inline ((group<<16)\|layer); seam `cast_ray(filter, eye, delta) -> Option<frac>` (start/delta physics-unit conversion and sink/space are seam-internal; conversion constant is extern-only in canon) |
| hit: hitLen=(float)((double)(placeDist+span) * hit0.frac); pullBack=hitLen-span/2; dir*=pullBack; out=eye+dir; flat=(dir.x,dir.y,0); gap=flat.mag-span/2; IF(gap-minGap>0) clear=true | `hit_len = ((place_dist+span) as f64 * frac as f64) as f32`; helper `placement_pullback`; out assigned in same position; `placement_clear(flat_len, span, min_gap)` = ((flat−span/2)−minGap)>0, same evaluation order |
| miss: dir *= (span/2 + placeDist); out = eye+dir; clear=true | identical, `reach = span/2.0 + place_dist` |
| clear block: ball=new sphere(span/2, true); shapeLayer=MakeFilter(42, group call #2); desc.layerInfo/shapeObj/identity/pos=ToHk(out); ghost create; attach(own area space); overlaps.Clear; GatherPairs; ghost remove; ball=0; IF(!overlaps.count) placed=true | seam `ghost_overlap_count(shape_filter, span/2.0, *out_pos) -> usize` performing those steps internally in canon order; `collision_group()` second call made in port at canon position (before the seam call; ball creation is seam-internal, so the group call precedes it in port-visible order — the getter has no side effect in canon); `if overlaps == 0 { placed = true }` |
| fallback: IF(!placed && tryAround): lift=Min2(64, span/2); out=*own pos; out.z+=lift; RET true | helper `placement_lift`; `*out_pos = own_pos; out_pos[2] += lift; return true` |
| RET placed | `placed` |

## Seams used (all FnMut closures, crate idiom)
eye_and_aim() -> (eye, aim); collision_group() -> u16 (×2, canon positions);
cast_ray(filter, start, delta) -> Option<first-hit fraction>;
ghost_overlap_count(filter, radius, pos) -> overlap pair count.
Callees belonging to this row's own computation (Z-rotation, unitize, filter
composition, ToGame conversion, all span/dist/loop arithmetic) are carried inline.

## Named holds
NONE. Two canon values are extern-only in the source (place-distance global
scale; physics-unit conversion factor) — both kept as seam input/internal,
never assigned an invented value.

## Tests (real results)
Scoped run: flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2,
private CARGO_TARGET_DIR=clone/.vv05i-target (deleted afterwards), toolchain
1.99.1 from the on-disk rustup dir (cargo not on default PATH in this shell).
- Full crate `cargo test -p fo3_gamebryo_core`: **1047 passed / 0 failed** (lib) + doc-tests 0.
- Filtered `b031_staging`: 17 passed / 0 failed, incl. the 5 new tests:
  miss_first_try_places (filter/delta/ghost args + 2 group calls recorded),
  hit_without_gap_never_tests_ghost, hit_with_gap_but_overlap_not_placed,
  fallback_lifts_own_position_after_all_tries (11 cast calls, lift fallback),
  advance_updates_spin_state.
- Decompiler-identifier grep (FUN_/DAT_/Cls_/param_/unkNNN) on b031_staging_d.rs: **0 hits**.
- Commit d71013e on top of 79c763a; working tree clean; FULLTEST not run (owner stop order).
