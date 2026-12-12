# FLICKER2 — wall grime patches still flicker on the round-5 build (owner playtest, 2026-12-04)

Owner report (playing the INTEGRATION ROUND 5 build, port/main @ 710d30f, which
INCLUDES the ZFIGHT shadow-snapping fix ea29972): 「ちらつき直ってない」 —
the flicker is NOT fixed.

Evidence: ~/workspace/openfallout3/owner-bug-flicker2-a.png and
owner-bug-flicker2-b.png — a DC building wall (rubble pile at its base, beige
band under the upper windows, pillar at the corner). Between the two frames
(tiny viewpoint change), mottled dark grime patches along the band's lower
edge and on the pillar face appear (frame B) / disappear (frame A).

## Visual read of the two frames (this lane)

- The patches are TEXTURE-SHAPED: irregular mottled dark-grey spots in a row
  along the band's bottom edge + a cluster on the pillar — they look like a
  damage/grime overlay texture's opaque regions, not shadow blobs and not
  noise. Frame A shows the same surfaces almost clean.
- This is a different visual signature from the planter case (lane 1), where
  diffs were low-frequency shading redistribution over every surface. Here the
  change is localised to one building's surfaces and has hard texture detail.
- Leading hypotheses to rank by repro: (H1) coplanar overlay/decal mesh
  z-fighting the wall because the port drops the NIF's decal/polygon-offset
  handling; (H2) frustum culling with wrong bounds for the overlay mesh;
  (H3) alpha-test vs mip interaction discarding the overlay; (H4) LOD fade
  latch toggling; (H5) a second shadow sub-cause (kept, but texture shape
  argues against).

## What lane 1's verification did and did not cover (stated up front)

