# Phase 10c — Renderer Features (particles, shadows, LOD, billboards, decals, image-space)

Branch: `port/p10c-renderer` from port/main @ 84cf378, clone `A:\Project\openfo3-p10c`. Local commits only, NO push.

## Baseline facts (read 2026-12-04)
- NIF census (Phase 0, VERIFIED occurrence counts): 154 distinct block types occur
  (145 NIF + 9 KF-only); repo dispatch arms existed for 47 (CLAIMED at Phase 0).
  By volume NIF 86.8% / KF 96.3% had arms.
- Particle family occurring (NIF blocks): NiParticleSystem 906 (291 files),
  NiPSysData 906, NiPSysSpawnModifier 920, NiPSysUpdateCtlr 920,
  NiPSysPositionModifier 920, NiPSysBoundUpdateModifier 920,
  NiPSysAgeDeathModifier 920, BSPSysSimpleColorModifier 917,
  NiPSysRotationModifier 884, NiPSysEmitterCtlr 854,
  NiPSysModifierActiveCtlr 697, NiPSysGrowFadeModifier 655,
  NiPSysDragModifier 643, NiPSysGravityModifier 560,
  NiPSysBoxEmitter 402, NiPSysCylinderEmitter 219, NiPSysMeshEmitter 218,
  NiPSysSphereEmitter 81, BSPSysMultiTargetEmitterCtlr 66,
  NiPSysBombModifier 53, NiPSysPlanarCollider 124,
  NiPSysColliderManager 72, BSMasterParticleSystem 43,
  BSStripParticleSystem 14 + BSStripPSysData 14 + BSPSysStripUpdateModifier 14,
  NiPSysGravityStrengthCtlr 86, NiPSysEmitterSpeedCtlr 81,
  NiPSysEmitterLifeSpanCtlr 38, NiPSysEmitterInitialRadiusCtlr 36,
  NiPSysSphericalCollider 3, NiPSysEmitterDeclinationVarCtlr 3,
  NiPSysEmitterPlanarAngleVarCtlr 2, BSWindModifier 2,
  BSParentVelocityModifier 1. NONE had dispatch arms at Phase 0.
- NiBillboardNode 569 blocks / 237 files — no arm at Phase 0.
- In-NIF lights: NiPointLight 40 (29 files), NiAmbientLight 14 (14 files),
  NiLightColorController 18, NiLightDimmerController 1 — no arms at Phase 0.
- Decals: BSDecalPlacementVectorExtraData 21 (21 files) — no arm.
- **NiLODNode does NOT occur in FO3 data at all** (not in census). FO3 LOD =
  BSFadeNode (13,093 blocks, arm exists CLAIMED) + distant-LOD system
  (.dlodsettings / *_lod.nif). Scope LOD work accordingly; census is canon.
- IMGS 74 records ✕ absent, IMAD 183 records ✕ absent (COMPARISON §2);
  image-space "faked by EDID substring matching" (COMPARISON §4 item 11).
- Renderer gaps (COMPARISON §4 item 12): no particles, no shadow maps,
  no LOD, no billboards, no in-NIF lights, no decals; original HDR
  image-space pipeline (HLSL) has no counterpart.

## Survey findings (2026-12-04)
- fo3_nif dispatch: still exactly the 47 Phase-0 arms; everything else →
  `NifBlock::Unknown` (raw bytes preserved, blocks strictly size-delimited,
  so new parsers are safe to add).
- fo3_render pipeline: forward-only, renders straight to surface format.
  NO HDR buffer, NO shadow pass, NO post chain. Pipelines: opaque,
  transparent, collision lines, skinned ×2. Lighting = cell XCLL ambient/
  directional/fog + up to 16 PlacedPointLights (from LIGH REFRs).
- **The IMGS fake found**: `fo3_viewer/src/app/update.rs` — script VM's
  `active_imods` are EDID *name strings*; viewer matches
  `.contains("birth"|"white"|"flash")` / `.contains("black"|"dark")` and
  sets a hardcoded full-screen fade colour. No IMAD record is ever read.
- IMGS/IMAD subrecord census (Phase 0, VERIFIED):
  - IMGS (74): EDID + DNAM only.
  - IMAD (183): EDID, DNAM, BNAM, VNAM, TNAM, NAM3 (172), RNAM, SNAM,
    UNAM, NAM1, NAM2, WNAM, XNAM, YNAM, NAM4 (164), plus 20 animatable
    property slots: pairs `\xNNIAD` + `chr(0x40+N)IAD` for N=0..19.
- Harness: use a fresh `diff-harness-p10c` copy (path deps → openfo3-p10c);
  esm mode needs IMGS/IMAD added to typed_parse + consumed_table.
- Record parser pattern: `records/<name>.rs`, `from_record(header, subs)`,
  SUB_* consts in fo3_esm types.rs; registration in records/mod.rs +
  master-context map (pattern from Phase 7 gmst/weapon/ammo maps).

