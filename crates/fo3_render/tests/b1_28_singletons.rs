use fo3_render::localmap::{render_cell_map, MapSeams, Step};

// ---------- Local map ----------
#[derive(Default)]
struct MapDouble {
    shader: Option<u32>,
    output: Option<u32>,
    outside: bool,
    water: Option<u32>,
    child: Option<u32>,
    bg: [f32; 4],
    bg_sets: Vec<[f32; 4]>,
}
impl MapSeams for MapDouble {
    fn get_old_accumulator(&mut self) -> u32 { 7 }
    fn create_shader_texture(&mut self) -> Option<u32> { self.shader }
    fn create_output_texture(&mut self) -> Option<u32> { self.output }
    fn get_background(&mut self) -> [f32; 4] { self.bg }
    fn set_background(&mut self, c: [f32; 4]) { self.bg_sets.push(c); }
    fn get_disable_light_update(&mut self) -> bool { false }
    fn set_disable_light_update(&mut self, _v: bool) {}
    fn frame_state_is_zero(&mut self) -> bool { self.outside }
    fn water_node(&mut self) -> Option<u32> { self.water }
    fn get_app_culled(&mut self, _n: u32) -> bool { false }
    fn set_app_culled(&mut self, _n: u32, _v: bool) {}
    fn trees_enabled(&mut self) -> bool { true }
    fn set_trees_enabled(&mut self, _v: bool) {}
    fn begin_texture_outside(&mut self, _t: u32) {}
    fn begin_texture_inside(&mut self, _t: u32) {}
    fn end_texture_outside(&mut self) {}
    fn end_texture_inside(&mut self) {}
    fn new_accumulator(&mut self) -> u32 { 9 }
    fn render_scene(&mut self, _t: u32) {}
    fn render_flush(&mut self) {}
    fn image_effect(&mut self, _i: usize) -> u32 { 3 }
    fn apply_image_effect(&mut self, _e: u32, _f: u32, _t: u32) {}
    fn set_render_no_shader(&mut self) {}
    fn release_texture(&mut self, _t: Option<u32>) {}
    fn restore_accumulator(&mut self, _o: u32) {}
    fn child6(&mut self) -> Option<u32> { self.child }
    fn scene_node(&mut self) -> u32 { 5 }
}

#[test]
fn t_map_full_pipeline_outside() {
    let mut d = MapDouble { shader: Some(1), output: Some(2), outside: true, water: Some(4), child: Some(6), ..Default::default() };
    let mut log = vec![];
    let r = render_cell_map(&mut d, &mut log);
    assert_eq!(r, Some(2));
    assert_eq!(log[0], Step::EnterMemoryContext);
    assert!(log.contains(&Step::BeginShaderOutside));
    assert!(log.contains(&Step::RenderChild6));
    assert_eq!(log[log.len() - 1], Step::RestoreOldAccumulator);
    assert_eq!(d.bg_sets[0], [0.0, 0.0, 0.0, 1.0]);
    // render scene before child render
    let a = log.iter().position(|s| *s == Step::RenderScene).unwrap();
    let b = log.iter().position(|s| *s == Step::RenderChild6).unwrap();
    assert!(a < b);
}

#[test]
fn t_map_guard_null_output() {
    let mut d = MapDouble { shader: Some(1), output: None, outside: false, ..Default::default() };
    let mut log = vec![];
    let r = render_cell_map(&mut d, &mut log);
    assert_eq!(r, None);
    assert_eq!(
        log,
        vec![
            Step::EnterMemoryContext,
            Step::SaveOldAccumulator,
            Step::ConstructCuller,
            Step::CreateShaderTexture,
            Step::CreateOutputTexture,
            Step::ReleaseShaderTexture,
            Step::StoreResult,
            Step::RestoreOldAccumulator,
        ]
    );
}
