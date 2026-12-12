# INVERT-DIAG — inversion cluster diagnosis (Phase 1: investigation only)

Started 2026-12-04 ~18:41 JST. Source under diagnosis: R6 integrated build,
port/main @ 2413b32, read from the checked-out tree `A:\Project\openfo3-int6`.

## Process note (clone step)

The brief asked for a fresh `git clone --local` + branch `port/diag-inversion`.
The git probe output from the canonical repo was flagged by an execution-risk
check, so the clone/checkout was NOT performed in this phase. Phase 1 is
read-only diagnosis; all evidence below comes from plain file viewing of the
int6 tree (runs nothing). The clone is a Phase 2 setup step — manager to
confirm before the fix lane creates it.

## Owner symptoms (R6 playtest, Megaton / MegatonWorld)

1. Camera (mouse look) controls feel INVERTED.
2. Player facing direction is INVERTED.
3. NPC facing may be inverted too.
4. NEW: large beige angular shapes at the LEFT and RIGHT edges of the
   first-person view, symmetric, framing the screen, moving with the camera
   (screenshot 2026-12-04 18:41). To identify: FP arms actor? TP body parts
   that should be hidden? Other camera-attached geometry? Candidate causes:
   attachment transform, scale, near-plane interaction, side-effect of the
   facing inversion.

PLAYERCAM set spec VALUES from the original (FOV 75/55, sensitivity 0.0018,
speeds, key map) but the SIGN conventions were never arbitrated:
- yaw sign per mouse dx, pitch sign per mouse dy
- actor heading angle -> model rotation sign
- velocity direction derived from heading

## Method (owner directive 2026-12-04 18:51)

Correct behaviour is derived from the decompiled SOURCE of the original's
functions (f3_decomp, byte-matching Fallout3.exe v1.7.0.3; VAs resolved via
its build/units.json), cross-checked in the Ghidra project
`A:\Project\openfo3-re\ghidra\fallout3.gpr`. The divergence list is the
difference between the original's text and the port's text.

## Original functions read IN FULL for this lane

From f3_decomp (local clone @ f5bac1b, read-only):

1. `NiMatrix3::MakeFromEulerAnglesXYZ` = FUN_00a59540
   (src/gamebryo2.2/corelibs/nimain/console/nimatrix3.cpp) — the Euler->matrix
   law. Rx rows [1,0,0]/[0,c,s]/[0,-s,c]; Ry [c,0,-s]/[0,1,0]/[s,0,c];
   Rz [c,s,0]/[-s,c,0]/[0,0,1]; composition M = Rx*(Ry*Rz). Sibling
   FUN_00a59780 = Rz*Ry*Rx with the same axis patterns; decompose
   @fnv 0x00a592c0 (rfYAngle = -asin(m[0][2])).
2. FUN_0056fa00 (src/fallout_shared/tesobjectrefr.cpp:8574-8589) —
   TESObjectREFR rotation-matrix builder: reads Euler floats at
   object +0x24/+0x28/+0x2c, calls FUN_00a59540; actors use the Z angle only.
   NO negation, NO offset anywhere.
3. FUN_00562020 (tesobjectrefr.cpp) — REFR 3D update: node local translation
   from self+0x30, SetLocalRotation(FUN_0056fa00()).
4. FUN_00877260 (src/fallout/misc/main.cpp ~4620-4660) — player
   place/teleport: `_g_thePlayer->SetZRotV(rot.z)`, SetPositionV, then the
   player node gets SetLocalRotation via the same FUN_0056fa00 path
   (main.cpp:4645). The player uses the SAME REFR rotation path as everything.
5. `NiCamera::ScreenPointToRay` @fnv 0x00A703A0 (nicamera.cpp:84ff) — ray
   direction = orientation column 0 + x*column 2 + y*column 1: a Gamebryo
   camera looks along its local +X, up = +Y image, right = +Z image.
   CamLook::SetLookAt (SetCols(-dir, up, right)) is consistent.
6. AimPlayer::FUN_0077b3a0 (src/f3staging/f3blk_00760000_o2.cpp:74939ff,
   4,836 B) — the player's aim/look controller, manual-look branch read in
   full (lines 75240-75420). See verdict 1/2 for the line mapping.
7. Mobile::FUN_00765400 (f3blk_00760000_o2.cpp) — 47 B:
   `SetHeading(GetHeading(false) + delta)` — the yaw adder.
8. FUN_007654d0 (27 B) — `t = f + d; FUN_00765440(t);` — the pitch adder,
   field at this+0x20; getter FUN_00765430 (4 B) returns the same field.
9. C765440::FUN_00765440 (134 B) — pitch setter: clamps to
   [DAT_00e17ca0, DAT_00e17ca4] then writes via FUN_004e8710.
10. FUN_00be8170 (src/f3staging/f3blk_00be0000_o2.cpp, 51 B) — input axis
    getter: axis 1 -> field +0x1B24, axis 2 -> +0x1B28, axis 3 -> +0x1B2C.
