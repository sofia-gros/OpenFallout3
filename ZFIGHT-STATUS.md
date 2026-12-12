# ZFIGHT — texture changes on 1 mm camera move (owner playtest bug, 2026-12-04)

Owner report (playing live on his desktop, DX12-default crashfix build):
two screenshots 4 s apart at the DCWorld08 Pennsylvania Ave spawn — a concrete
planter in the foreground. Tiny camera delta, yet the planter's grime/dark
patches and the surrounding ground detail visibly swap between frames.
Owner's guess: z-index (z-fighting).

Evidence: ~/workspace/user/media_library/image/2026-12-04_115554.png and
..._115558.png (read at lane start).

Work tree: A:\Project\openfo3-zfight, branch port/fix-texture-flicker
from port/main @ fa42bbd. Local commits only, NO push.
Headless/code-side only — nothing launched on the owner's desktop.

## Visual read of the two frames (manager of this lane, from the images)

- Shot 2 shows markedly MORE dark grime on the planter (left flank + front
  bottom) and more mottled detail in the ground right of the planter than
  shot 1. The change is coherent surface detail appearing/vanishing, not
  random noise and not a whole-texture swap.
- Candidate mechanisms to rank in code: (a) an overlay layer (Gamebryo dark
  map / detail map / decal pass) depth-fighting the base surface;
  (b) shadow-map acne/swimming (10c shadow camera is camera-centred —
  snapping?); (c) raw depth precision on coplanar terrain/road overlays;
  (d) transparent sort instability; (e) LOD fade band crossing.

## Investigation log

### Code evidence (file:line, base fa42bbd)

1. **Shadow camera re-centres on the player every frame, no texel snapping.**
   - `fo3_viewer/src/app/render.rs:50-58`: every frame,
     `center = controller.camera.target`, `render_shadow(..., center, 2800.0)`.
   - `fo3_viewer/src/controller.rs:192` + `fo3_viewer/src/camera.rs:185-192`:
     in walk mode `camera.target = focal_point(feet_pos)` = feet + 124 units
     (eye height) — i.e. the shadow frustum is centred on the player's head
     and follows every small position change.
   - `fo3_render/src/scene/mod.rs:537-562` `render_shadow`: eye =
     center + dir*extent*1.6, ortho ±2800, near 1.0 / far 9520. Shadow map
     2048² (`pipeline.rs:149`) → **texel = 5600/2048 ≈ 2.73 world units**.
     `git grep -i snap` over fo3_render: **zero hits** — no texel snapping.
   - Receiver: `shader.wgsl:68-92` PCF 3×3, fixed bias 0.0008 NDC
     (≈7.6 world units over the 9519-unit ortho depth range); caster bias
     constant 2 / slope 1.5 (`pipeline.rs:628-632`).
   - Mechanism: any sub-texel motion of the centre re-rasterises the whole
     shadow map with a different texel phase; caster coverage per texel and
     every receiver's PCF phase change → shadow boundaries and self-shadow
     acne redistribute over ALL surfaces. Matches the screenshots: blurred
     (low-frequency) diffs appear in every crop incl. far walls, regional
     means almost unchanged (88.1→88.9 planter front) — detail redistributes,
     brightness does not shift. This is shadow swimming, not texture swaps.

2. **Depth precision (owner's z-fighting guess) — real but not this bug.**
   `camera.rs`: `perspective_rh(fov, aspect, 1.0, 100000.0)`, Depth32Float,
   standard (non-reversed) Z. Depth quantum at the planter's distance
   (~300-500 u) ≈ z²/(near·2²⁴) ≈ 0.01-0.015 u — only surfaces within
   ~1 cm could fight, and z-fighting presents as high-frequency speckle at
   overlaps, not coherent grime redistribution over whole surfaces.
   Recorded as an observation; NOT changed (keeps the Phase-12
   frame-differential surface untouched).

3. **Decals — excluded.** BSDecalPlacementVectorExtraData is collected
   (`scene/features.rs:870`) but never rasterised (10c named seam), and
   there is no dark-map/detail-map pass at all (`git grep -i darkmap` = 0;
   no `Dark` hits in fo3_nif/fo3_render). The planter's grime is baked into
   its base texture; what changes between frames is its SHADING (shadow
   factor), not which texture is bound.

4. **Transparent sort — excluded for this evidence.** `scene/mod.rs`
   render_with_camera_pos sorts transparent meshes per frame by
   distance² to world_center (stable sort, ties keep order). The planter
   and ground are opaque; a transparent draw-order swap cannot restyle an
   opaque surface.

5. **LOD fade — excluded.** `fo3_viewer/src/loader/cell.rs:397`:
   `lod_fade = (max(r*60, 1500), max(r*90, 3000))` — bands start at
   ≥1500 units; the planter is ~300 units away, alpha pinned at 1.0.
   (The `is_transparent` latch in update_dynamic_uniforms is a real wart
   but cannot fire at this range.)

6. **Mip selection — lesser suspect, not needed.** Grazing-angle ground
   shimmer from derivative mips is plausible in general, but it cannot
   restyle a near-frontal curved surface's grime; the shadow mechanism
   already explains 100% of the observed pattern, incl. the ground.

### Verdict

**PROVEN (code + screenshot statistics): shadow-map swimming.** The 10c
shadow camera follows the player's head with an un-snapped 2.73-unit texel
grid; the owner's "z-index" intuition is the same family (a depth-map
stability problem), one level up: it is the SHADOW depth map that fights,
not the main depth buffer.

