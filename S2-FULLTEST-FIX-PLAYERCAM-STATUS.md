# S2-FULLTEST-FIX-PLAYERCAM STATUS
Start: 2026-12-06 19:23 JST (lane dispatch)
Target: playercam_probe::probe_megaton_runtime_sim panic "player must end grounded" @ playercam_probe.rs:516, CYCLE6 @ afbe5b2, passed in CYCLE5 same commit.

## CYCLE6 log evidence (read first, 2026-12-06 19:23)
- frames 300..3300: feet=(-1868.9858,-24566.904,12716.104) grounded=true stable, colliders=719
- final: SAME feet position, grounded=false, fell_at=None -> panic
- Key: grounded flips between last periodic log (frame 3300) and final check WITHOUT any position change. Suggests grounded is transient/last-step state, not position-derived, or final evaluation differs.
- CYCLE5: same test ok.

## PC check (19:25)
- int6 @ afbe5b2 confirmed. Disk start: C: 31.06 GB free / A: 39.41 GB free (C tight, builds on A only). Mem used 30.8%.
- CYCLE7 is building concurrently in A:\tmp\fulltest-cycle7 (started 19:24) — do not touch it; this lane uses CARGO_BUILD_JOBS=3 and its own target dir.

## Source analysis (19:27) — root-cause hypothesis (strong)
- Test loop: 3600 frames fixed count; per frame sets `controller.last_frame_time = Instant::now() - 1/60s` then `controller.update()`. update() recomputes raw_dt from REAL time: dt = clamp(raw_dt, 0.001, 0.5). So dt carries real-time jitter (view ①).
- Controller grounded branch: vertical_velocity=0; velocity via calculate_character_movement(gain=1.0, desired=0) — gain 1.0 makes horizontal velocity converge to ~0 (residual from surface-frame reprojection on sloped ground decays geometrically).
- Rapier 0.22 KCC move_shape (vendored source read): result.grounded starts false; it is only recomputed inside the movement loop, which is SKIPPED when |translation_remaining| < 1e-5 (UnitVector::try_new_and_get). snap_to_ground path is disabled in the port (snap_to_ground=None, deliberate canon decision).
- => Once idle residual velocity*dt falls below 1e-5, that frame returns grounded=false with zero movement. Next frame the air branch applies gravity (WORLD_GRAVITY_Z=-700): downward translation hits the ground, grounded=true again, position unchanged. Result: grounded OSCILLATES true/false on alternating frames in steady idle state. Final assert reads frame 3599 (odd) — pass/fail is the parity of the oscillation, set by when the residual crossed the threshold, which depends on real-time dt jitter. Explains: CYCLE5 pass / CYCLE6 fail on identical code, feet identical, fell_at=None, all logged frames (multiples of 300 = even) true in CYCLE6.
- Classification: ③ test boundary condition + sim-side grounded semantics (Rapier per-move grounded is not a persistent ground state for zero-translation frames). NOT a fall/collision bug.
- Plan: instrument clone (log grounded/dt for last frames + count ungrounded frames in tail) to confirm oscillation empirically, then fix at the sim layer: in RapierCharacterController::step_move, when desired translation is below Rapier's own 1e-5 threshold, determine grounded with a downward shape-cast probe using Rapier's own grounded distance (prediction = offset*1.1) and normal test — no movement added, no downward bias (canon preserved).

## ROOT CAUSE CONFIRMED (19:37, diag1 instrumented run, unmodified sim)
- diag1 result: PASSED (EXIT=0) — repro run #1 of unmodified code = pass (flake distribution so far: CYCLE5 pass, CYCLE6 fail, diag1 pass).
- DIAG evidence (~/workspace/openfallout3/fix-playercam/diag1.log):
  - Ungrounded frames >=600: count=1500 of 3000, first24 = [600,602,604,...] — EVERY EVEN frame ungrounded, every odd frame grounded, for the entire second half.
  - Tail frames 3580-3599: vel exactly (0,0,0); false frames have vvel=0.000, true frames vvel=-11.667 (=-700*1/60 gravity from the preceding false frame); feet_z constant 12716.1035.
  - dt_max (>=600) = 0.017003 vs nominal 0.016667 — small real-time jitter exists but the oscillation itself is deterministic once velocity reaches exactly 0.