11. The mouse device poll in the same unit (line ~13528): previous state
    copied out, then `Poll(); GetDeviceState(20, &m_1b24);` — the 20-byte
    DIMOUSESTATE2 block (lX, lY, lZ, 8 buttons) copied VERBATIM from
    DirectInput, no sign manipulation anywhere in the chain.
12. S0076ef30_Cam::FUN_0076ef30 (f3blk_00760000_o2.cpp:104260ff) — the
    free/debug camera update: an independent second consumer of the same
    settings/axes (corroboration for verdict 1).
13. Setting initializers FUN_00cf8e50 / FUN_00cf8fa0 (src/f3twins/) —
    fMouseSensitivity Setting object at 0x0107BCDC (value at +0x04 =
    0x0107BCE0); bInvertYValues Setting object at 0x0107BCCC (value at +0x04
    = 0x0107BCD0, constructed with default 0).

Binary constants read via Ghidra (DumpFloats.java run 2026-12-04):
DAT_00e17ca0 = -1.5533431 rad, DAT_00e17ca4 = +1.5533431 rad — the original's
pitch clamp is EXACTLY +/-89.0000 degrees.

Ghidra work this lane: FindSetting.java (INI name strings
"fMouseSensitivity:Controls" @ 0x00E18C20, "bInvertYValues:Controls" @
0x00E18D00 -> initializer refs), XrefRange.java (readers of the Setting
value addresses 0x0107BCD0 / 0x0107BCE0 -> FUN_0076ef30, FUN_0077b3a0, INI
loader writers). Scripts + runner .ps1 files are in
~/workspace/openfallout3/invert-diag/ and staged on the PC under
A:\Project\openfo3-re\staging\.

Owner's own FalloutPrefs.ini (PC, OneDrive-redirected My Games\Fallout3):
bInvertYValues=0, fMouseSensitivity=0.0018.

## Pinned conventions of the ORIGINAL (derived from the functions above)

- Heading law: REFR rz = theta => a +Y-forward model faces (sin*theta,
  cos*theta) in world XY. theta=0 -> +Y (north); theta=+90deg -> +X.
  Turning RIGHT = theta increases.
- Mouse: dx = DIMOUSESTATE.lX (positive = mouse right), dy = lY
  (positive = mouse moved toward the user = DOWN). No flips in the device
  layer. Winit's MouseMotion uses the same raw-input convention
  (dx>0 right, dy>0 down), so the device-boundary signs are identical.
- Yaw: theta += dx * fMouseSensitivity (AimPlayer -> FUN_00765400 ->
  SetHeading(heading + delta)). Free camera corroborates:
  m_fYaw += dx * sens, matrix = MakeZRotation(m_fYaw) * MakeXRotation(pitch).
- Pitch: pitchField += dy * fMouseSensitivity * scale, dy negated ONLY if
  bInvertYValues is true (AimPlayer: `if (DAT_0107bccc.boolValue)
  verticalScope9 = -verticalScope9;`). The pitch field is the actor's
  rotation.x consumed by the FUN_0056fa00 matrix law; positive rx tips a
  +Y-forward actor's facing (0,c,-s) i.e. DOWNWARD. So with invert OFF:
  mouse down -> pitch increases -> look DOWN; mouse up -> look UP.
- Pitch clamp: exactly +/-89 degrees.
- Player spawn/teleport: SetZRotV(marker rz) — theta is set DIRECTLY from
  the stored ESM rz (FUN_00877260).

## The port's conventions (R6 tree, A:\Project\openfo3-int6)

- Port camera yaw psi: forward = (cos psi, sin psi) (camera.rs:210-217
  forward_vector; right = fwd x Z; FP view = look_to_rh(eye, forward, +Z)).
- Bridge between the conventions: psi = PI/2 - theta, so d(psi) = -d(theta).
- Mouse input: handler.rs:152-163, winit MouseMotion (dx, dy) ->
  player_camera.rotate(dx*0.0018, dy*0.0018); camera.rs:129-145 rotate():
  yaw += delta_yaw; pitch -= delta_pitch; pitch clamp +/-89deg.
- Statics + placed actors: NiTransform::from_euler_xyz
  (fo3_gamebryo_core/src/lib.rs:41-71) reproduces FUN_00a59540 exactly
  (maps +X->(cos, -sin), +Y->(sin, cos) for Z); placed NPCs go through it
  (loader/cell.rs:169, loader/actor.rs try_resolve_actor).

## VERDICTS