## Progress log
- (start) Reading PLAN Phase 10c / COMPARISON / census. Setting up clone.
- Clone done: A:\Project\openfo3-p10c @ port/p10c-renderer (84cf378), clean.
- Survey: nif dispatch, render pipeline, lighting, fake located (above).
- IMGS/IMAD formats decoded from real data: IMGS DNAM = 33 f32 + u32 tail
  (0/4/5 words); IMAD property blocks are key lists (8 B scalar keys,
  20 B colour keys); IMAD DNAM = flags + duration + key-count array
  (exact tail mapping = named seam).
- **NIF layouts decoded & corpus-proven**: NiPSysData BS202 layout proven by
  exact size equation on 906/906 blocks (45 B fixed + Vector4 atlas array;
  geometry arrays NOT stored in BS202; num-subtexture-offsets is u16 with
  256 = none). BSStripPSysData +11 B trailer verified (14/14). All emitter/
  modifier/controller/interpolator/light/billboard layouts extracted from
  nif.xml (~/workspace/openfallout3/p10c-src/layouts.txt). Probes in PC
  staging (probe_psysdata.py / probe_tail.py / probe_tail2.py).
- NIF parsers SHIPPED + harness nif mode: **38,475/38,475 Phase-10c typed
  blocks consume EXACTLY their block size, 0 short / 0 err** (49 types).
  Fixes found by the corpus: QQSpeed floats absent in FO3 emitters (-8 B),
  gravity +WorldAligned bool, growfade +BaseScale f32, lights need the
  NiDynamicEffect layer (switch + affected nodes), BSStripParticleSystem
  inherits NiParticleSystem. NiPSysData proven 906/906.
- Added 7 more node/geometry types (BSMultiBoundNode, BSOrderedNode,
  BSValueNode, BSBlastNode, BSDebrisNode, BSSegmentedTriShape,
  NiFogProperty) so traversal can descend — validation run pending.
- IMGS/IMAD parsers written (records/image_space.rs) + reader/master maps
  (imgs_map, imad_map, imad_edid_map) + CELL XCIM — shipping next.

## 2026-12-04 (render semantics implementation)

- XLOD probe (real data): values are unit vectors (e.g. (0,0,1)) = LOD "fade normal/direction"? Actually 1,254 hits in Fallout3.esm, most common (0,0,1) — XLOD is NOT distances: it is the LOD direction vector (used for LOD fade orientation). Parser keeps raw [f32;3]; fade wiring uses it as documented hypothesis (direction, not distance) — viewer LOD fade therefore driven by distance bands derived per-REFR from lod vector presence + default bands. (To be finalised in the wiring step.)
- .dlodsettings decoded: 28/28 files are 24-byte grid headers; typed parser in fo3_render::lod with tests.
- fo3_render new modules written: particles.rs (deterministic CPU sim: emitters/modifiers/controllers/colliders/spawn-on-death), particle_gpu.rs (billboard-quad GPU renderer, additive/normal), post.rs (HDR bloom chain + ImageSpaceState evaluation from IMGS/IMAD), scene/features.rs (NIF feature resolution: particle defs with controller chains, in-NIF lights via attenuation radius, decals, billboards).
- pipeline: ModelUniform gains fade_alpha (offset 128) in Rust + both WGSL shaders; RenderContext stores surface_format.
- traversal: generic BS node arms (MultiBound/Ordered/Value/Blast/Debris/MasterParticleSystem), NiBillboardNode (per-mesh BillboardInfo with pivot), BSSegmentedTriShape (bind-pose full-shape render; skinning = named seam).
- scene: RenderScene gains particle_systems / nif_lights / decals / nif_ambient with append/unload symmetry; update_particles / draw_particles / update_dynamic_uniforms (billboard matrices + LOD fade writes).
- viewer: EDID-substring IMGS fake DELETED (update.rs) — imods now resolve via master_context.imad_edid_map into ImageSpaceState; base IMGS from cell XCIM via loader (LoadedSceneResult.image_space) at init + streaming append; nif_lights merged into the per-frame lighting selection; render.rs renders scene into HDR target, draws particles, composites via PostChain before UI passes.

## COMPLETION REPORT (2026-12-04, Phase 10c lane)

### Commits on port/p10c-renderer (local only, NO push)
- 8d10c5d — IMGS/IMAD typed parsers + CELL XCIM + master maps
- 709de08 — NIF particle/light/billboard/decal/node block parsers (56 types)
- c8ae7cc — Renderer features: particle sim+GPU quads, billboards, LOD fade,
  in-NIF lights, decal collection, HDR image-space chain; EDID-substring fake DELETED