- Mechanism (proven): idle velocity = exactly 0 -> desired translation 0 -> Rapier move_shape skips its movement loop (<1e-5) and never re-detects grounded (snap disabled) -> grounded=false. Next frame gravity gives a downward move that re-grounds. 2-frame oscillation in steady idle state. The final assert samples frame 3599 (odd): pass/fail = oscillation parity, which is set during the early settling trajectory (dt jitter / f32 path) and flips run to run. CYCLE6 had even=true parity (all 300-multiple logs true) -> 3599 false -> FAIL. diag1 had even=false parity -> 3599 true -> PASS.
- Classification: sim-side grounded semantics defect (Rapier per-move grounded is not a persistent ground state for zero-translation frames), surfaced as a test boundary flake. Not a fall-through/collision bug (feet never move, fell_at=None in all runs).

## Fix (sim layer, minimal)
- File: crates/fo3_physics/src/rapier/character.rs, RapierCharacterController::step_move.
- When move_shape reports not grounded AND desired translation < 1e-5 (the case Rapier skips detection), probe straight down with a shape cast limited to Rapier's own grounded prediction distance (offset*1.1) and Rapier's own normal test (normal.z >= 1e-3); if it hits, is_grounded=true. No position change, no downward bias, no snap movement — detection only, same criteria Rapier applies on moving frames.

## Verification (fixed code)
- fix1/fix2/fix3 (19:50-19:57): target test single, 3 consecutive PASS (each "1 passed", runtime sim end grounded=true). First attempt failed to compile (ShapeCastOptions path + private eval) — fixed, see commits.
- Final confirmation on CRLF-normalized final bytes (20:01-20:06): cargo test -p fo3_physics = all ok (PHYSICS_EXIT=0); all 15 playercam_probe tests ok incl. runtime_sim (4th consecutive pass), probe_megaton_grounding, probe_megaton_streamer_cycle, probe_collision_census_full (PROBES_EXIT=0).
- Local commits in snapshot repo (A:\tmp\fix-playercam\src, no push): 7d055ee (fix) + 26b8006 (compile fix). Patch: ~/workspace/openfallout3/fix-playercam/fix.patch (+35 lines, one file).
- schtasks FixPcPrep/FixPcRun1/FixPcFix3/FixPcFinal all deleted after use.
- Disk end: A free 34.37 GB / C free 32.98 GB (start C 31.06 / A 39.41 at lane start; prep-time A 37.31). Floor 30 GB respected throughout. Mem peak ~51% (during diag1, concurrent with CYCLE7).
- Repro distribution summary (unmodified code): CYCLE5 pass, CYCLE6 FAIL, diag1 pass => 1 fail / 3 runs (~50% parity flake as analyzed). Fixed code: 4/4 pass.
- CYCLE7 note: it was running concurrently (started 19:24); this lane did not touch its tree. Its status.txt was gone by 19:50 (its own lane's cleanup, presumably after completion) — not verified by this lane.
- State: DONE. Integration of the patch into int6 is the parent/coordinator's step (this lane does not edit int6).

## Progress
- [x] PC check + source read
- [x] Snapshot created: A:\tmp\fix-playercam\src (git archive HEAD afbe5b2, mtime reset 2020-01-01, prep via schtasks FixPcPrep session0). Disk at prep: A free 37.31 GB / C free 31.06 GB.
- [x] Instrumented run diag1 (19:30-19:37, EXIT=0): oscillation confirmed. Mem peak ~51%, A free after 32.2 GB / C free 32.99 GB.
- [x] Apply fix in clone, commit locally, verify 3x consecutive pass (+ final full-probe/physics regression run)
