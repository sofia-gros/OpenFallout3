# S2-V-SLOPE verification status

Target: commit ee2ca16 on A:\Project\openfo3-s2-w03 (branch port/s2-w03)
— S2-W1-SLOPE: canon character-movement utility + gravity unification.
Verifier: S2-V-SLOPE lane (independent re-audit + scoped build/test).
No code fixed by this lane; local reads only, no commits, no pushes.
No execution-risk flag interrupted this lane.

## Source-of-truth note (brief vs actual files)
The brief named ledger-S016.tsv (slope) and ledger-S053.tsv (gravity).
Neither carries these traces (S016 is a different chunk; S053 does not
exist as an S-file). The actual canon traces used, located by VA:
- Movement util FUN_00a062a0: ledger-G030.tsv row 00a062a0.
- On-ground caller FUN_0096c050: ledger-G028.tsv row 0096c050
  (f3blk_00960000_od.cpp), cross-read in f3_decomp
  f3blk_00960000_od.cpp:1521-1577 and f3blk_00a00000_o2.cpp:6380-6413.
- Gravity ctor default: ledger-G025.tsv row 0090a9b0
  (hkpWorldCinfo ctor: gravity.Set(0.0f, -9.8f, 0.0f)).
- maxVelocityDelta DAT_00dc2148 = 500.0: read from Fallout3.exe by the
  DOORSLOPE diagnosis (DOORSLOPE-DIAG-STATUS.md:190-191,311) and the
  .rdata registry (audit/rdata-f004_0-values.txt: 0x00dc2148 -> bytes
  0000fa43 = 500.0f).

## Independent element re-audit

### 1. Movement util (crates/fo3_physics/src/rapier/character.rs,
calculate_character_movement) vs canon FUN_00a062a0 — MATCH, every element
- binorm = forward x up; early return with output untouched when
  |binorm|^2 < 1.192092896e-07 — exact constant and semantics.
- binorm.normalize; tangent = (binorm x surfaceNormal).normalize;
  binorm = (tangent x surfaceNormal).normalize; frame cols
  (tangent, binorm, surfaceNormal) — port reproduces the frame via
  dot products for the inverse rotation and axis recombination for the
  forward rotation, which is element-equivalent for an orthonormal frame.
- relative = currentVelocity - surfaceVelocity, rotated into frame.
- diff = desiredVelocity - relative; clamp condition
  |diff|^2 * gain > maxVelocityDelta^2 (strict >), then
  diff = normalize(diff) * (maxVelocityDelta / gain).
- relative += gain * diff; out = frame * relative + surfaceVelocity.
- Gain: CHARACTER_MOVEMENT_GAIN = 1.0, passed by the grounded caller —
  matches the on-ground canon caller (input gain field = 1.0f). The
  port's old effective gain (no util existed; Rapier planar slide) is
  gone. maxVelocityDelta: CHARACTER_MAX_VELOCITY_DELTA = 500.0 = canon
  DAT_00dc2148 (evidence above).
- Surface velocity: canon util DOES subtract surfaceVelocity before the
  frame rotation and add it back after; the port util does exactly this
  (the brief's "Rapier surface-velocity subtraction ... REMOVED" wording
  does not match either canon or the old port code — no 0.05 tangential
  cap or Rapier-side surface-velocity subtraction exists in the base
  tree (checked 2413b32 character.rs/controller.rs) or in the diff; the
  removed port inventions are the ones in the diff: cos-theta planar
  slide path, 45 deg climb wall, 46 deg slide angle, autostep 20/10,
  snap 5.0, grounded -10 bias). The grounded caller passes
  surface_velocity = ZERO — recorded as the lane's open item (no
  moving-support data in the port), NOT claimed fixed.
- Grounded caller (fo3_viewer controller.rs) vs canon FUN_0096c050:
  desired velocity is planar (horiz_velocity built from z=0 forward/
  right, so desired Z = 0 — canon sets desired Z to 0.0 in the normal
  branch); after the util call the port restores
  new_velocity.z = current_velocity.z — canon restores v390(2) from the
  pre-call current velocity in the same branch. MATCH for the ported
  elements.
- Diff-scope check: the only other movement-path change is new code
  recording the grounded surface normal via a downward ray
  (feet_offset + 1.0) for the next frame's surface frame, and a new
  character_velocity state field. No other behaviour in the movement
  path changed (jump 350.0, fall clamp -1200/500, KCC offset 0.1 all
  unchanged in the diff).

### 2. Gravity — MATCH
- Canon: hkpWorldCinfo ctor sets gravity (0, -9.8, 0) Y-up m/s^2
  (ledger-G025 row 0090a9b0). Port conversion already documented in the
  tree: 1 unit approx 0.014 m, so -9.8 / 0.014 = -700.0 units/s^2
  (scale factor 71.4285714). WORLD_GRAVITY_Z = -700.0 in
  fo3_physics rapier/world.rs, now the single shared constant.