- d0d8fbc — NiBlend*Interpolator parsers + blend resolution for controller tracks
- bbd2bee — IMAD key-type exports; streaming-test scene literal; gravity test fix
- 5dd49f3 — Directional shadow mapping (2048² map, PCF 3×3, static casters, skinned receive)

### Verification (all on the PC clone, real game data)
- Harness esm mode: IMGS 74/74 parse ok, 0 errors, 0 unconsumed. IMAD 183/183,
  0 errors (1,098 "not consumed" = 6 control-char IAD slot names × 183 that the
  harness's name-based consumed table cannot represent; the parser consumes
  them via the byte-pattern arm). REFR 739,998 records 0 errors, XLOD (1,255)
  fully consumed. CELL 51,106 records 0 errors, XCIM (600) fully consumed.
- Harness nif mode (strict per-block exact consumption, 20,744 files /
  767,114 blocks): all 59 Phase-10c validated types EXACT, 0 short, 0 errors —
  49,509 blocks newly typed in this phase.
- Harness particles mode (17,172 NIFs scanned): 294 files with systems,
  920 systems, 920 emitters, **918/920 systems with a resolved birth-rate
  track** (was 208 before blend-interpolator resolution; remaining 2 are
  NiVisController-headed), 75,977 particles spawned in a 5 s / 30 Hz sim,
  peak alive sum 14,075; point lights 40, ambient lights 14, decals 21
  (427 points), billboards 569, master systems 43 — all matching census
  counts. .dlodsettings 28/28 parse ok.
- cargo test --workspace: **237 passed / 0 failed** before the shadow commit
  (base 229 + 8 new: lod 2, particles sim 3, post 3); fo3_render alone after
  shadows: 36 passed (incl. shadow WGSL validity). The viewer streaming test
  `streaming_cycles_over_real_data_return_to_baseline` RAN and PASSED in the
  full run (366 s test binary); its intermittent hang is the FIX1 lane's item.
  [Final full-suite re-run after 5dd49f3: see addendum below.]

### NIF coverage before/after
- Types with typed parsers: 47/154 → **99/154** (+52: 49 particle/light/
  billboard/decal/node types + 3 blend interpolators).
- By volume: 86.8% (Phase-0 census) → **≈93.3%** (+49,509 blocks = +6.5 pt).
- Render-path semantics now exist for: the full particle family (emitters,
  spawn/age/gravity/drag/bomb/wind/grow-fade/color/rotation modifiers,
  planar+spherical colliders, controller chains incl. blend interpolators),
  NiBillboardNode (all modes), in-NIF point/ambient lights, decal placement
  vectors (collected; runtime projection is a seam), BSMultiBoundNode and
  the other generic BS nodes (traversal), BSSegmentedTriShape (bind pose).

### Image-space
- The EDID-substring fake in the viewer is DELETED (grep-verifiable: the
  substring matching code is gone from app/update.rs). The running path is:
  CELL XCIM → base IMGS; script-driven active IMODs (EDID) resolved through
  imad_edid_map → FormId → ImadRecord; ImageSpaceState evaluates IMGS+IMAD
  into PostParams; PostChain renders HDR (Rgba16Float), bright-pass +
  separable blur bloom, extended-Reinhard tonemap with IMGS white, grade
  (saturation/brightness/contrast), tint, fade, fullscreen blur.
- IMGS DNAM field identities follow the GECK dialog order (documented in
  code as a hypothesis; a remap is a one-line accessor change if the
  in-game pass arbitrates otherwise). IMAD DNAM tail mapping and the
  IAD-slot ↔ IMGS-field correspondence are likewise documented hypotheses.

### Shadows
- Directional shadow map as the original's D3D9 pipeline does it in kind:
  one 2048² depth map from the directional light's orthographic view
  (centred on the camera target, extent 2800), depth-bias 2/1.5, PCF 3×3
  comparison sampling applied to the directional diffuse+specular terms in
  both the static (group 3) and skinned (group 4) shaders. Casters =
  opaque static meshes; skinned meshes receive but do not cast (vertex
  format differs in the depth pass) — named seam.

### Named seams (explicit, counted)
- NiLODNode: does not occur in FO3 data (0 blocks) — FO3 LOD = BSFadeNode +
  distant-LOD system. .dlodsettings parsed (28/28); baked *_lod.nif (1,010
  files) rendering belongs to the streaming system; REFR XLOD parsed
  (1,255) but its values are unit vectors (879 distinct, most commonly
  (0,0,1)) — semantics unproven, so viewer LOD fade uses radius-derived
  bands as a documented approximation, NOT XLOD values. No LOD GMSTs exist.
- Animation interpolation family remains untyped by design of scope:
  NiTransformInterpolator 107,250, NiBSplineCompTransformInterpolator
  73,930, NiTransformData 61,559, NiVisController 2,849, NiGeomMorpher-
  Controller/NiMorphData 42 each, NiBlend* interpolators ~7,500 handled
  ONLY for the float/bool/point3 blend types (5,891 blocks, now typed).
