# S2-W1-SLOPE lane status

Worktree: A:\Project\openfo3-s2-w03 (branch port/s2-w03) @ 2413b32, clean.
Machine: VM (editing/static only) + PC file transfer via ssh-pc.sh. NO builds/tests in this lane.

## Process update acknowledgement (2026-12-04, coordinator)
Acknowledged: draft from the f3_decomp C++ source as PRIMARY source
(byte-verified 63,681/63,682 functions), ledger traces as check, binary as
arbiter. Applied: the movement-util and on-ground state bodies were read
directly in f3_decomp (f3blk_00a00000_o2.cpp movement util;
f3blk_00960000_od.cpp on-ground state; f3blk_00900000_o2.cpp world-info
ctor for gravity) and the Rust below is a translation of those bodies.
Naming rule absolute: no decompiler identifiers in port code/comments.

## Canon sources read
- Movement util body: f3_decomp src/f3staging/f3blk_00a00000_o2.cpp
  (surface frame from forward x up, third axis = surface normal;
  relative = current - surface velocity, rotated into frame;
  diff = desired - relative; clamp when |diff|^2 * gain > maxDelta^2
  to maxDelta/gain; relative += gain * diff; rotate back + surface vel;
  early return, output untouched, when |forward x up|^2 < 1.192092896e-07).
- On-ground state body: f3blk_00960000_od.cpp (gain 1.0, desired Z zeroed
  in normal mode, max velocity delta 500.0, Z restored from pre-call
  current velocity after the util call).
- Gravity default: world-info ctor, f3blk_00900000_o2.cpp: gravity set to
  (0, -9.8, 0) Y-up (Havok metres/s^2). Cross-check: audit G025 summary
  (AUDIT-STATUS.md) records the same -9.8 Y-up default. No game-side
  override found in the searched bshavok/decomp sources.
  Port conversion (already documented in world.rs): 1 game unit approx
  0.014 m, so -9.8 m/s^2 = -700 units/s^2 in the port's Z-up frame.

## Work log
- 23:41 read brief template, RULES, wave-1 slot, DOORSLOPE diag (slope half).
- Read port character.rs / world.rs / controller.rs / lib.rs from w03.
- Drafting edits in step2-scratch-slope/, then scp + local commit.

## Open items (UNDECIDED in canon evidence — no constants invented)
- Numeric maximum slope angle (support SUPPORTED/SLIDING classification):
  construction-site probe still pending (diag D-B2).
- Effective step height (diag D-B3): no canon parameter exists in read code.
- On-ground post-util up-vector acceleration term (actor fields unmapped
  in the port) and in-air util factor: not ported; see final report.

## COMPLETE — commit ee2ca16 (branch port/s2-w03, local only, no push)
Files: fo3_physics rapier/character.rs, rapier/world.rs, rapier/mod.rs,
lib.rs; fo3_viewer controller.rs, playercam_probe.rs.
(+178 / -32 across 6 files; git-verified on the PC, tree clean after commit.)
Enters the coordinator verification queue (build+test+re-audit) — lane does not wait.
Open items: numeric max slope angle (D-B2), effective step height (D-B3),
on-ground post-util up-acceleration term (actor fields unmapped),
in-air util factor (function unread), surface velocity always zero in port
(no moving-support data). See final report to parent for details.
