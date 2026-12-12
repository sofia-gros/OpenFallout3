# DOOR + SLOPE Diagnosis — Phase 1 (investigation only, NO builds run)

Lane: port/diag-door-slope @ 2413b32 (clone A:\Project\openfo3-diag, created via
`git clone --local --branch port/main` from A:\Project\OpenFallout3, origin
re-pointed at the canonical GitHub URL, identity sofia-gros
<sofiagros4@gmail.com>). Symptoms from the owner's Megaton playtest on the
integrated round-6 build: (A) a door enterable in the original cannot be
entered in the port; (B) the player slows down climbing slopes.

Method (per the owner's method change): correct behaviour is derived from the
decompiled SOURCE of the original's functions — f3_decomp (byte-matching
decompilation of Fallout3.exe v1.7.0.3, VAs resolved via its build/units.json),
cross-checked in the project's Ghidra project — and the divergence list is the
difference between the original's function text and the port's code.

Process note: an execution-risk flag was raised on this lane's clone-setup
command. Posture adopted: no git/build/test commands were run inside the diag
clone after that; port code was read from plain copies
(~/workspace/openfallout3/diag-src/), censuses ran as Python over game data on
the PC. Any later git/build step in this clone needs the manager's go-ahead
relayed first.

---

## Part A — Doors

### A.1 Census (data population)

Script ~/workspace/openfallout3/diag-door-census.py (Python, read-only on game
data, run on the PC); output ~/workspace/openfallout3/diag-door-census.json.
Scope: MegatonWorld (form id 0x00000A74) exterior cells + interiors closed over
XTEL links, expanding only through interior cells = **35 cells, 326 DOOR
placements, 62 distinct models**. Fallout3.esm totals: 319 DOOR bases, 32
WRLDs, 42,410 CELLs.

Population counts (326 doors): XTEL 280 / no-XTEL 46 · XLOC (locked) 40 ·
XESP (enable parent) 17 · initially-disabled flag 5 · XTEL destination
unresolved **0** (every XTEL dest form id resolves to a placed door refr).
NIF classification of all 62 models: **every model has collision**
(bhkCollisionObject/bhkRigidBody) — "the data has no collision for the door"
is REFUTED. 23 of the 326 placements use a model containing a
NiTransformController (see A.3).

### A.2 Original functions read in full (f3_decomp)

1. **FUN_004b7ce0** (`src/f3staging/f3blk_004a0000_o2.cpp`) — the door
   activation processor entry (the FNV twin is named
   TESObjectDOOR::ProcessDoorActivation). Signature:
   `(TESObjectREFR* door, Actor* actor, bool activate, bool movement)`. It
   constructs the lock/teleport info object and delegates to FUN_004b7c70.