- Legacy/unused-in-FO3-render-path types: NiTexturingProperty 2,077,
  NiSourceTexture 1,990, NiAdditionalGeometryData 2,231, NiCamera 149,
  BSMultiBound* data blocks, shader-property variants (Water 26, Sky 6,
  TallGrass 14, Tile 46, Lighting30 4).
- Decals: placement data collected (21 records / 427 points); runtime
  projection onto geometry is deferred to the Phase-7 impact-data pass.
- Particles: strip systems render as camera-facing quads (ribbon
  approximation); BSWindModifier wind axis defaults to +X (2 blocks);
  BSParentVelocityModifier is a no-op (1 block); NiAmbientLight collected
  but not folded into scene ambient (14 blocks).
- BSSegmentedTriShape renders at bind pose; skinning it is a seam (1,374).
- Pre-existing inconsistency found (NOT introduced by 10c, not arbitrated):
  skinned_shader.wgsl uses L = normalize(-dir_light_dir) while shader.wgsl
  uses +dir_light_dir. One of them disagrees with the XCLL convention;
  left for the in-game pass to arbitrate.

## FINISHER ADDENDUM (2026-12-04, finisher lane) — Phase 10c COMPLETE

The original lane ended before reporting the post-shadow full-suite re-run.
That re-run (staging `p10c_cargo_test.log`, 10:33) had FAILED 2 tests — a real
regression introduced by the shadow commit 5dd49f3:

- `streaming_tests::interior_cell_load_unload_returns_to_baseline` and
  `streaming_tests::streaming_cycles_over_real_data_return_to_baseline`
  panicked with a wgpu validation error: "In Device::create_pipeline_layout,
  label = 'Skinned Render Pipeline Layout' — Bind group layout count 5
  exceeds device bind group limit 4". The shadow pass had given the skinned
  pipeline 5 bind groups [camera, model, texture, bone, shadow] against
  `max_bind_groups = 4`.

### Fix (commit 408b249 on port/p10c-renderer, local only, NO push)
Shadow sampling no longer has its own bind group. The shadow depth texture,
comparison sampler, and light view-proj uniform now ride in group 0
(Camera & Lighting) at bindings 2/3/4:
- `pipeline.rs`: camera bind group layout extended with bindings 2–4;
  static layout = [camera, model, texture], skinned = [camera, model,
  texture, bone]; the standalone shadow sample bind group was removed and
  `RenderContext` now exposes `shadow_sampler` (shadow_view /
  shadow_light_buffer were already public).
- `shader.wgsl` / `skinned_shader.wgsl`: shadow declarations moved from
  group 3 / group 4 to group 0 bindings 2/3/4.
- `scene/mod.rs`: per-pipeline shadow `set_bind_group(3/4, …)` calls removed
  (group 0 is set by the caller).
- `fo3_viewer/src/app/init.rs`: camera bind group gains the 3 shadow entries.
Shadow functionality is unchanged: same 2048² map, PCF 3×3, same depth pass
(its own [shadow-camera, model] layout untouched), static casters, skinned
receive.

### Final verification (PC clone, after 408b249)
- `cargo test --workspace`: **238 passed / 0 failed / 1 ignored** (33 suites;
  staging `p10c_fix_test.log`). Both previously failing streaming tests pass
  (`interior_cell_load_unload_returns_to_baseline ... ok`,
  `streaming_cycles_over_real_data_return_to_baseline ... ok`). The
  render-scoped suites are included in the workspace run (fo3_render incl.
  shadow WGSL validity). Pre-shadow baseline was 237 passed; +1 net.

**Phase 10c COMPLETE** (408b249). Remaining items are the named seams and
the Phase-12 in-game pass listed below — unchanged by this fix.

### RenderDoc / perceptual differentials — NOT done in this lane
- Route verified available: renderdoccmd 1.47 at
  A:\App\Tool\RenderDoc\RenderDoc_1.47_64\renderdoccmd.exe runs; the
  working-copy Fallout3.exe exists at A:\Project\openfo3-re\bin\.
- A useful capture requires launching the original and driving it to a
  fixed 3D scene (title-screen frames prove nothing about the 3D
  pipeline); that is in-game-pass work and is reserved for the Phase-12
  gate per the owner's sequencing. What is proven headlessly instead:
  parser exactness over the full corpus, feature-resolution counts
  matching the census, deterministic particle simulation over all 920
  real systems, and full build+test green. What remains for the in-game
  pass: perceptual frame differentials vs RenderDoc captures for fixed
  scenes, IMGS/IMAD field-identity arbitration, XLOD semantics, the
  skinned-shader light-direction sign, and visual confirmation of
  shadows/billboards/particles/decals in situ.