### Fix

Texel snapping in `render_shadow`: shift the light eye/centre by the
sub-texel residual so the light-space origin always lands on whole texels.
Then for any world point, its shadow UV under any centre differs by an
integer number of texels → shadow factor is centre-invariant within
coverage → the pattern cannot swim. Plus a pure-math unit test asserting
exactly that invariant (with the old formula as failing control), and a
GPU offscreen repro (fixed camera, varying shadow centre) run pre/post fix.

## Repro (headless GPU, fo3_render/tests/shadow_stability.rs)

Fixed scene (ground plane + planter-like box + overhanging rim slab),
fixed camera, ONLY the shadow centre varies between renders.
Differing pixels (>8/255 in any channel) out of 147,456:

| centre shift | before fix | after fix |
|---|---|---|
| sub-texel (0.37, 0.21) ≈ 0.43 u | 62 | **0** |
| ~1 texel (1.9, −1.3) ≈ 2.3 u | 164 | **0** |
| large (37.5, −12.25) ≈ 39 u | 144 | **0** |

The synthetic scene localises diffs to shadow boundaries (small counts);
the real DC scene has orders of magnitude more caster/receiver surface
and acne-prone curved geometry, which is why the owner sees whole-surface
grime redistribution. The qualitative fact is the proof: pre-fix, pure
centre motion alone restyles the frame; post-fix it cannot.

Unit tests (scene/mod.rs `shadow_snap_tests`), at real DCWorld08 spawn
coordinates (large f32 magnitudes included):
- `snapped_shadow_uv_moves_by_whole_texels_only`: for 5 centre deltas
  (0.001 u … 180 u) × 289 sample points, snapped UV deltas are whole
  texels within 0.05 texel — PASS.
- `unsnapped_formula_would_swim` (control): the pre-fix formula shifts
  UV by a non-whole number of texels for the same motion — PASS
  (documents the mechanism; first version of this control used a delta
  nearly perpendicular to the light-right axis and was corrected to
  (1.9, −1.3)).

## Fix landed (branch port/fix-texture-flicker, clone A:\Project\openfo3-zfight)

- `crates/fo3_render/src/scene/mod.rs`: `render_shadow` now computes its
  VP via a new `shadow_view_proj(light_dir, center, extent, map_size)`
  which snaps the light eye/centre by the sub-texel residual (light-space
  origin always on whole texels). No other render behaviour changes;
  shadow coverage, bias and PCF are untouched.
- `crates/fo3_render/tests/shadow_stability.rs`: the GPU repro above,
  kept as a regression test (skips gracefully without an adapter).
- Full workspace suite on this branch (PC, cargo test --workspace):
  **exit 0 — 277 passed / 0 failed / 1 ignored** (274 at integration
  round 4 + 2 new unit tests + 1 new GPU repro test). Both real-data
  streaming tests green. Log: A:\Project\openfo3-re\staging\zf_ws_test.log
- Committed on port/fix-texture-flicker (local only, no push).

## Notes for integration

- This branch is based on port/main @ fa42bbd and does NOT include the
  crashfix lane's DX12-default change; the bug and fix are
  backend-independent (shadow VP math), so it should reproduce identically
  on DX12 and Vulkan.
- The owner's "z-index" guess: the main depth buffer is a lesser, real
  but separate concern (near=1/far=100000 standard Z). Not changed here —
  tightening it would alter every frame and belongs with the Phase-12
  frame-differential work, not this fix.

