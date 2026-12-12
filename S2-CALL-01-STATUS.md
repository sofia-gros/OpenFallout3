# S2-CALL-01 STATUS — Call-path audit lane (strengthened (b) criterion)

- Date: 2026-12-07 16:31 JST 起点
- Criterion (owner 2026-12-07 16:30): (b)「exe で動いている」only if a reachable CALL chain from a viewer entry point (fo3_viewer main / render loop / scene load / per-frame update) to the payload's functions is confirmed by code inspection. Presence + compilation is NOT enough; never-called parts are 眠っている and revert to (a).
- Tree inspected: PC `A:\Project\openfo3-int6`, branch `port/int-20261205` @ 417d80b (verified via git on the PC, windowless SSH session 0, searches scoped to one directory at a time).
- Entry points established first:
  - `crates/fo3_viewer/src/main.rs:48` `fn main` → `:142 event_loop.run_app(&mut app)`
  - `crates/fo3_viewer/src/app/handler.rs` `RedrawRequested` → `state.update(); state.render();`
  - `ViewerState::new_with_preloaded` (`app/handler.rs:183`, built in `app/init.rs`) and scene loading via `loader::load_scene` (`loader/mod.rs:112`), called from `app/init.rs:148` and streaming in `app/update.rs:431`.
- No code was edited. This record re-judges the 10 (b) markings of S2-BL-02 only.

## Result summary

**呼ばれている (keep (b)): 8 files** — imagespacemanager, niparticlesystem, nipsysmeshemitter, niddsreader, niobjectnet, nibinaryloadsave_h_unit, bhkrigidbody, nibsplinebasis.
**眠っている (revert to (a)): 2 files** — f004_0 (ini_registry), nigeommorphercontroller.

---

## PRIORITY 1 — 色調 ImageSpace: src/bsshader/imagespacemanager.cpp
Payload: `crates/fo3_render/src/post.rs`, `crates/fo3_esm/src/records/image_space.rs`
### 判定: 呼ばれている ✅

Call chain (per-frame, both halves):
- Render: `main.rs:48 main` → `handler.rs RedrawRequested` → `ViewerState::render` (`app/render.rs:13`) → `fo3_render::PostChain::new` (`app/render.rs:26`, lazily created, `chain.resize` on later frames) → `self.image_space.evaluate()` (`app/render.rs:153`) → `chain.composite(&device, &mut encoder, &queue, &view, &params)` (`app/render.rs:154`). The main 3D pass renders into `chain.hdr_view` (`app/render.rs:37-40`), so the composite is on the actual frame path.
- Update: `ViewerState::update` (`app/update.rs`) → `self.image_space.push_imad(rec.clone())` (`app/update.rs:742`, resolved from `master_context.imad_edid_map`/`imad_map`) → `self.image_space.update(dt)` (`app/update.rs:746`).
- State construction: `app/init.rs:373-377` `ImageSpaceState::new()` with `s.base = initial_imgs` from `loaded.image_space` → `master_context.imgs_map` (`app/init.rs:322`); streaming load also sets `self.image_space.base` (`app/update.rs:228-231`).
- ESM payload side: `fo3_esm/src/reader.rs:1046 ImgsRecord::from_record` / `:1050 ImadRecord::from_record` → `master.rs:249 reader.read_image_space_maps()` → `imgs_map`/`imad_map` in `MasterContext` (`master.rs:178-180, 339-340`), consumed by the viewer paths above.

## PRIORITY 2a — パーティクル: src/gamebryo2.2/corelibs/niparticle/niparticlesystem.cpp
Payload: `crates/fo3_nif/src/blocks/particles.rs`, `crates/fo3_render/src/particles.rs`, `crates/fo3_render/src/scene/features.rs`
### 判定: 呼ばれている ✅

Call chain:
- Parse: `NifFile::read` (`fo3_nif/src/file.rs:22`) dispatch `"NiParticleSystem" => NiParticleSystem::read` (`file.rs:471`, impl in `blocks/particles.rs`). `NifFile::read` is called on the scene-load path (`loader/mod.rs:168` in `load_scene`, plus actor/anim loaders).
- Extraction: `RenderScene::from_nif` (`fo3_render/src/scene/mod.rs`) → `features::collect_nif_features(nif, Mat4::IDENTITY)` (`scene/mod.rs:169`) and the cell path `super::features::collect_nif_features(...)` (`scene/cell.rs:376`) → builds `ParticleSystemDef`s from `NifBlock::NiParticleSystem` (`features.rs:843-847`).
- Runtime creation: `ParticleRuntime::new(...)` (`scene/mod.rs`, from `from_nif` and from `scene/cell.rs`) → `ParticleSim::new(def, seed)` (`particles.rs`, `ParticleRuntime.sim`).
- Per-frame execution: `ViewerState::render` → `self.scene.update_particles(frame_dt)` (`app/render.rs`) → `RenderScene::update_particles` (`scene/mod.rs:603`) → `rt.sim.update(dt)` (`scene/mod.rs:605`); and `self.scene.draw_particles(...)` (`app/render.rs`) → `scene/mod.rs:610 draw_particles` → `rt.gpu.draw(..., &rt.sim, ...)` (particle_gpu consumes `ParticleSim`).