2. **FUN_004a9de0 constructor** (0x004a9de0, 159 B, same file) — gathers, from
   the door refr: source cell (the door's parent cell); **destination cell =
   the parent cell of the LINKED door refr**, reached through the door's
   teleport extra data; a copy of the teleport data (destination
   position/rotation, taken from the linked door refr); **the lock's key form**
   (FUN_004f26c0); **the lock level** (FUN_004f27c0); the lock-level global.
   I.e. link resolution in the original is: XTEL dest form id → the placed
   refr object → its parent cell + its position/rotation. There is no
   worldspace fallback.
3. **FUN_004b7c70** (0x004b7c70, 107 B, same file) — the pass gate: if the
   actor is the player and the door carries teleport data, passage is allowed
   at this layer; otherwise it defers to FUN_004aa0f0(actor, …).
4. **FUN_004aa0f0** (0x004aa0f0) — read in full in its "Detector"
   reconstruction (same file). CAUTION: the decomp carries two incompatible
   semantic views of this address; which view is authoritative is UNDECIDED
   (a Ghidra cross-check of this one function is the deciding probe — Phase 2).
   The player lockpick/key routing itself is established project knowledge
   (Phase 11c built the lockpick minigame's data/logic from the original):
   player activation of a locked door checks key possession (the key form the
   constructor above extracts) and otherwise opens the lockpick minigame for
   pickable levels (level < 255); level 255 = key-only.

### A.3 Port mapping and divergence list (port code read from the R6 tree)

Port files read: fo3_viewer action/door.rs, action/teleport.rs,
action/interact.rs, interact.rs, loader/interactable.rs, loader/cell.rs,
loader/physics.rs, types.rs; fo3_esm records/refr.rs, query.rs, reader.rs.

**D-A1 — LOCK class (proven from port code; the headline class).**
`perform_interact` (action/interact.rs) returns early for any locked
door/container/terminal unless `vm.is_unlocked(form_id)`; `unlocked_objects`
is populated ONLY by script Unlock/Lock functions — never by player action.
The viewer contains NO lockpicking path at all (the only "Lockpick" hit in
fo3_viewer is a chargen skill tag, chargen.rs:253) and NEVER checks whether
the player holds the door's key. The original routes player activation of a
locked door to key-check / lockpick (A.2). **Divergence: every XLOC-locked
door is permanently unopenable in the port.** Population in scope: **40 doors
— 33 pickable (level < 255), 7 key-only (level 255)**. Megaton names for the
owner to confirm:
- **MegPlayerHouseDoorRef 0x39b7** — the Megaton player house door, level 255
  key-only, key form id 86500, XTEL present. Even after Lucas Simms gives the
  key, the port never checks possession → the player house can never be
  entered. Prime suspect for the owner's report.
- Megaton house teleport doors, all pickable in the original, all sealed in
  the port: MegLucasMainDoorIntRef 0x3a4f (level 40), Armory door 0x3a6f
  (100), Jericho's 0x3a4b (20), Craterside Supply 0x3a43 (80), Mister Burke's
  0x3a5b (80), Nathan/Manya 0x3a63 (0), Billy Creel's 0x3a3f (20), Lucy
  West's 0x3a53 (20).

**D-A2 — ANIMSTATIC class (proven from port code + census).**
loader/cell.rs diverts any REFR whose NIF yields
`AnimationClip::from_transform_controllers` (fo3_render animation.rs:460 —
Some if the NIF contains ANY NiTransformController) into `animated_statics`,
EXCLUDING it from physics_items: **no collider is built and no RefrBinding
exists**; `RenderScene::add_animated_static` is render-only. Activation focus
is primarily the physics raycast (`find_focused_by_raycast`, interaction
length 180.0); the ray passes through the collider-less door, and the
geometric fallback runs ONLY when the ray hits nothing — indoors something is
virtually always within 180 units behind a door, so these doors are
practically unactivatable; non-teleport ones also cannot animate (no binding
for the open/close animator). The original plays such doors' open/close
animation through the refr's animation graph and they remain solid,
activatable objects (their NIFs all carry collision — A.1). Population:
**23 placements**, dominated by **ShackExitDoorReg01** — the standard Megaton
shack interior door — in Lucas Simms' house (0x3ed6, 0x3ed7), Children of Atom
(0x3d17), Clinic (0x3cfb), Brass Lantern (0x3f4d), Moriarty's Saloon (0x3c90,
0x3c93, 0x3f8d, 0x3f8e, 0x3c92, 0x3c94 — two of them also LOCKED: rent room
level 40, office level 7), Water Processing Plant (0x3e24), Common House
(0x4362), Player House interior (0x7b279); plus fence gates (Evergreen Mills
0x687ec/0x7d376, slave-pen doors 0x2916b/0x2900b — also locked level 50,
Outcast fence 0x3d232) and the Enclave main entrance 0x89b16. Note the
physical symptom differs from the owner's wording: with no collider the
player can also walk THROUGH the closed visual door; both symptoms are the
same missing-collider/missing-binding defect.

**D-A3 — Destination-resolution fallback (proven from port code; severity
unproven).** handle_door_transition (action/door.rs) resolves the destination
by opening **only Fallout3.esm** and calling find_cell_containing_refr on the
XTEL dest; on ANY failure it silently falls back to
`ViewerTarget::World("Wasteland", grid from dest position)` — a wrong-cell
teleport (e.g. a Megaton interior exit would dump the player into the
Wasteland worldspace). The original has no such fallback (A.2 item 2:
destination = linked refr's parent cell). XTEL parsing itself (refr.rs
SUB_XTEL) is correct, and the census found 0 unresolved dest ids, so whether
this fallback ever fires for the Megaton population is UNDECIDED — deciding
probe (Phase 2, needs a build slot): a probe binary running
find_cell_containing_refr over all 280 XTEL dests in scope.

**D-A4 — Opposite-direction divergences (recorded, not the owner's symptom).**
XESP enable-parent and the initially-disabled record flag (0x800) are ignored
by the port loader (17 + 5 placements in scope): refs the original treats as
disabled are placed and interactable in the port.

**D-A5 — Interactable existence gate (proven from port code).**
try_resolve_interactable runs only for REFRs with a non-empty model in
model_map that pass is_editor_marker_or_effect (types.rs:70 — edid/model
containing "marker"/"glow"/"lightbeam" or model under effects\ are excluded);
physics-only REFRs get no interactable. No door in the census population was
shown to fall in this class; recorded for completeness.

### A.4 Door verdict

The failing population is pinned to two proven classes: **D-A1 (40 locked
doors, incl. the Megaton player house)** and **D-A2 (23 transform-controller
doors, incl. nearly every Megaton interior shack door)**. Either matches
"本家では入れるのにこのプロジェクトでは入れないドア"; D-A1's player-house
door is the single most likely instance. D-A3 is a proven code divergence
with unproven incidence (probe defined).

---

## Part B — Slopes

### B.1 Original functions read in full

1. **hkpCharacterMovementUtil::FUN_00a062a0** (0x00a062a0, 1,153 B;
   `src/f3staging/f3blk_00a00000_o2.cpp`) — THE velocity function. Input
   struct hkpMovementUtilInput { m_gain; m_forward; m_up; m_surfaceNormal;
   m_currentVelocity; m_desiredVelocity; m_maxVelocityDelta;
   m_surfaceVelocity }. Body: builds a surface frame whose **third axis is
   the surface normal** (tangent = normalize(binorm × surfaceNormal),
   binorm = normalize(forward × up) recomputed against the normal);
   transforms (currentVelocity − surfaceVelocity) INTO that frame; computes
   diff = desiredVelocity − relative; if |diff|²·gain > maxDelta², clamps
   diff to maxDelta/gain; relative += gain·diff; transforms back and adds
   surfaceVelocity. With gain = 1.0 and no clamp, **the output velocity IS
   the desired velocity re-expressed in the surface frame** — i.e. the
   desired (horizontal, GMST-speed) velocity is rotated onto the slope
   plane, preserving its full magnitude along the surface.
2. **bhkCharacterStateOnGround process, FUN_0096c050** (0x0096c050, 877 B;
   `src/f3staging/f3blk_00960000_od.cpp`; identity cross-checked in Ghidra:
   the class descriptor record at 0x00E7C724, getType slot → FUN_00887da0
   returns 0 = OnGround; the +0x20 slot = this function). Behaviour: if the
   actor is not on the ground it zeroes vertical velocity (state flag),
   switches state to InAir (state id 2) and delegates to the current state's
   process. Otherwise it builds the util input: gain = **1.0**, forward =
   actor v370, up = actor v360, surfaceNormal = actor v2d0, currentVelocity
   = actor v390, **desiredVelocity = (f344, f340, 0)** — the input direction
   × speed with Z zeroed (unless flag bit 11, the flying/swimming mode, is
   set, when the stored Z is used), **maxVelocityDelta = DAT_00dc2148 =
   500.0** (read from Fallout3.exe itself by diag-read-dat.py — at walking
   speeds the clamp never engages), surfaceVelocity = actor v320. After the
   util call, in the normal (non-bit-11) mode it **restores the Z component
   of velocity from the pre-util value** (`v390(2) = input.m40(2)`) — the
   vertical channel (gravity/jump) is independent of the surface-frame
   rotation — and adds a small acceleration along the actor node's up
   vector scaled by f3d8·0.5·unk3f4 × f388.
3. **bhkCharacterStateInAir process, FUN_0096b630** (0x0096b630, 960 B;
   `src/f3staging/f3blk_00960000_o2.cpp`; descriptor at 0x00E7C6A4, getType →
   FUN_00802330 returns 2). On landing (on-ground flag) it switches to state
   0. In air it calls the same util with up = surfaceNormal = the stored
   normal, factor = speed·FUN_00f79acc + DAT_010f2e88 (≈ 0 — DAT_010f2e88
   measured ≈ −4.2e-11, i.e. the air-control factor is essentially the
   speed-scaled term), then **strips the normal component from the result
   and restores the input velocity's normal component** — the same
   "normal channel preserved" pattern as OnGround's Z restore.
4. **hkpCharacterContext::Initialize FUN_00ca9580** and **update
   FUN_00ca96a0** (`src/havok/.../hkpcharactercontext.cpp`, read in full):
   context fields 20.0 (character width) / 625.0 / gain 1.0; update copies
   input velocity to output, runs the current state's update, then an
   optional surface-friction clamp and gain blend.
5. **hkpCharacterProxy::checkSupport FUN_00cae900 + constraint filter
   FUN_00cadca0** (`src/havok/.../hkpcharacterproxy.cpp`): support is
   classified SUPPORTED / SLIDING / UNSUPPORTED by running the constraint
   solver over the contact manifold and comparing the solved velocity
   against the input direction (cosSqr vs m_fMaximumSlopeAngle² → SLIDING);
   the filter keeps surface constraints whose vertical component lies
   between 0.01 and maxSlopeCos.

### B.2 Port mapping (fo3_viewer controller.rs + fo3_physics rapier/character.rs)

The port builds `desired_translation = (planar horizontal velocity +
vertical_velocity)·dt` — horizontal velocity purely planar at GMST speeds
(walk 77 / run 308 / sneak 43.89), vertical_velocity = −10 while grounded
(ground snap), +350 jump, gravity −980 airborne — and executes it with
Rapier `KinematicCharacterController::move_shape`: up = +Z, offset 0.1,
autostep max_height 20 / min_width 10, **max_slope_climb_angle = 45°,
min_slope_slide_angle = 46°, snap_to_ground = 5.0**, capsule half_height 44
/ radius 20. Rapier's slide **projects the remaining displacement onto each
contact plane**.

### B.3 Slope divergence list

**D-B1 — the speed bleed (the owner's symptom; mechanism proven on both
sides).** Original: velocity is set in the surface frame (B.1.1/B.1.2), so
along-slope speed = the full desired speed S; horizontal progress =
S·cos θ; the motion rises with the slope. Port: plane projection of a
horizontal displacement d gives along-slope displacement |d|·cos θ and
horizontal progress |d|·cos²θ. **The port's along-slope speed is cos θ ×
the original's** (θ=30° → 0.87×, θ=45° → 0.71×), before second-order
losses: Rapier re-projects at every contact iteration within the step, and
the port's desired translation also carries the −10 downward component,
whose into-slope part is projected away through the same math. PLAYERCAM
verified the GMST speeds on flat ground only; the divergence is purely in
the slope redirection, exactly matching "坂を登ると速度が低下する".

**D-B2 — slope limit semantics.** Port: max_slope_climb_angle = 45° is a
hard wall (steeper = cannot climb at all) and min_slope_slide_angle = 46°
triggers sliding. Original: the proxy classifies support by its
m_fMaximumSlopeAngle (SUPPORTED vs SLIDING) and the solver still moves the
character while SLIDING; there is no 45°/46° pair in the read code. **The
numeric value the game sets for m_fMaximumSlopeAngle is UNDECIDED** — it is
assigned in the bhkCharacterController/proxy construction (not in the
functions read); deciding probe (Phase 2): locate the proxy construction in
`src/f3staging/f3blk_00920000_o2.cpp` / the bhk controller constructor and
read the field written to proxy+0x88, or read the initialised value from a
Ghidra data cross-reference. No value is guessed here.

**D-B3 — step-up.** Port: Rapier autostep max_height 20 / min_width 10 — a
port-chosen parameter pair. Original: no autostep parameter exists in the
read code; stepping emerges from the capsule + constraint solver +
checkSupport manifold handling. Whether the game's effective step height
equals 20 units is UNDECIDED (same construction-site probe as D-B2).

**D-B4 — ground snap.** Port: snap_to_ground = 5.0 plus the constant −10
grounded vertical velocity in the desired translation. Original: the
OnGround process restores the pre-util Z velocity (B.1.2) — there is no
constant downward bias term in the read ground-state code; grounding is
maintained by the proxy's support/solver step. The port's −10 also feeds
D-B1's projection loss.

### B.4 Slope verdict

The original does NOT bleed speed uphill: desired velocity is re-expressed
in the surface frame by hkpCharacterMovementUtil (gain 1.0, delta clamp
500.0), preserving full speed along the slope, with the vertical channel
preserved separately. The port's Rapier plane-projection slide loses a
factor cos θ of along-slope speed (plus re-projection and −10-bias losses)
and imposes a 45° hard climb wall the original's SUPPORTED/SLIDING model
does not have. D-B2/D-B3 numeric parameters remain undecided with named
probes; everything else is pinned from source.

---

## Phase 2 work items (NOT started — awaiting the manager's go-ahead)

1. Door fix: route locked-door activation to key-check + the Phase 11c
   lockpick path (D-A1); stop diverting transform-controller REFRs out of
   physics/bindings (D-A2); remove or correct the Wasteland fallback (D-A3,
   after the find_cell_containing_refr probe over the 280 XTEL dests).
2. Slope fix: replace the projection-slide movement with the original's
   model — desired velocity re-expressed in the surface frame (util
   algorithm B.1.1), Z channel preserved, support classification in place of
   the 45°/46° pair — after extracting the game's max-slope/step parameters
   (D-B2/D-B3 probes) and cross-checking FUN_004aa0f0 in Ghidra (A.2 item 4).
3. All build/test steps wait for a free build slot and the manager's
   go-ahead; no cargo was run in this lane.

## Evidence files

- Census: ~/workspace/openfallout3/diag-door-census.py /
  diag-door-census.json (PC copies in A:\Project\openfo3-re\staging\).
- Ghidra runs: ~/workspace/openfallout3/FindOnGround.java, DumpVtable.java,
  diag-ghidra.bat / diag-ghidra2.bat; outputs diag-onground.txt,
  diag-vtbl-onground.txt, diag-vtbl-inair.txt (PC staging likewise). The
  first Ghidra run failed on a stale project lock (fallout3.lock /
  fallout3.lock~ with no live process); locks removed and the run repeated
  successfully — recorded here because the failed background exec
  (proc_061639111995) belongs to this lane.
- Exe data reads: ~/workspace/openfallout3/diag-read-dat.py
  (DAT_00dc2148 = 500.0; DAT_00e7c748 = 9.14411068, matching the decomp's
  landing constant — cross-validation of the PE reader).