- Former site A (fo3_physics world, already -700.0): now uses the
  constant, value unchanged.
- Former site B (fo3_viewer controller.rs, was -980.0): now
  WORLD_GRAVITY_Z. A third -980 site the lane also fixed:
  playercam_probe.rs simulate_fall (was -980.0, and its grounded
  -10.0 bias -> 0.0, consistent with the controller change).
- Tree-wide grep at ee2ca16: no -980 gravity remains in fo3_physics or
  fo3_viewer (remaining "980" hits are unrelated data in other crates).
- No other numeric constant in the touched files changed (diff read in
  full: only autostep/angles/snap disabled, -10 bias -> 0.0, gravity
  sites, and the new movement util).

### 3. Scope honesty — PASS (no overclaims)
The lane's open items are NOT claimed fixed anywhere in the diff or
comments: max slope angle and step height are commented in code as
undecided in canon evidence (autostep = None; both slope angles set to
90 deg purely to disable the Rapier triggers, with comments stating the
canon values are undecided); the on-ground post-util up-vector
acceleration term (canon FUN_0096c050 tail: up * f3d8*0.5*unk3f4 added
with f388) is absent from the port and not mentioned as done; the
in-air util call is not ported (air path unchanged apart from gravity);
surface velocity is passed as ZERO with the lane report naming it open.
One nuance: the commit subject lists "D-B1/D-B2/D-B3/D-B4" together,
but the code comments and S2-W1-SLOPE-STATUS.md both state explicitly
that D-B2's numeric angle and D-B3's step height remain undecided — no
canon constant is claimed for them.

### 4. Naming rule — PASS
git grep for FUN_ / DAT_ / Cls_ over all 6 touched files at ee2ca16:
zero hits (code and comments). New names are descriptive
(calculate_character_movement, CharacterMovementInput, WORLD_GRAVITY_Z).

## Scoped build + test (PC, windowless, via ssh-pc.sh)
Disk before build: A: 126.46 GB free / C: 32.66 GB free (floor 30 GB — OK).
CARGO_TARGET_DIR=A:\tmp\s2t-w03 (private), CARGO_BUILD_JOBS=6,
cargo = C:\Users\metal\.cargo\bin\cargo.exe, worktree openfo3-s2-w03.
- cargo check -p fo3_physics -p fo3_viewer: PASS (CHECK_EXIT=0;
  warnings only, pre-existing style).
- cargo test -p fo3_physics -p fo3_viewer: PASS — every test binary
  reported "test result: ok": fo3_physics lib 3 passed, cell_unload_test
  1 passed, fo3_viewer main 53 passed / 1 ignored, no_engine_hardcoded
  _game_data_test 1 passed, doc-tests 0. Total 58 passed / 0 failed /
  1 ignored. (The TEST_EXIT=-1 in the run log is the exit code of the
  Select-String filter pipeline, not cargo's; no binary reported a
  failure, error, or panic. The fo3_viewer probe tests are long-running
  real-data probes, ~362 s for that binary, and passed.)

## Verdict: PASS (exact scope)
Verified-PASS for, at commit ee2ca16:
- The canon movement util FUN_00a062a0 (ledger-G030 row 00a062a0) as
  ported in fo3_physics calculate_character_movement — element-exact.
- The grounded-caller elements ported from FUN_0096c050 (ledger-G028
  row 0096c050): gain 1.0, maxVelocityDelta 500.0 (DAT_00dc2148),
  desired Z zeroed, post-call Z restored from the pre-call current
  velocity.
- The gravity unification: canon hkpWorldCinfo ctor default
  (0, -9.8, 0) (ledger-G025 row 0090a9b0) -> WORLD_GRAVITY_Z = -700.0
  shared by fo3_physics world, fo3_viewer controller, and
  playercam_probe (former -980 sites fixed; former -700 site unchanged
  in value).
- DOORSLOPE diagnosis items D-B1 (speed bleed / planar slide removed)
  and D-B4 (snap 5.0 and -10 bias removed), and the removal half of
  D-B2/D-B3 (invented 45/46 deg angles and autostep 20/10 removed).
REMAIN OPEN (not flipped, not claimed): D-B2 numeric max slope angle,
D-B3 effective step height, the on-ground post-util up-vector
acceleration term, the in-air util call, and non-zero surface velocity
(moving supports). The Havok character-controller rows as a whole
(0096c050 and neighbours) remain 関数がない未実装 beyond the ported
elements above — this PASS is scoped to the elements listed, exactly
as the lane recorded them.