## PRIORITY 2b — パーティクル: src/gamebryo2.2/corelibs/niparticle/nipsysmeshemitter.cpp
Payload: `crates/fo3_nif/src/blocks/particles.rs`, `crates/fo3_render/src/particles.rs`
### 判定: 呼ばれている ✅

Call chain:
- Parse: `NifFile::read` dispatch `"NiPSysMeshEmitter" => NiPSysMeshEmitter::read` (`fo3_nif/src/file.rs:527-528`, impl `blocks/particles.rs:511`).
- Conversion: `collect_nif_features` → `convert_emitter` (`features.rs:689`) → `NifBlock::NiPSysMeshEmitter(m)` arm (`features.rs:756-807`, builds `EmitterShape::Mesh` from `m.emitter_meshes`) → emitter list of `ParticleSystemDef` (`features.rs:359-365, 463-471`).
- From there identical to 2a: `ParticleRuntime::new` → `ParticleSim::new` → per-frame `update_particles` / `draw_particles` from `ViewerState::render`.

---

## src/f3twins/f004_0.cpp
Payload: `crates/fo3_ui/src/ini_registry.rs` (`pub static INI_REGISTRY` :15, `pub static INI_DEFAULTS` :1134)
### 判定: 眠っている ❌ → (a) へ戻す

Dead-end: the two statics are consumed only by `fo3_ui/src/ini.rs` functions `referenced_by_binary` (:142), `default_value` (:149), `registry_len` (:157), `defaults_len` (:162), `count_referenced` (:167, itself only calling `referenced_by_binary`). A full search of `crates/fo3_viewer/src` finds **no caller** of any of these five functions; inside `fo3_ui` they appear only in `lib.rs:84-85` re-export wiring and in ini.rs's own `#[cfg(test)]` test `registry_and_defaults_are_populated` (ini.rs ~:327-332). Note: other `ini.rs` functions (e.g. `controls_bindings`, used by viewer `input.rs:387`) ARE live, but they do not touch `ini_registry.rs` — the f004_0 payload itself is test-only. Chain dead-ends at test code + unused pub re-export.

## src/gamebryo2.2/corelibs/nianimation/nigeommorphercontroller.cpp
Payload (per BL-02): `crates/fo3_render/src/animation.rs`
### 判定: 眠っている ❌ → (a) へ戻す

