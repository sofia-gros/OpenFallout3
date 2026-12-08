//! 0x006eb5e0 (render finish half; the partition half lives in m10).
use crate::reatk_6e_b1d3::m10::{partition, PartitionInput, PartitionSeam, RoomObj};

#[derive(Clone, Default)]
pub struct MainViewState {
    pub split_enabled: bool,
    pub partition: PartitionInput,
    pub effect_enabled: bool,
    pub saved_hidden: bool,
    pub aux_counter: i32,
    pub flag_16f299: bool,
}

pub trait MainViewSeam: PartitionSeam {
    fn set_global_camera(&mut self);
    fn listener_5ffc0(&mut self, listener: u32);
    fn player_node_hidden(&mut self) -> bool;
    fn set_player_node_hidden(&mut self, on: bool);
    fn set_acc_flag(&mut self, which: &str, on: bool);
    fn memory_enter(&mut self, v: i32);
    fn memory_restore(&mut self);
    fn root_camera(&mut self) -> u32;
    fn process_set_cull_camera(&mut self, cam: u32);
    fn process_set_frustum(&mut self, cam: u32);
    fn process_set_accumulator_88(&mut self);
    fn process_set_accumulator_0(&mut self);
    fn graph_00ae5870(&mut self);
    fn compound_clear(&mut self);
    fn has_compound(&mut self) -> bool;
    fn acc88_set_camera(&mut self, cam: u32);
    fn call_adaec0(&mut self);
    fn renderer_set_accumulator_88(&mut self);
    fn render_left(&mut self, cam: u32, list: &[u32]);
    fn call_b0d1f0(&mut self, a: i32, b: i32);
    fn tls_reset(&mut self);
    fn local_render(&mut self, cam: u32, list: &[u32]);
    fn call_b0d230(&mut self, a: i32, b: i32);
    fn call_aef280_root(&mut self, cam: u32);
    fn call_aeedb0(&mut self, cam: u32);
    fn call_b0dfd0(&mut self, a: i32, b: i32);
    fn call_69ff10(&mut self);
    fn finish_interface(&mut self, v: i32);
    fn call_aeecc0(&mut self, cam: u32);
    fn graph_78c030_process(&mut self);
    fn reset_render_state(&mut self);
    fn call_b02b90(&mut self, cam: u32);
    fn other_set_cull_mode(&mut self, on: bool);
    fn other_set_cull_camera(&mut self, cam: u32);
    fn other_set_accumulator_94(&mut self);
    fn aux_camera(&mut self) -> u32;
    fn aux_root(&mut self) -> u32;
    fn aux_root_camera(&mut self) -> u32;
    fn call_aef280_aux(&mut self, cam: u32, root: u32);
    fn call_aef470_aux(&mut self, cam: u32);
    fn call_7244b0(&mut self, v: i32);
    fn call_6e3e60(&mut self, cam: u32);
    fn listener_5fea0(&mut self, listener: u32, cam: u32);
    fn set_render_flags(&mut self, a: bool, b: bool);
}

/// 0x006eb5e0
pub fn render_main_view(
    listener: Option<u32>,
    hide: bool,
    draw_interface: bool,
    st: &MainViewState,
    fx: &mut dyn MainViewSeam,
) {
    fx.set_global_camera();
    if let Some(l) = listener {
        fx.listener_5ffc0(l);
    }
    let saved_visibility = fx.player_node_hidden();
    fx.set_player_node_hidden(true);
    fx.set_acc_flag("88_m38", !hide);
    let effect = st.effect_enabled;
    fx.set_acc_flag("88_m3a", !hide && effect);
    fx.set_acc_flag("8c_m3a", !hide && effect);
    fx.memory_enter(15);
    let camera = fx.root_camera();
    fx.process_set_cull_camera(camera);
    fx.process_set_frustum(camera);
    fx.process_set_accumulator_88();
    if st.split_enabled {
        let (left, right, common) = partition(&st.partition, fx);
        fx.process_set_cull_camera(camera);
        fx.graph_00ae5870();
        if fx.has_compound() {
            fx.compound_clear();
        }
        fx.acc88_set_camera(camera);
        fx.call_adaec0();
        fx.renderer_set_accumulator_88();
        fx.render_left(camera, &left);
        fx.call_b0d1f0(0, 21);
        fx.tls_reset();
        fx.local_render(camera, &right);
        fx.local_render(camera, &common);
        fx.call_b0d230(1, 21);
    } else {
        fx.call_aef280_root(camera);
    }
    fx.call_aeedb0(camera);
    if draw_interface {
        fx.call_b0dfd0(0, 1);
        fx.call_69ff10();
        fx.finish_interface(1);
    }
    fx.call_aeecc0(camera);
    if st.split_enabled {
        fx.graph_78c030_process();
    }
    fx.process_set_accumulator_0();
    fx.memory_restore();
    fx.set_acc_flag("88_m38", false);
    fx.set_acc_flag("88_m3a", false);
    fx.reset_render_state();
    let aux_root_camera = fx.aux_root_camera();
    fx.other_set_cull_mode(true);
    fx.call_b02b90(aux_root_camera);
    let aux_camera = fx.aux_camera();
    fx.other_set_cull_camera(aux_camera);
    fx.other_set_accumulator_94();
    let aux_root = fx.aux_root();
    fx.call_aef280_aux(aux_camera, aux_root);
    fx.call_aef470_aux(aux_camera);
    fx.process_set_accumulator_0();
    fx.other_set_cull_mode(false);
    if st.aux_counter > 1 {
        fx.call_7244b0(0);
    }
    if st.flag_16f299 {
        fx.call_6e3e60(camera);
    }
    if let Some(l) = listener {
        fx.listener_5fea0(l, camera);
    }
    fx.set_render_flags(false, false);
    fx.set_player_node_hidden(saved_visibility);
}