### V1. Mouse yaw — INVERTED in the port. [source-pinned]
Original: theta += dx*sens (mouse right -> heading theta increases ->
facing rotates from +Y toward +X = turn RIGHT).
Port: psi += dx*sens; with psi = PI/2 - theta this is theta -= dx*sens
(mouse right -> view turns LEFT; geometrically inside the port's own chain,
forward rotates from +X toward +Y).
Minimal fix: negate the yaw delta where mouse input is applied
(handler.rs rotate call, or PlayerCamera::rotate's yaw term): psi -= dx*sens.
Pitch term unchanged (see V2).

### V2. Mouse pitch — MATCHES the original. [source-pinned]
Original (invert off, owner's config): mouse down (dy>0) -> pitch field
increases -> look down; mouse up -> look up.
Port: mouse down -> rotate(dy*sens) -> pitch -= dy*sens -> forward z =
sin(pitch) decreases -> look down; mouse up -> look up. Same composite
behaviour. The owner's "controls inverted" report is fully explained by
V1 alone (plus V3 at every spawn). Port pitch clamp +/-89deg vs the
original's exact +/-89.0000deg — numerically equivalent for play.

### V3. Spawn / teleport / door facing — WRONG (reflection error). [source-pinned]
Port assigns raw ESM rz to psi: init.rs:169-237 (NewGame start marker
0x00039562 rz=PI used raw), action/door.rs:105-107
(player_camera.yaw = tp.dest_rot[2]), action/teleport.rs:32-33 (rot.z).
Original sets theta := rz directly (FUN_00877260 SetZRotV). Port forward
becomes (cos rz, sin rz) vs the original's (sin rz, cos rz) — mirror
images; error is 90deg at rz=0/PI, 180deg at rz=3PI/4. This is the
concrete "player facing inverted" mechanism at every door/marker entry.
Minimal fix: psi = PI/2 - rz at all three sites.

### V4. Player model rotation — NOT itself flipped. [source-pinned]
player/actor.rs (~line 176): model rotation = rotation_z(psi - PI/2),
which maps the +Y-forward model onto the camera forward exactly; the
original applies Rz(theta) with no offset (FUN_0056fa00). The port's
bridge is correct GIVEN psi; the errors are in how psi is produced
(V1, V3). No change needed here.

### V5. NPC facing — placed NPCs CORRECT; walking NPCs WRONG by 90deg CCW.
Placed: from_euler_xyz path = FUN_00a59540 exactly (see above) — the
owner's suspicion does not hold for standing NPCs.
Walking: app/update.rs:660 sets
actor.world_transform.rotation = Mat3::from_rotation_z(atan2(dir.y, dir.x))
where the original's heading for travel direction d is
theta = atan2(d.x, d.y) rendered via Rz(theta) (facing (sin, cos) law).
Net port result: the model faces (-d.y, d.x) — 90deg CCW from travel.
The code uses the port-camera angle of d directly as a glam rotation_z
angle; for a +Y-forward model, rotation_z(a) faces (-sin a, cos a), so
the correct angle is a = atan2(d.y, d.x) - PI/2 = -theta_d.
Minimal fix (any one form; Phase 2 verifies against the others):
rotation_z(atan2(dir.y, dir.x) - PI/2), or rotation_z(-atan2(dir.x,
dir.y)), or the from_euler_xyz(0, 0, atan2(dir.x, dir.y)) rotation,
which already encodes the correct law (maps +Y -> (sin, cos) = d).

### V6. Beige shapes at screen edges — the FP arms actor's own geometry,
### mis-anchored at the camera eye. NOT the facing inversion, NOT world geometry.
player/actor.rs build_player_actor (~line 380ff) attaches to the
_1stperson skeleton actor: 1stpersonarms.nif, _male\righthand.nif,
_male\lefthand.nif, armor\vaultsuit\m\1stpersonoutfit.nif AND the full
third-person armor\vaultsuit\m\outfit.nif. ALL of that actor's meshes are
in first_person_mesh_indices and forced visible in FP mode
(apply_mesh_visibility). Defects:
(a) The actor root is placed AT the camera eye (world_transform.translation
    = camera_eye, player/actor.rs first_person_arms_rotation area ~line
    230) instead of at the actor origin with the camera at the Camera1st
    node — so bind-pose body geometry surrounds the eye.
(b) Bones missing from the _1stperson skeleton fall back to
    Mat4::IDENTITY in GpuBonePalette::update (fo3_render/src/gpu_skin.rs:
    127-152), so out-of-skeleton body vertices render in bind pose around
    the eye.
(c) Near plane = 5 (INI fNearDistance) clips that geometry into the large
    symmetric slabs in the screenshot; yaw+pitch coupling makes them track
    the camera.
Which meshes dominate (outfit vs arms) is not isolated — a Phase 2 probe
can toggle parts. Pre-existing named seam: the original renders FP arms
in a separate 55deg-FOV pass (fDefault1stPersonFOV=55); the port's
single-pass renderer cannot yet (PLAYERCAM seam; the FP-arms pass
implementation is a separate queued item — V6's anchor/visibility defects
are fixable independently of that pass).

## Phase 1 status: COMPLETE. All six verdicts pinned to original source.
No cargo run, no clone created (see process note). Phase 2 (clone + fixes
V1/V3/V5 + V6 anchor/visibility + build + verify) awaits the manager's
go-ahead and a free build slot.
