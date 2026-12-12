# S2-V-CAMERA status — verification of S2-W1-CAMERA commit ee5848e

Lane: S2-V-CAMERA (verification semaphore slot 1 of 3). Worktree
A:\Project\openfo3-s2-w01, branch port/s2-w01, commit
ee5848e4271bd388be5bc9e1cf8ae504c7e74452. Verified 2026-12-04 ~23:50-2026-12-05 JST.
Scope: INVERT-DIAG verdicts V1 / V3 / V5 only (V2 already matching, V4 bridge
correct, V6 out of scope — separate queued item). These are playtest-diagnosis
verdicts pinned to f3_decomp source in INVERT-DIAG-STATUS.md, not ledger
function rows; the PASS scope is exactly those three verdicts.

## 1. Independent element re-audit (done FIRST, before any build) — PASS

Diff read via `git show ee5848e` on the PC worktree (5 files,
crates/fo3_viewer/src, +28/-11), checked element-by-element against
INVERT-DIAG-STATUS.md pinned conventions (original: theta += dx*sens;
psi = PI/2 - theta; SetZRotV(rz) direct; heading law (sin theta, cos theta)).

- **V1 mouse yaw (app/handler.rs) — MATCH.** Yaw delta negated at the
  device-event call: `rotate(-(dx as f32) * MOUSE_SENSITIVITY, dy * ...)`.
  Sensitivity constant unchanged at 0.0018 (= owner's fMouseSensitivity).
  Sign chain: rotate does yaw += delta, so psi -= dx*sens, i.e.
  theta += dx*sens as canon requires (mouse right = turn right).
- **V1/V2 pitch (app/handler.rs) — NOT ALTERED, as required.** Pitch argument
  is byte-identical in effect to pre-fix (`dy as f32 * MOUSE_SENSITIVITY`,
  same sign); camera.rs rotate()/clamp untouched by the diff. V2 stays matching.
- **V3 spawn/teleport/door (psi = FRAC_PI_2 - rz) — MATCH at all 3 sites,
  both camera fields each:**
  - app/init.rs (NewGame): `FRAC_PI_2 - PI` for marker rz=PI (marker
    0x00039562); the single `initial_yaw` value feeds BOTH
    controller.camera.yaw and controller.player_camera.yaw, and
    build_player_actor receives controller.player_camera.yaw (converted).
  - action/teleport.rs (MoveTo): `dest_yaw = FRAC_PI_2 - rot.z` assigned to
    BOTH player_camera.yaw and camera.yaw. (Pitch untouched at this site —
    pre-existing behaviour, not part of the V3 verdict.)
  - action/door.rs: `dest_yaw = FRAC_PI_2 - tp.dest_rot[2]` assigned to BOTH
    player_camera.yaw and camera.yaw (pitch reset to 0.0 preserved), AND the
    build_player_actor spawn_yaw argument changed from raw tp.dest_rot[2] to
    dest_yaw — correct, since that argument is the port camera yaw consumed
    by the V4 bridge rotation_z(psi - PI/2) in player/actor.rs.
- **V5 walking NPC (app/update.rs) — MATCH.** Exactly the diagnosis's first
  minimal-fix form: `rotation_z(move_dir.y.atan2(move_dir.x) - FRAC_PI_2)`.
  Math re-derived: rotation_z(a) faces a +Y-forward model along
  (-sin a, cos a); with a = atan2(d.y,d.x) - PI/2 this equals d/|d|.
- **No collateral change:** diff touches only the 5 named files;
  player/actor.rs (V4), camera.rs, placed-NPC from_euler_xyz path all
  untouched.

## 2. Scoped build + test (PC, windowless via ssh-pc.sh) — PASS

- Pre-build disk check: A: 129.63 GB free / C: 32.65 GB free (floor 30 GB — OK).
- Env: CARGO_TARGET_DIR=A:\tmp\s2t-w01 (private, A:), CARGO_BUILD_JOBS=6,
  cargo = C:\Users\metal\.cargo\bin\cargo.exe, worktree A:\Project\openfo3-s2-w01.
- `cargo check -p fo3_viewer`: PASS (exit 0, Finished dev profile in 37.09s;
  warnings only, all pre-existing in untouched code).
- `cargo test -p fo3_viewer`: PASS — main suite: 53 passed; 0 failed;
  1 ignored (finished in 327.34s; the long-running entries are the
  pre-existing playercam_probe / streaming_tests real-data probes);
  second suite: 1 passed; 0 failed. Totals: 54 passed, 0 failed, 1 ignored.

## Verdict: verified-PASS (V1 + V3 + V5 scope)

STEP2-STATUS.md per-file state updated accordingly. No code was changed by
this lane; no push.