Dead-end (two layers):
1. The ledger-mapped verified functions for this canon file, `evaluate_morph_weights` + `apply_morph_targets` (ledger-G061 row 008b4a10, recorded under branch-p12-anim's animation.rs), **do not exist in int6's `crates/fo3_render/src/animation.rs`** — a search for `morph`/`Morph` in that file returns zero hits. There is nothing in the execution tree to call.
2. The nearest counterpart in the tree, `crates/fo3_render/src/geom_morpher.rs` (`GeomMorpherController::update_morph_weights` :696 etc.), has **no caller anywhere**: searches of all of `crates/fo3_render/src` and `crates/fo3_viewer/src` find references only inside geom_morpher.rs itself plus `lib.rs:18 pub mod geom_morpher;` (wiring, not a call) and a string literal in `particle_system.rs:1116`. Chain dead-ends at module wiring.

## src/gamebryo2.2/corelibs/nimain/niddsreader.cpp
Payload: `crates/fo3_render/src/facegen.rs` (ledger-mapped fn: `rgb565_to_rgb8`, facegen.rs:543)
### 判定: 呼ばれている ✅

Call chain: `rgb565_to_rgb8` (:543) ← `decode_bc1` (:325), `decode_bc2` (:402), `decode_bc3` (:501) ← `decode_dds_to_rgba8` (`facegen.rs:253`) ← viewer actor loading: `fo3_render::decode_dds_to_rgba8(&dds_bytes)` (`crates/fo3_viewer/src/loader/actor.rs:266`), in the same live function family as `parse_geometry_morph` (`actor.rs:192`) and `synthesize_head_diffuse` (`actor.rs:269`) ← `build_scene_actors` (actor.rs:172) ← `loader/cell.rs:552 build_scene_actors(...)` during cell load ← `load_scene` (`loader/mod.rs:112`) ← `app/init.rs:148` / streaming `app/update.rs:431`. (In-render use also exists: `scene/traversal.rs:409 crate::facegen::apply_geometry_morph`.)

## src/gamebryo2.2/corelibs/nimain/niobjectnet.cpp
Payload: `crates/fo3_nif/src/blocks/node.rs` (ledger-mapped: `NiObjectNET::read`)
### 判定: 呼ばれている ✅

Call chain: `NifFile::read` (`fo3_nif/src/file.rs:22`) → dispatch `"NiNode" => NiNode::read` (`file.rs:39`) → `NiAVObject::read` (node.rs) → `NiObjectNET::read(reader)` (`node.rs:150`; `NiObjectNET` struct :17, `read_with_version` :44). `NifFile::read` is on every live NIF path: `loader/mod.rs:168` (`load_scene`), `loader/actor.rs:188-190`, `anim.rs:47-156`, `player/locomotion.rs:125`, etc.

## src/gamebryo2.2/corelibs/nisystem/nibinaryloadsave_h_unit.cpp
Payload: `crates/fo3_nif/src/types.rs` (ledger-mapped fn: `KeyGroup<bool>::read`, types.rs:434)
### 判定: 呼ばれている ✅

Call chain: `KeyGroup<bool>::read` (`types.rs:434`, `impl KeyGroup<bool>`) ← `NiBoolData::read` — `data: KeyGroup::<bool>::read(reader)?` (`blocks/particles.rs:291`) ← `NifFile::read` dispatch `"NiBoolData" => NiBoolData::read` (`file.rs:786-787`) ← live scene/actor NIF loading as above. The rest of types.rs is on the same parse path (e.g. `Vector3::read` / `Matrix33::read` called from `NiAVObject::read`, node.rs:176-177).

## src/unmapped/bhkrigidbody.cpp
Payload: `crates/fo3_nif/src/blocks/bhk.rs`, `crates/fo3_physics/src/rapier/adapter.rs`
### 判定: 呼ばれている ✅

Call chain (both payload halves):
- Parse: `NifFile::read` dispatch `"bhkRigidBody" => BhkRigidBody::read` (`file.rs:183-184`; `"bhkRigidBodyT"` :193-194) → `NifBlock::BhkRigidBody` → collision extraction on scene load.
- Physics conversion: `loader::load_scene` path → `physics_world.add_nif_collision(&col_data, ...)` (`loader/mod.rs:178` and `:283`; also `loader/physics.rs:58 add_nif_collision_with_user_data`) → `RapierPhysicsWorld::add_nif_collision` (`fo3_physics/src/rapier/world.rs:217`) → `add_nif_collision_with_user_data` (:228) → `rigid_body_data_to_rapier(body_data, world_pos, world_rot)` (`world.rs:239`, impl `adapter.rs:183`) → `collision_shape_to_rapier(&rb.shape)` (`adapter.rs:188`, impl `adapter.rs:14`).
- The resulting physics world is exercised per-frame in `ViewerState::update` (e.g. `self.controller.physics_world.cast_ray_interaction` `app/update.rs:765`, cell unload/rollback :131/:372) and by the player controller.

## src/gamebryo2.2/corelibs/nianimation/nibsplinebasis.cpp
Payload: `crates/fo3_render/src/animation.rs` (BL-02); ledger-mapped row also cites `fo3_nif/src/blocks/animation.rs NiBSplineBasisData::read`
### 判定: 呼ばれている ✅ (both payload readings reach live code)

Call chains:
- NIF side: `NiBSplineBasisData::read` ← `NifFile::read` dispatch `"NiBSplineBasisData"` (`file.rs:435-436`); likewise `"NiBSplineCompTransformInterpolator"` (`file.rs:455-457`), whose sampled data feeds the render side below.
- Render side: `ViewerState::update` (`app/update.rs` ~:635) → `self.anim.update(dt, &device, &queue, &mut self.scene)` → `AnimState::update` (`crates/fo3_viewer/src/anim.rs:210`) → `player.update(kf_nif, dt, &mut self.anim_pose)` (`anim.rs:223`) → `AnimationPlayer::update` (`animation.rs:851`) → `apply_pose(kf, pose, current_time)` (`animation.rs:982`, call site :1008; also `sample_bone_transform` :746 → :764) → `sample_bspline_transform_interpolator` (`animation.rs:440`) → `evaluate_bspline_channel` (:326; calls at :477/:502/:520) → `CubicSplineBasis::new(num_points)` + `basis.compute_basis_weights(normalized)` (`animation.rs:359-360`; impl :120/:146).
- Caveat (recorded, does not change the verdict): the render-side chain executes when an animation target with a KF/skeleton is loaded (`AnimState` fields are `Option`s populated in `AnimState::new`, init.rs:162); it is a genuine reachable path from the per-frame update, not dead code. The NIF-side chain executes on any scene/anim NIF parse containing the block.

---

## Method notes
- Every search on the PC was scoped to a single crate directory; no recursive whole-disk searches were run.
- "Wiring ≠ calling" was applied throughout: `pub mod` / `pub use` re-exports (fo3_render lib.rs, fo3_ui lib.rs:84-85, fo3_physics rapier/mod.rs:7) were never counted as call evidence; each ✅ above ends in an actual call expression on a live path, and each ❌ names the exact point where the chain stops (test-only callers, or module wiring with zero callers).
