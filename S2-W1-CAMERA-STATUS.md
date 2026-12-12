# S2-W1-CAMERA status
Started 2026-12-04 23:40 JST. Worktree A:\Project\openfo3-s2-w01 (port/s2-w01 @ 2413b32).
Scope: V1 mouse yaw sign, V3 spawn/teleport/door facing (3 sites), V5 walking-NPC facing. No builds/tests.

COMPLETE 2026-12-04 23:52 JST — local commit ee5848e (5 files, +28/-11), tree clean, no push.
- V1: app/handler.rs device_event — yaw delta negated (-(dx)*0.0018); pitch unchanged (V2 already matched).
- V3: psi = FRAC_PI_2 - rz at app/init.rs (NewGame marker rz=PI -> psi=-PI/2),
  action/teleport.rs (MoveTo rot.z), action/door.rs (dest_rot[2], incl. the
  build_player_actor spawn_yaw argument, which takes the port camera yaw).
- V5: app/update.rs walking NPC — rotation_z(atan2(dir.y, dir.x) - FRAC_PI_2).
Canon basis: INVERT-DIAG-STATUS.md verdicts V1/V3/V5, derived from full
f3_decomp bodies (aim/look controller, heading adder, Euler->matrix law,
player place/teleport). Process update (draft-from-decomp) acknowledged.
Out of scope per assignment: V2 (already matching), V4 (bridge correct),
V6 (FP arms anchor/visibility — separate queued item).
Entered coordinator verification queue on completion.