/// Recording seams used by the trace tests.
#[derive(Default)]
pub struct PartitionFx {
    pub log: Vec<String>,
}

impl PartitionSeam for PartitionFx {
    fn cull_check(&mut self, geometry: Option<u32>) -> bool {
        geometry.is_some()
    }
    fn visible_call(&mut self, obj: &RoomObj) {
        self.log.push(format!("visiblecall:{}", obj.id));
    }
}

#[derive(Default)]
pub struct MainViewFx {
    pub partition_fx: PartitionFx,
    pub log: Vec<String>,
}

impl PartitionSeam for MainViewFx {
    fn cull_check(&mut self, geometry: Option<u32>) -> bool {
        geometry.is_some()
    }
    fn visible_call(&mut self, obj: &RoomObj) {
        self.log.push(format!("visiblecall:{}", obj.id));
    }
}

impl MainViewSeam for MainViewFx {
    fn set_global_camera(&mut self) { self.log.push("setglobalcamera".into()); }
    fn listener_5ffc0(&mut self, l: u32) { self.log.push(format!("listener5ffc0:{l}")); }
    fn player_node_hidden(&mut self) -> bool { false }
    fn set_player_node_hidden(&mut self, on: bool) {
        self.log.push(if on { "sethidden:true".into() } else { "restorehidden".into() });
    }
    fn set_acc_flag(&mut self, which: &str, on: bool) { self.log.push(format!("accflag:{which}:{on}")); }
    fn memory_enter(&mut self, v: i32) { self.log.push(format!("memoryenter:{v}")); }
    fn memory_restore(&mut self) { self.log.push("memoryrestore".into()); }
    fn root_camera(&mut self) -> u32 { 2 }
    fn process_set_cull_camera(&mut self, _cam: u32) {}
    fn process_set_frustum(&mut self, _cam: u32) {}
    fn process_set_accumulator_88(&mut self) {}
    fn process_set_accumulator_0(&mut self) {}
    fn graph_00ae5870(&mut self) {}
    fn compound_clear(&mut self) {}
    fn has_compound(&mut self) -> bool { false }
    fn acc88_set_camera(&mut self, _cam: u32) {}
    fn call_adaec0(&mut self) {}
    fn renderer_set_accumulator_88(&mut self) {}
    fn render_left(&mut self, _cam: u32, _list: &[u32]) { self.log.push("renderleft".into()); }
    fn call_b0d1f0(&mut self, _a: i32, _b: i32) {}
    fn tls_reset(&mut self) {}
    fn local_render(&mut self, _cam: u32, _list: &[u32]) { self.log.push("localrender".into()); }
    fn call_b0d230(&mut self, _a: i32, _b: i32) {}
    fn call_aef280_root(&mut self, _cam: u32) { self.log.push("aef280root".into()); }
    fn call_aeedb0(&mut self, _cam: u32) {}
    fn call_b0dfd0(&mut self, _a: i32, _b: i32) {}
    fn call_69ff10(&mut self) {}
    fn finish_interface(&mut self, v: i32) { self.log.push(format!("finishiface:{v}")); }
    fn call_aeecc0(&mut self, _cam: u32) {}
    fn graph_78c030_process(&mut self) {}
    fn reset_render_state(&mut self) {}
    fn call_b02b90(&mut self, _cam: u32) { self.log.push("b02b90".into()); }
    fn other_set_cull_mode(&mut self, on: bool) { self.log.push(format!("othercullmode:{on}")); }
    fn other_set_cull_camera(&mut self, _cam: u32) {}
    fn other_set_accumulator_94(&mut self) {}
    fn aux_camera(&mut self) -> u32 { 3 }
    fn aux_root(&mut self) -> u32 { 4 }
    fn aux_root_camera(&mut self) -> u32 { 5 }
    fn call_aef280_aux(&mut self, _cam: u32, _root: u32) {}
    fn call_aef470_aux(&mut self, _cam: u32) {}
    fn call_7244b0(&mut self, _v: i32) {}
    fn call_6e3e60(&mut self, _cam: u32) {}
    fn listener_5fea0(&mut self, _l: u32, _cam: u32) {}
    fn set_render_flags(&mut self, _a: bool, _b: bool) {}
}