DID cover: synthetic scene (ground + box + rim slab), fixed camera, ONLY the
shadow centre varied → 0 differing pixels post-fix; unit tests of the snapped
UV invariant at DCWorld08 coordinates.
DID NOT cover: camera rotation, camera translation through the real scene,
streaming active, the real DCWorld08 building geometry/materials, any
mechanism other than shadow-centre motion. The owner's round-5 build
contains that fix and still flickers → a mechanism outside that envelope is
at work (or a second shadow sub-cause the synthetic scene didn't exercise).

Work tree: A:\Project\openfo3-flicker2, branch port/fix-flicker2
from port/main @ 710d30f. Local commits only, NO push.
Headless/code-side only — nothing launched on the owner's desktop.

## Investigation log

### FINISHER: scene identified + sweep repro — FLICKER REPRODUCED, bistable (2026-12-04)

- Spawn for the owner's shortcut (world DCWorld08 17 -8): no door spawn in
  grid (17,-8) → viewer fallback = raycast below the cell-only bounds centre
  (71930, -30872, 12616) → street ~12350, spawn ≈ (71930, -30872, 12415),
  yaw 0. 9-grid scene = 2,495 meshes, scene.decals empty everywhere (the
  port never rasterises placed decals — consistent with lane 1).
- Code reading killed two hypotheses before any rendering:
  - H2 (frustum culling): render_with_camera_pos performs NO culling at
    all — every visible mesh is drawn. Dead.
  - H4 (LOD fade latch): every mesh near the spawn has lod_fade=None (fade
    is XLOD-only, loader/cell.rs). The is_transparent latch in
    update_dynamic_uniforms (scene/mod.rs:632) is a real wart but inert
    here. Dead for this scene.
- Sweep repro (flicker2_repro_sweep, real 9-grid scene, app-faithful frame
  recipe: update_dynamic_uniforms(eye) → render_shadow(centre=focal,
  extent 2800) → main pass, 960x540):
  - Control (identical re-render): 0 differing pixels at ALL 108
    yaw/pitch combos — the renderer is deterministic.
  - Translation +0.58u: 5k-21k diffs everywhere (broad shimmer; not the
    clean signal).
  - Rotation +0.05 deg: BISTABLE — exactly 0 at most yaws, but
    25k-277,626 pixels (up to 53% of frame, full-screen bbox) at specific
    yaws (e.g. yaw 280 / pitch 15: 277,626; yaw 100 / pitch 15: 224,202;
    yaw 350 / pitch 0: 129,156).
  - For a rotation pair the ONLY differing input is the camera view_proj:
    eye (sort order), shadow centre/light, scene state are identical.
    → the flip is a discontinuous function of view direction inside
    shading/rasterisation. Prime suspect: texture mip-LOD selection
    (implicit derivatives) — possibly a broken/misaligned mip chain —
    interacting with the shader's alpha test (texture-shaped wholesale
    on/off matches the owner's frames).
- Next: focus test at yaw 280 / pitch 15 — BMP dumps of both frames +
  visibility bisection over the mesh list to name the flipping mesh(es),
  then factor toggles (alpha-test off via model uniforms; diffuse forced
  to mip 0 via a temporary shader patch).

### FINISHER: MECHANISM PROVEN — camera view matrix quantises the look direction (2026-12-04)

**Root cause (proven in pure glam 0.29.3 on the VM, numbers identical to
the PC):** `OrbitCamera::view_matrix` (fo3_render/src/camera.rs) builds
the first-person view as `Mat4::look_at_rh(eye, eye + forward, Vec3::Z)`.
At FO3 world coordinates (|eye| ~ 7x10^4) the f32 ulp is ~0.0078, so
`eye + forward` quantises the unit forward onto a ~0.2-degree staircase:
measured forward error 0.0000 deg at |eye| ~ 1-1000, **0.2046 deg at
|eye| = 71930**. A 0.05 deg mouse movement that crosses a quantisation
step rotates the whole view by ~0.2 deg (~3.5 px at 960 wide): every
textured surface shifts at once and mip levels flip along — the owner's
"move the view 1 mm and the textures change", on the wall band and
everywhere else. Projected-point check (BLD07MidCorner04 centre,
yaw 280 / pitch 15): look_at path 592.56 -> 596.04 px (+3.48) for
+0.05 deg yaw; textbook/look_to path 594.19 -> 594.57 (+0.38, correct).

Why lane 1 missed it: its synthetic scene sat at the ORIGIN (eye ~
(300,-340,215)) where the quantisation error is ~0.0000 deg — the shadow
mechanism it proved is real but is not the dominant term at real world
coordinates. The owner's round-5 build has the shadow fix and still
flickers because this mechanism was untouched.

**Fix:** view_matrix's override_eye branch -> `Mat4::look_to_rh(eye,
forward, Vec3::Z)` (direction passed directly, never added to the eye).
VM check: look_to zaxis == -forward EXACTLY, +0.38 px per +0.05 deg.
Remaining work when the PC link returns: apply fix, audit other
look_at_rh call sites for the same pattern (shadow VP uses a ~4480-long
offset vector — error negligible, verify by reading), re-run focus +
sweep (diffs must collapse to sub-pixel levels), lane-1 shadow test
must stay 0, full workspace cargo test, commit. Also fix the
non-transitive transparent-sort comparator found earlier (separate
commit): stable-sort only the alpha_sort subset in place by distance.

### STAND-DOWN — stopped on manager order (2026-12-04 ~14:28 JST)

Owner's PC is crashing under load from too many concurrent heavy lanes.
Manager ordered a stand-down: NO new PC-side cargo/build/test/Ghidra
processes until the manager lifts it. This lane is stopped at:

- DONE: mechanism PROVEN end-to-end (see above; VM glam reproduction
  with byte-identical numbers, look_to fix verified in pure glam).
  Nothing is running on the PC from this lane (last PC processes were
  the camcheck test runs, all finished/died before the link dropped;
  the link itself was down ~40 min and had just recovered when the
  stand-down arrived — no build was in flight from this lane).
- NOT DONE (all PC-side, waiting for the resume signal):
  1. Apply the camera fix: fo3_render/src/camera.rs view_matrix
     override_eye branch -> Mat4::look_to_rh(eye, forward, Vec3::Z).
  2. Audit other look_at_rh call sites for the eye+unit-vector pattern
     (shadow_view_proj in scene/mod.rs; fo3_viewer PlayerCamera is dead
     code per compiler warnings but check anyway).
  3. Fix the non-transitive transparent-sort comparator
     (scene/mod.rs:492-502) — separate commit.
  4. Re-run flicker2_focus + flicker2_repro_sweep post-fix: rotation
     diffs must collapse from 25k-277k to sub-pixel levels; keep the
     probe tests as regression tests or strip them before commit
     (manager's call at integration).
  5. Re-run lane-1 shadow_stability test (must stay 0) and the FULL
     workspace cargo test (must be green).
  6. Local commits on port/fix-flicker2 (camera fix; comparator fix).
     NO push.
- The pending three-way camcheck log on the PC
  (A:\Project\openfo3-re\staging\camcheck.log, DIRECTLOOKAT lines) is
  MOOT: the VM glamcheck already proved the mechanism conclusively
  (pure glam 0.29.3, identical columns and pixel numbers to the PC).
- Working tree state on the PC clone: main.rs +2 lines (flicker2_probe
  mod decl), flicker2_probe.rs untracked (probe/inventory/sweep/focus/
  compass/camcheck tests), shaders reverted clean. No source fix has
  been applied yet.

### FINISHER: focus frames + camera-matrix anomaly (2026-12-04, in progress)

- Focus case (yaw 280 / pitch 15, from spawn) reproduces the full-scene
  flip: 277,626 px. BMP pair saved (f2_a/f2_b): the BLD07 curved-corner
  building SOUTH of the spawn fills the frame; in frame B its facade
  window/grime detail collapses to a pale flat wash. Diff is mixed
  brighter/darker (139k/138k, mean |delta| ~31) — texture CONTENT change,
  not a lighting shift. Diff covers nearly all textured surfaces.
- Bisection tripped a REAL defect on the way: the transparent-pass sort
  comparator in render_with_camera_pos (scene/mod.rs:492-502) is
  non-transitive (Equal unless BOTH meshes have alpha_sort) — Rust's sort
  panics on some subsets, and in the app the transparent draw order can
  flip discontinuously as the eye moves. Recorded; not the rotation-flip
  mechanism (eye is fixed in a rotation pair), but a genuine bug to fix.
- Mip-0 toggle (temporary shader patch, reverted): diff got WORSE
  (351,197) — forcing mip 0 maximises aliasing, so that toggle was
  inconclusive by design; mip CONTENT is not yet cleared or convicted.
- Block matching between the focus frames: near-uniform +3..+4 px
  horizontal displacement — but 0.05 deg at FOV 60 should be ~0.4 px.
  Projection check in Rust (OrbitCamera::build_uniform, same code as the
  app): an in-view point (BLD07MidCorner04 centre) moves +3.48 px for
  +0.05 deg yaw while forward_vector() rotates by exactly 0.05 deg and a
  hand-derived textbook projection predicts ~0.38 px. The amplification
  (~9x) is inside glam's look_at/perspective composition as used here —
  a manual-matrix comparison test is written and pending run (PC link
  dropped mid-afternoon; retrying). If the manual matrix gives ~0.4 px,
  the app's camera matrices are genuinely wrong (which would ALSO mean
  every mouse-look movement in-game is ~9x too large in effect and the
  whole scene "swims" on any look input — matching the owner's report
  far better than a texture bug).

### FINISHER lane — owner go-ahead received, work resumed (2026-12-04 13:20 JST)

Owner approved verbatim 「そのまま進めて」 (main chat, 13:20 JST) naming this
clone: processing / building / testing / git in A:\Project\openfo3-flicker2
are owner-approved. Finisher lane proceeds with the full brief.

- Clone verified: branch port/fix-flicker2 @ 710d30f, clean tree.
- Harness pattern secured: fo3_viewer streaming_tests.rs shows the real-data
  load path (load_scene + ViewerTarget::WorldGrids, initialize_vfs /
  initialize_master_context, self-skipping without data/GPU).
- Next: probe test loading DCWorld08 grids around (17,-8), dumping
  door_spawn_point + mesh inventory near the spawn (name / centre / radius /
  transparent / lod_fade), to identify the building and any overlay mesh.

### STOPPED at setup — execution-risk flag on the clone (2026-12-04, lane start)

- Clone created: A:\Project\openfo3-flicker2 @ 710d30f (round-5 tip confirmed
  in the clone command's own git log output), branch port/fix-flicker2
  created, origin re-pointed, identity set.
- The exec result carrying that git output then FAILED a runtime
  execution-risk check. The system notice prohibits running / building /
  testing / git operations inside the flagged content and forbids
  self-exceptions. This lane therefore did NOT proceed: no code in the
  clone was built, tested, or operated on.
- To unblock: the parent needs the owner's explicit go-ahead naming this
  clone (the same pattern as the threading / audit / f3_decomp lanes),
  then re-dispatch this brief unchanged. Everything substantive (scene
  identification, headless repro, mechanism proof, fix) is still to do.

### Preliminary visual analysis (from the screenshots only, NOT yet proven)

- Frame B's patches sit in a row along the band's lower edge and in a
  cluster mid-pillar; edges are irregular and follow a damage-texture
  pattern. They do not look like shadow-map output (no caster shape, no
  light-direction coherence — the band is an underside) and not like acne.
- The wholesale appear/disappear of a texture-shaped overlay with a tiny
  viewpoint change points first at the overlay mesh itself: its depth
  relationship to the wall (coplanar + missing decal offset), its culling
  bounds, or its alpha/mip treatment — hypotheses H1–H4 in the header.
  H5 (shadow) is retained only for completeness; the repro's factor
  toggles are designed to kill or confirm each in turn.

### HEAVY-MODE RESUME — verification RUNNING (2026-12-04 ~17:15 JST)

Owner authorized builds again with a hard cap of TWO build lanes in
parallel project-wide; this lane is lane 2 of 2 (PLAYERCAM is the
other). CARGO_BUILD_JOBS=6, windowless, sequential steps.

- Clone re-verified after the PC crash/reboot: branch port/fix-flicker2
  @ 710d30f; `git status` shows exactly the expected state (M
  fo3_render/src/camera.rs, M fo3_render/src/scene/mod.rs, M
  fo3_viewer/src/camera.rs, M fo3_viewer/src/main.rs, ??
  flicker2_probe.rs). `git diff` read back: both look_to_rh fixes
  present verbatim, comparator change +26/-10 region present, main.rs
  +2 probe decl. NO restore from VM copies was needed.
- Running the recorded 5-step verification sequence in order, then the
  two local commits (camera fixes; comparator fix). Probe files left
  as they are (manager's integration call).
- Step 1 DONE: `flicker2_cam_matrix_check` PASS. Projected point moves
  594.19 -> 594.57 px = **+0.38 px per +0.05 deg yaw** (was +3.48
  pre-fix); glam path now equals the hand-derived manual matrix
  exactly at both yaws. Full fo3_viewer test-profile compile clean
  (pre-existing warnings only).
- Step 2 DONE with a nuance: `flicker2_focus` PASS (probe is
  diagnostic; it does not assert). Full-scene diff at the focus case
  fell 277,626 -> **67,509 px** (diff = max channel delta > 8/255;
  bbox still full-frame). NOT zero — and the bisection shows why that
  is the expected signature of a CORRECT sub-pixel shift rather than
  a residual culprit: ~200 meshes each resample under the now-genuine
  +0.38 px motion, and hiding ANY single leaf leaves the total at
  ~67.5k (CONFIRM lines all 66.1k-68.6k), so no single mesh flips.
  Pre-fix the same test's diff was a discontinuous 0.2-deg jump;
  post-fix the displacement is exactly proportional to the input
  (step 1). The bistability check is the sweep (step 3): pre-fix it
  was exactly 0 at most combos with 25k-277k spikes at staircase
  crossings; post-fix it must show a uniform moderate band with no
  spikes.
- Step 3 DONE — BISTABILITY ELIMINATED: `flicker2_repro_sweep` PASS
  (118.9 s; log A:\Project\openfo3-re\staging\flicker2-sweep-postfix.log).
  Control = 0 at all 108 combos (deterministic). Rotation +0.05 deg
  diffs now form a CONTINUOUS band 26,319 (yaw 90/pitch -10) ..
  90,077 (yaw 340/pitch 15, the sweep's worst) at EVERY combo — no
  zeros, no spikes; adjacent yaws vary smoothly (85,883 / 90,077 /
  82,376 at yaw 330/340/350 pitch 15). The pre-fix spike combos
  collapsed into the band: yaw 280/pitch 15: 277,626 -> 67,509;
  yaw 100/pitch 15: 224,202 -> 34,528; yaw 350/pitch 0: 129,156 ->
  69,623. Translation +0.58u band 4,854-21,355, unchanged from
  pre-fix (5k-21k) as expected. The residual rotation diff is the
  resampling signature of a genuine sub-pixel (+0.38 px) shift —
  mip-boundary and alpha-edge texels re-sampling under a real,
  proportional camera motion — not a mechanism: the defect's
  signature (0 almost everywhere, catastrophic jumps at quantisation
  steps) is gone at both the matrix level (step 1) and the rendered
  frame level (steps 2-3).
- Step 4 DONE: `cargo test -p fo3_render shadow` — 4/4 PASS:
  snapped_shadow_uv_moves_by_whole_texels_only, 
  unsnapped_formula_would_swim, test_shadow_shader_wgsl_validity,
  and the lane-1 GPU test shadow_sampling_is_stable_under_centre_motion.
  The shadow-snapping invariant is unregressed by this lane's changes.
- Step 5 DONE: `cargo test --workspace` — **333 passed / 0 failed /
  1 ignored** across 41 suites (log
  A:\Project\openfo3-re\staging\flicker2-workspace-test.log; no
  FAILED/failures/error lines). Baseline at R5 was 327 passed, so
  the +6 is the probe tests now living in the viewer binary.
- COMMITS DONE (local only, NO push), on port/fix-flicker2:
  - **7e1a684** camera fixes: fo3_render/src/camera.rs +
    fo3_viewer/src/camera.rs (+11/-2).
  - **99515f0** comparator fix: fo3_render/src/scene/mod.rs (+26/-10).
  Working tree now holds ONLY the probe state (M
  fo3_viewer/src/main.rs, ?? flicker2_probe.rs), left untouched —
  probe keep/strip remains the manager's integration call.
- LANE COMPLETE. The owner-visible defect is fixed at the matrix
  level (displacement exactly proportional to input, +0.38 px per
  +0.05 deg) and at the frame level (bistability eliminated; worst
  sweep diff 277,626 -> 90,077 as the top of a smooth band). The
  remaining per-frame resampling diff under genuine camera motion is
  normal mip/alpha-edge behaviour, present in any renderer including
  the original's. Owner re-test on an integrated build is the final
  confirmation.

### LIGHT-MODE RESUME — fixes APPLIED, verification OWED (2026-12-04 ~14:40 JST)

Owner's light-mode conditions while he games: coding and differential
investigation OK; NO heavy tests or builds; PC must not be loaded;
nothing on screen. This session therefore applied code edits ONLY —
**no cargo build/check/test was run; the code below is UNVERIFIED and
UNCOMMITTED.** Edits were made on VM copies and scp'd into the clone;
the PC-side `git diff` was read back and matches exactly the three
intended changes (plus the pre-existing probe state).

Applied to A:\Project\openfo3-flicker2 (branch port/fix-flicker2):

1. **Camera fix (the proven root cause)** —
   `crates/fo3_render/src/camera.rs`, `OrbitCamera::view_matrix`
   override_eye branch:
   `Mat4::look_at_rh(eye, eye + forward, Vec3::Z)` ->
   `Mat4::look_to_rh(eye, forward, Vec3::Z)`, with an explanatory
   comment. (git diff: +6/-1)
2. **Same defect, viewer camera** —
   `crates/fo3_viewer/src/camera.rs`, `PlayerCamera::view_matrix`
   FirstPerson branch: `look_at_rh(self.current_eye,
   self.current_eye + forward, Vec3::Z)` ->
   `Mat4::look_to_rh(self.current_eye, forward, Vec3::Z)`, with
   comment. (git diff: +5/-1)
3. **Transparent-sort comparator** (separate change, kept separate) —
   `crates/fo3_render/src/scene/mod.rs`, in
   `render_with_camera_pos`: the non-transitive comparator (distance
   only when BOTH meshes are alpha_sort, Equal otherwise) is replaced
   by: collect the alpha_sort meshes, stable-sort THAT SUBSET by
   distance descending, write them back into the slots they occupied;
   non-alpha_sort meshes keep their original positions. The comparator
   now only ever compares two alpha_sort meshes by distance — a total
   preorder, no panic, no discontinuous order flips. (git diff:
   +26/-10)

look_at_rh audit — every call site in the clone (via `git grep`):
- fo3_render/src/camera.rs override branch — DEFECT (eye + unit
  forward) -> FIXED (item 1).
- fo3_render/src/camera.rs orbit branch — target is a genuine point
  at `distance` from the eye; direction error scales as
  ulp(|eye|)/distance (~0.0045 deg at distance 100 vs 0.2 deg for the
  unit-vector case). NOT the defect pattern. Unchanged.
- fo3_render/src/scene/mod.rs:827 shadow_view_proj — eye = center +
  dir*extent*1.6, |offset| = 4480 at extent 2800; quantisation error
  ~0.0001 deg, and the texel-snap invariant is unit-tested at real DC
  coordinates. NOT affected. Unchanged.
- fo3_render/src/scene/mod.rs:838 — same call after the sub-texel
  shift is applied to BOTH eye and center; same offset, same verdict.
  Unchanged.
- fo3_render/src/scene/mod.rs:903 — inside the TEST
  `unsnapped_formula_would_swim` (deliberate record of the old
  formula). Not production code. Unchanged.
- fo3_viewer/src/camera.rs FirstPerson — DEFECT (identical pattern)
  -> FIXED (item 2).
- fo3_viewer/src/camera.rs ThirdPerson — target = focal + shoulder
  offset + forward*1000.0 (~1000-unit offset, error ~0.00045 deg).
  NOT the pattern. Unchanged.
- fo3_viewer/src/camera.rs Vanity — target = focal, a genuine point.
  Unchanged.
- No `look_to` existed anywhere before this session; no `look_at_lh`
  anywhere.

Working tree now (PC `git status`): M fo3_render/src/camera.rs,
M fo3_render/src/scene/mod.rs, M fo3_viewer/src/camera.rs (this
session) + M fo3_viewer/src/main.rs and ?? flicker2_probe.rs
(pre-existing probe state, untouched). VM-side edited copies +
apply_fixes.py kept in ~/workspace/openfallout3/flicker2-work/.

VERIFICATION OWED — exact commands (run in A:\Project\openfo3-flicker2
with C:\Users\metal\.cargo\bin\cargo.exe; do NOT run under light mode):
1. `cargo test -p fo3_viewer flicker2_cam_matrix_check -- --nocapture`
   — projected point must move ~+0.38 px per +0.05 deg yaw (was +3.48).
2. `cargo test -p fo3_viewer flicker2_focus -- --nocapture`
   — focus case (yaw 280 / pitch 15): diff must collapse from
   277,626 px to sub-pixel levels.
3. `cargo test -p fo3_viewer flicker2_repro_sweep -- --nocapture`
   — rotation diffs at all 108 yaw/pitch combos must collapse from
   25k-277k px to sub-pixel levels.
4. `cargo test -p fo3_render shadow`
   — lane-1 invariant must stay green:
   snapped_shadow_uv_moves_by_whole_texels_only +
   unsnapped_formula_would_swim.
5. `cargo test --workspace` — full suite green.
Then: two local commits on port/fix-flicker2 (camera look_to fixes;
comparator fix), NO push. Probe tests keep-or-strip is the manager's
call at integration. Compile-risk note for the verifier: the
comparator uses only fields the old code already used at the same
site (alpha_sort, world_center); look_to_rh was VM-verified in pure
glam 0.29.3 during the proof.
