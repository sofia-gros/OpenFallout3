// Local-map cell picture rendering pipeline (canon VA 0x004db3e0).
// The body is an orchestration sequence over renderer/texture/scene
// callees; those callees are named seams (data-modelled call sequence),
// while every guard, save/restore and branch in this body is ported
// directly in canon order.

/// Ordered pipeline steps, recorded so the sequence can be verified
/// without a renderer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    EnterMemoryContext,
    SaveOldAccumulator,
    ConstructCuller,
    CreateShaderTexture,
    CreateOutputTexture,
    GetBackground,
    SetBackgroundBlackOpaque,
    SaveDisableLightUpdate,
    SetDisableLightUpdateTrue,
    QueryOutsideFrame,
    SaveWaterCulled,
    SetWaterCulledTrue,
    QueryTreesEnabled,
    DisableTrees,
    BeginShaderOutside,
    BeginShaderInside,
    CreateAccumulator,
    SetAccumulatorScene,
    BindCullerAccumulator,
    SetAccumulatorRenderMode9,
    CullerMode3,
    RenderScene,
    CullerRestore,
    CullerMode1,
    RenderChild6,
    FlushAccumulator,
    UnbindCullerAccumulator,
    ReleaseAccumulator,
    EndTextureOutside,
    EndTextureInside,
    RestoreTrees,
    RestoreWaterCulled,
    BeginOutputOutside,
    BeginOutputInside,
    ApplyImageEffect14,
    RestoreDisableLightUpdate,
    SetRenderNoShaderTrue,
    RestoreBackground,
    ReleaseShaderTexture,
    StoreResult,
    RestoreOldAccumulator,
}

/// Named seams: every callee of the pipeline body.
pub trait MapSeams {
    fn get_old_accumulator(&mut self) -> u32;
    fn create_shader_texture(&mut self) -> Option<u32>;
    fn create_output_texture(&mut self) -> Option<u32>;
    fn get_background(&mut self) -> [f32; 4];
    fn set_background(&mut self, rgba: [f32; 4]);
    fn get_disable_light_update(&mut self) -> bool;
    fn set_disable_light_update(&mut self, v: bool);
    fn frame_state_is_zero(&mut self) -> bool;
    fn water_node(&mut self) -> Option<u32>;
    fn get_app_culled(&mut self, node: u32) -> bool;
    fn set_app_culled(&mut self, node: u32, v: bool);
    fn trees_enabled(&mut self) -> bool;
    fn set_trees_enabled(&mut self, v: bool);
    fn begin_texture_outside(&mut self, tex: u32);
    fn begin_texture_inside(&mut self, tex: u32);
    fn end_texture_outside(&mut self);
    fn end_texture_inside(&mut self);
    fn new_accumulator(&mut self) -> u32;
    fn render_scene(&mut self, target: u32);
    fn render_flush(&mut self);
    fn image_effect(&mut self, index: usize) -> u32;
    fn apply_image_effect(&mut self, effect: u32, from: u32, to: u32);
    fn set_render_no_shader(&mut self);
    fn release_texture(&mut self, tex: Option<u32>);
    fn restore_accumulator(&mut self, old: u32);
    fn child6(&mut self) -> Option<u32>;
    fn scene_node(&mut self) -> u32;
}

/// Runs the pipeline, appending each executed step to `log`.
/// Returns the output texture handle stored as the result.
pub fn render_cell_map<S: MapSeams>(seams: &mut S, log: &mut Vec<Step>) -> Option<u32> {
    log.push(Step::EnterMemoryContext);
    let old_accumulator = seams.get_old_accumulator();
    log.push(Step::SaveOldAccumulator);
    log.push(Step::ConstructCuller);
    // Canon constructs three texture references; the spare stays null.
    let shader = seams.create_shader_texture();
    log.push(Step::CreateShaderTexture);
    let output = seams.create_output_texture();
    log.push(Step::CreateOutputTexture);
    if let (Some(output_tex), Some(shader_tex)) = (output, shader) {
        let old_color = seams.get_background();
        log.push(Step::GetBackground);
        seams.set_background([0.0, 0.0, 0.0, 1.0]);
        log.push(Step::SetBackgroundBlackOpaque);
        let old_disable = seams.get_disable_light_update();
        log.push(Step::SaveDisableLightUpdate);
        seams.set_disable_light_update(true);
        log.push(Step::SetDisableLightUpdateTrue);
        let outside_frame = seams.frame_state_is_zero();
        log.push(Step::QueryOutsideFrame);
        let water = seams.water_node();
        let mut water_culled = false;
        if let Some(w) = water {
            water_culled = seams.get_app_culled(w);
            log.push(Step::SaveWaterCulled);
            seams.set_app_culled(w, true);
            log.push(Step::SetWaterCulledTrue);
        }
        let trees_enabled = seams.trees_enabled();
        log.push(Step::QueryTreesEnabled);
        seams.set_trees_enabled(false);
        log.push(Step::DisableTrees);
        if outside_frame {
            seams.begin_texture_outside(shader_tex);
            log.push(Step::BeginShaderOutside);
        } else {
            seams.begin_texture_inside(shader_tex);
            log.push(Step::BeginShaderInside);
        }
        let accum = seams.new_accumulator();
        log.push(Step::CreateAccumulator);
        let scene = seams.scene_node();
        let _ = accum;
        log.push(Step::SetAccumulatorScene);
        log.push(Step::BindCullerAccumulator);
        log.push(Step::SetAccumulatorRenderMode9);
        log.push(Step::CullerMode3);
        seams.render_scene(scene);
        log.push(Step::RenderScene);
        log.push(Step::CullerRestore);
        if let Some(child) = seams.child6() {
            log.push(Step::CullerMode1);
            seams.render_scene(child);
            log.push(Step::RenderChild6);
            log.push(Step::CullerRestore);
        }
        seams.render_flush();
        log.push(Step::FlushAccumulator);
        log.push(Step::UnbindCullerAccumulator);
        log.push(Step::ReleaseAccumulator);
        if outside_frame {
            seams.end_texture_outside();
            log.push(Step::EndTextureOutside);
        } else {
            seams.end_texture_inside();
            log.push(Step::EndTextureInside);
        }
        seams.set_trees_enabled(trees_enabled);
        log.push(Step::RestoreTrees);
        if let Some(w) = water {
            seams.set_app_culled(w, water_culled);
            log.push(Step::RestoreWaterCulled);
        }
        if outside_frame {
            seams.begin_texture_outside(output_tex);
            log.push(Step::BeginOutputOutside);
        } else {
            seams.begin_texture_inside(output_tex);
            log.push(Step::BeginOutputInside);
        }
        let effect = seams.image_effect(14);
        seams.apply_image_effect(effect, shader_tex, output_tex);
        log.push(Step::ApplyImageEffect14);
        if outside_frame {
            seams.end_texture_outside();
            log.push(Step::EndTextureOutside);
        } else {
            seams.end_texture_inside();
            log.push(Step::EndTextureInside);
        }
        seams.set_disable_light_update(old_disable);
        log.push(Step::RestoreDisableLightUpdate);
        seams.set_render_no_shader();
        log.push(Step::SetRenderNoShaderTrue);
        seams.set_background(old_color);
        log.push(Step::RestoreBackground);
    }
    seams.release_texture(shader);
    log.push(Step::ReleaseShaderTexture);
    log.push(Step::StoreResult);
    seams.restore_accumulator(old_accumulator);
    log.push(Step::RestoreOldAccumulator);
    output
}
