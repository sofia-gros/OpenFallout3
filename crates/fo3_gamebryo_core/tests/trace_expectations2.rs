//! Trace-derived expectations for m05..m09.
use fo3_gamebryo_core::reatk_b1_6e0000d2::m05::*;
use fo3_gamebryo_core::reatk_b1_6e0000d2::m06::*;
use fo3_gamebryo_core::reatk_b1_6e0000d2::m07::*;
use fo3_gamebryo_core::reatk_b1_6e0000d2::m08::*;
use fo3_gamebryo_core::reatk_b1_6e0000d2::m09::*;
use std::collections::VecDeque;

// ---------- m05 camera ----------
#[derive(Default)]
struct CamRec {
    log: Vec<String>,
    flags: VecDeque<u32>,
    roots: VecDeque<Option<usize>>,
    paused: bool,
    has_active: bool,
}

impl CameraFx for CamRec {
    fn guard_enter(&mut self) { self.log.push("guard".into()); }
    fn scene_camera(&mut self) -> usize { 900 }
    fn camera_far_near(&mut self, _c: usize) -> f32 { 2.5 }
    fn camera_viewport(&mut self, _c: usize) -> u32 { 42 }
    fn camera_translation(&mut self, _c: usize) -> [f32; 3] { [7.0, 8.0, 9.0] }
    fn camera_rotation(&mut self, _c: usize) -> [f32; 9] { [0.0; 9] }
    fn camera_set_far_near(&mut self, _c: usize, v: f32) { self.log.push(format!("farnear:{v}")); }
    fn camera_copy_frustum(&mut self, _d: usize, _s: usize) { self.log.push("frustum".into()); }
    fn camera_set_viewport(&mut self, _c: usize, v: u32) { self.log.push(format!("vp:{v}")); }
    fn camera_set_translation(&mut self, _c: usize, v: [f32; 3]) { self.log.push(format!("trans:{:?}", v)); }
    fn camera_set_rotation(&mut self, _c: usize, _v: [f32; 9]) { self.log.push("rot".into()); }
    fn player_node(&mut self, second: bool) -> usize { self.log.push(format!("node:{second}")); if second { 2 } else { 1 } }
    fn player_alternate_angle(&mut self) -> f32 { 0.5 }
    fn player_has_active(&mut self) -> bool { self.has_active }
    fn node_flags(&mut self, _n: usize) -> u32 { self.flags.pop_front().unwrap_or(0) }
    fn node_clear_flag(&mut self, _n: usize, m: u32) { self.log.push(format!("clear:{m}")); }
    fn node_translation(&mut self, _n: usize) -> [f32; 3] { [1.0, -2.0, 3.0] }
    fn node_center(&mut self, _n: usize) -> [f32; 3] { [4.0, 5.0, 6.0] }
    fn node_set_center(&mut self, _n: usize, v: [f32; 3]) { self.log.push(format!("center:{:?}", v)); }
    fn node_update(&mut self, _n: usize) { self.log.push("nupdate".into()); }
    fn node_set_radius(&mut self, _n: usize, v: f32) { self.log.push(format!("radius:{v}")); }
    fn node_sub_translation(&mut self, _n: usize, o: [f32; 3]) { self.log.push(format!("sub:{:?}", o)); }
    fn target_cc(&mut self) -> bool { true }
    fn same_targets(&mut self) -> bool { true }
    fn scene_set_camera_viewport(&mut self, v: u32) { self.log.push(format!("scenevp:{v}")); }
    fn scene_update(&mut self, _a: f32, _x: bool, _y: bool, _z: i32) { self.log.push("sceneupdate".into()); }
    fn manager_paused(&mut self) -> bool { self.paused }
    fn anchor_translation(&mut self) -> [f32; 3] { [10.0, 10.0, 10.0] }
    fn current_root_node(&mut self) -> usize { 555 }
    fn current_root(&mut self) -> Option<usize> { self.roots.pop_front().unwrap_or(None) }
    fn root_singleton(&mut self) -> usize { 555 }
    fn set_sync_flag(&mut self, v: bool) { self.log.push(format!("sync:{v}")); }
    fn set_global_camera_pos(&mut self, v: [f32; 3]) { self.log.push(format!("gcam:{:?}", v)); }
    fn set_global_origin(&mut self, v: [f32; 3]) { self.log.push(format!("gorig:{:?}", v)); }
    fn render_submit(&mut self, _c: usize, _a: i32, _n: usize, _b: i32, _d: i32, _r: usize, _e: i32, ch: i32, _f: i32) {
        self.log.push(format!("submit:{ch}"));
    }
    fn render_marker(&mut self, _f: bool, ch: i32) { self.log.push(format!("marker:{ch}")); }
}

#[test]
fn camera_xor_branch_taken() {
    // flags sequence: false-node=0 (bit clear), true-node=1 (bit set) -> branch A true
    let mut fx = CamRec { flags: VecDeque::from(vec![0, 1]), roots: VecDeque::from(vec![None]), ..Default::default() };
    let mut g = CameraGlobals { flag_f216: false, sync_flag: false, viewport_global: 3, center_global: [9.0, 9.0, 9.0], resource: 1 };
    update_camera(&mut g, 800, &mut fx);
    assert!(g.sync_flag);
    assert!(fx.log.contains(&"farnear:2.5".to_string()));
    assert!(fx.log.contains(&"trans:[9.0, 12.0, 7.0]".to_string()));
    assert!(fx.log.contains(&"submit:22".to_string()));
    assert_eq!(fx.log.last().unwrap(), "marker:22");
}

#[test]
fn camera_xor_branch_not_taken() {
    // both nodes bit set: clause A false (first check), clause B false (last check 1)
    let mut fx = CamRec { flags: VecDeque::from(vec![1, 1, 1]), roots: VecDeque::from(vec![Some(555), Some(555)]), ..Default::default() };
    let mut g = CameraGlobals { flag_f216: false, sync_flag: true, viewport_global: 3, center_global: [0.0; 3], resource: 1 };
    update_camera(&mut g, 800, &mut fx);
    assert!(!g.sync_flag);
    assert!(fx.log.contains(&"sync:false".to_string()));
    assert!(fx.log.contains(&"submit:22".to_string()));
}

// ---------- m06 shadow ----------
#[derive(Default)]
struct ShadowRec {
    log: Vec<String>,
    enabled: VecDeque<bool>,
    actors: Vec<ShadowActor>,
    entries: VecDeque<Option<ShadowEntry>>,
    limit: i32,
}

impl ShadowFx for ShadowRec {
    fn shadow_enabled(&mut self) -> bool { self.enabled.pop_front().unwrap_or(false) }
    fn set_shadow(&mut self, v: bool) { self.log.push(format!("shadow:{v}")); }
    fn system_reset_a(&mut self) { self.log.push("resetA".into()); }
    fn system_reset_b(&mut self) { self.log.push("resetB".into()); }
    fn system_finish(&mut self) { self.log.push("finish".into()); }
    fn renderer_set_limit(&mut self, l: i32) { self.log.push(format!("limit:{l}")); }
    fn limit(&mut self) -> i32 { self.limit }
    fn shadow_pass_begin(&mut self) { self.log.push("begin".into()); }
    fn player_first_person(&mut self) -> bool { true }
    fn player_extra_check(&mut self) -> bool { false }
    fn player_hidden_check(&mut self) -> bool { false }
    fn player_node(&mut self, second: bool) -> usize { if second { 0 } else { 10 } }
    fn system_add(&mut self, n: usize) -> usize { self.log.push(format!("add:{n}")); 100 + n }
    fn system_set_player_shadow(&mut self, s: usize) { self.log.push(format!("pshadow:{s}")); }
    fn list_lock(&mut self) { self.log.push("lock".into()); }
    fn list_unlock(&mut self) { self.log.push("unlock".into()); }
    fn actor_list(&mut self) -> Vec<ShadowActor> { self.actors.clone() }
    fn scene_camera(&mut self) -> usize { 1 }
    fn view_of_scene(&mut self) -> usize { 2 }
    fn view_set_camera(&mut self, _v: usize, _c: usize) {}
    fn view_copy_state(&mut self, _v: usize, _c: usize) {}
    fn system_restore_view(&mut self, _v: usize) {}
    fn node_hidden(&mut self, _n: usize) -> bool { false }
    fn node_set_hidden(&mut self, _n: usize, _v: bool) {}
    fn node_update(&mut self, _n: usize) {}
    fn special_node(&mut self) -> usize { 0 }
    fn gate_flag(&mut self) -> bool { false }
    fn set_special_flag(&mut self, _v: bool) {}
    fn first_shadow(&mut self) -> Option<ShadowEntry> { self.entries.pop_front().unwrap_or(None) }
    fn next_shadow(&mut self) -> Option<ShadowEntry> { self.entries.pop_front().unwrap_or(None) }
    fn shadow_fade(&mut self, _e: usize, _v: f32, _f: bool) {}
    fn shadow_render_a(&mut self, _e: usize, _m: i32, _p: [f32; 3]) {}
    fn shadow_render_b(&mut self, _e: usize, _v: usize) {}
    fn shadow_render_c(&mut self, _e: usize, _v: usize, _s: i32) {}
    fn shadow_render_d(&mut self, _e: usize) {}
    fn shadow_render_e(&mut self, _e: usize, _o: usize) {}
    fn shadow_render_f(&mut self, _e: usize) {}
    fn system_register(&mut self, _e: usize) {}
    fn global_flag_value(&mut self) -> bool { false }
    fn marker_a(&mut self, _a: i32, ch: i32) { self.log.push(format!("ma:{ch}")); }
    fn marker_b(&mut self, _a: i32, ch: i32) { self.log.push(format!("mb:{ch}")); }
    fn finalize(&mut self) { self.log.push("finalize".into()); }
}

#[test]
fn shadow_disabled_marks_channels() {
    let mut fx = ShadowRec { enabled: VecDeque::from(vec![false, false]), ..Default::default() };
    let mut g = ShadowGlobals::default();
    update_shadows(&mut g, &mut fx);
    assert_eq!(
        fx.log,
        ["ma:17", "mb:17", "ma:18", "mb:18", "ma:19", "mb:19", "ma:20", "mb:20", "finalize"]
    );
}

#[test]
fn shadow_limit_zero_finishes() {
    let mut fx = ShadowRec { enabled: VecDeque::from(vec![false, true]), limit: 0, ..Default::default() };
    let mut g = ShadowGlobals { flag_f9f8: true, ..Default::default() };
    update_shadows(&mut g, &mut fx);
    assert_eq!(fx.log, ["begin", "resetB", "limit:0", "finish", "finalize"]);
}

#[test]
fn shadow_actor_filtering() {
    let actors = vec![
        ShadowActor { node: 21, has_3d: true, bound_present: true, casts: true, state: 0, hidden_check: false, dimensions: Some([2.0, 1.0, 1.0]), radius: Some(5.0) }, // 2*3=6 > 5 -> add
        ShadowActor { node: 22, has_3d: true, bound_present: true, casts: true, state: 4, hidden_check: false, dimensions: Some([9.0, 9.0, 9.0]), radius: Some(1.0) }, // state 4 -> skip
        ShadowActor { node: 23, has_3d: true, bound_present: true, casts: true, state: 0, hidden_check: false, dimensions: Some([1.0, 1.0, 1.0]), radius: Some(5.0) }, // 3 > 5 false -> skip
    ];
    let mut fx = ShadowRec { enabled: VecDeque::from(vec![false, true]), limit: 3, actors, ..Default::default() };
    let mut g = ShadowGlobals { flag_f9f8: true, ..Default::default() };
    update_shadows(&mut g, &mut fx);
    assert!(fx.log.contains(&"add:10".to_string())); // player
    assert!(fx.log.contains(&"add:21".to_string()));
    assert!(!fx.log.contains(&"add:22".to_string()));
    assert!(!fx.log.contains(&"add:23".to_string()));
    assert_eq!(fx.log.last().unwrap(), "finalize");
}

// ---------- m07 end frame ----------
#[derive(Default)]
struct EndRec {
    log: Vec<String>,
    width: i32,
    height: i32,
    twidth: i32,
    theight: i32,
    mem: usize,
    flags: Vec<i32>,
}

impl EndFrameFx for EndRec {
    fn modifier_begin(&mut self, k: i32, _f: bool, line: i32) { self.log.push(format!("mod:{k}:{line}")); }
    fn player_field_present(&mut self) -> bool { true }
    fn player_node_present(&mut self) -> bool { true }
    fn enter_critical(&mut self) { self.log.push("enter".into()); }
    fn leave_critical(&mut self) { self.log.push("leave".into()); }
    fn profiler_reset(&mut self) { self.log.push("preset".into()); }
    fn renderer_release_target(&mut self, t: usize) { self.log.push(format!("release:{t}")); }
    fn renderer_get_target(&mut self, m: i32, _a: i32, _b: i32, _c: i32) -> usize { self.log.push(format!("get:{m}")); 300 }
    fn default_width(&mut self) -> i32 { self.width }
    fn default_height(&mut self) -> i32 { self.height }
    fn target_width(&mut self) -> i32 { self.twidth }
    fn target_height(&mut self) -> i32 { self.theight }
    fn clamp_floor(&mut self, v: f32, floor: f32) -> f32 { v.max(floor) }
    fn scene_camera(&mut self) -> usize { 400 }
    fn camera_set_viewport_inline(&mut self, _c: usize, r: [f32; 4]) { self.log.push(format!("vpi:{:?}", r)); }
    fn camera_set_viewport(&mut self, _c: usize, v: u32) { self.log.push(format!("vp:{v}")); }
    fn modifier_fetch(&mut self) -> usize { self.mem }
    fn current_setting(&mut self) -> usize { 500 }
    fn apply_setting(&mut self, s: usize) { self.log.push(format!("apply:{s}")); }
    fn apply_modifier(&mut self, m: usize, _s: f32, _x: i32) { self.log.push(format!("applymod:{m}")); }
    fn reset_sky(&mut self, _m: i32) { self.log.push("sky".into()); }
    fn render_check(&mut self) -> bool { true }
    fn query_flag(&mut self, id: i32, _m: i32) -> bool { self.flags.contains(&id) }
    fn render_pass(&mut self, _t: usize, _m: i32, old: bool) { self.log.push(format!("pass:{old}")); }
    fn ui_present(&mut self) -> bool { false }
    fn ui_flags(&mut self) -> u32 { 0 }
    fn current_camera(&mut self) -> usize { 1 }
    fn current_root(&mut self) -> usize { 2 }
    fn accumulator(&mut self) -> usize { 3 }
    fn accumulator_prepare(&mut self, _a: usize, _g: usize) {}
    fn cull_set_camera(&mut self, _c: usize) {}
    fn cull_set_accumulator(&mut self, _a: usize) {}
    fn cull_render_a(&mut self, _c: usize, _r: usize) {}
    fn cull_render_b(&mut self, _c: usize, _a: usize, _m: i32) {}
    fn marker_a(&mut self, _a: i32, ch: i32) { self.log.push(format!("ma:{ch}")); }
    fn marker_b(&mut self, _a: i32, ch: i32) { self.log.push(format!("mb:{ch}")); }
    fn profiler_flush(&mut self) { self.log.push("flush".into()); }
}

#[test]
fn end_frame_mismatch_viewport() {
    let mut fx = EndRec { width: 800, height: 600, twidth: 400, theight: 300, mem: 0, ..Default::default() };
    let mut st = EndFrameState { render_target: 111, ..Default::default() };
    render_end_frame(&mut st, 600, &mut fx);
    assert_eq!(
        fx.log,
        ["mod:13:7193", "enter", "preset", "release:111", "get:6", "vpi:[0.0, 2.0, 2.0, 0.0]", "apply:500", "pass:true", "ma:23", "mb:23", "flush", "vpi:[0.0, 1.0, 1.0, 0.0]", "leave"]
    );
    assert!(st.flag_f1);
    assert_eq!(st.render_target, 300);
}

#[test]
fn end_frame_flag_3f5_forces_old_false() {
    let mut fx = EndRec { width: 400, height: 300, twidth: 400, theight: 300, mem: 700, flags: vec![0x3f5], ..Default::default() };
    let mut st = EndFrameState::default();
    render_end_frame(&mut st, 600, &mut fx);
    assert!(fx.log.contains(&"pass:false".to_string()));
    assert!(fx.log.contains(&"applymod:700".to_string()));
    // second apply uses mem (700), not the current setting (500)
    let applies: Vec<&String> = fx.log.iter().filter(|s| s.starts_with("apply:")).collect();
    assert_eq!(applies, [&"apply:500".to_string(), &"apply:700".to_string()]);
}

// ---------- m08 main loop ----------
#[derive(Default)]
struct LoopRec {
    log: Vec<String>,
    icheck: VecDeque<bool>,
    accum_ready: bool,
}

impl MainLoopFx for LoopRec {
    fn player_node(&mut self, second: bool) -> usize { if second { 2 } else { 1 } }
    fn node_is_active(&mut self, _n: usize) -> bool { false }
    fn node_set_active(&mut self, _n: usize, _v: bool) {}
    fn end_frame_render(&mut self) { self.log.push("efr".into()); }
    fn tick_global(&mut self) { self.log.push("tick".into()); }
    fn enter_critical(&mut self) { self.log.push("enter".into()); }
    fn leave_critical(&mut self) { self.log.push("leave".into()); }
    fn profiler_reset(&mut self) { self.log.push("preset".into()); }
    fn pending_work(&mut self) -> bool { false }
    fn flush_pending(&mut self) { self.log.push("flushp".into()); }
    fn interface_check(&mut self, _id: i32) -> bool { self.icheck.pop_front().unwrap_or(false) }
    fn interface_clear(&mut self, id: i32, _m: i32) { self.log.push(format!("iclear:{id}")); }
    fn menu_reset(&mut self, _a: i32, _b: i32) { self.log.push("mreset".into()); }
    fn world_reset(&mut self) { self.log.push("wreset".into()); }
    fn delta_time(&mut self) -> f32 { 0.5 }
    fn self_reset(&mut self) { self.log.push("sreset".into()); }
    fn ui_present(&mut self) -> bool { false }
    fn ui_flag_set(&mut self, _b: u32) -> bool { false }
    fn player_node_present(&mut self) -> bool { true }
    fn interface_check_b(&mut self, _id: i32) -> bool { false }
    fn menu_field(&mut self) -> bool { true }
    fn active_action(&mut self) -> Option<usize> { None }
    fn action_flag_global(&mut self) -> bool { false }
    fn action_trigger(&mut self, _a: usize) {}
    fn self_render_pass(&mut self, _t: usize, f: bool, _m: i32) { self.log.push(format!("rpass:{f}")); }
    fn check_bcc0(&mut self) -> bool { false }
    fn check_9160(&mut self) -> bool { true }
    fn query_flag(&mut self, _id: i32, _m: i32) -> bool { false }
    fn marker_a(&mut self, _a: i32, ch: i32) { self.log.push(format!("ma:{ch}")); }
    fn marker_b(&mut self, _a: i32, ch: i32) { self.log.push(format!("mb:{ch}")); }
    fn self_finalize(&mut self) { self.log.push("sfin".into()); }
    fn self_present(&mut self, _m: i32) { self.log.push("present0".into()); }
    fn render_target_present(&mut self) -> bool { false }
    fn self_render_scene(&mut self, _g: usize, _r: usize, _f: bool, _m: i32) { self.log.push("scene".into()); }
    fn renderer_id(&mut self) -> usize { 1 }
    fn scene_global(&mut self) -> usize { 2 }
    fn post_tick_a(&mut self) { self.log.push("pta".into()); }
    fn post_tick_b(&mut self) { self.log.push("ptb".into()); }
    fn post_tick_c(&mut self, _m: i32, _v: usize) { self.log.push("ptc".into()); }
    fn profiler_flush(&mut self) { self.log.push("flush".into()); }
    fn target_release(&mut self, _t: usize) { self.log.push("trel".into()); }
    fn target_decref(&mut self, _t: usize) { self.log.push("tdec".into()); }
    fn input_check(&mut self, _c: i32, _m: i32) -> bool { false }
    fn format_dir_name(&mut self, _c: i32) -> usize { 1 }
    fn create_dir(&mut self, _n: usize) {}
    fn set_capture(&mut self, _v: usize) {}
    fn write_barrier(&mut self) {}
    fn reset_capture(&mut self, _m: i32) {}
    fn tick_global_b(&mut self) { self.log.push("tickb".into()); }
    fn renderer_field(&mut self) -> bool { false }
    fn renderer_query_a(&mut self, _m: i32) -> usize { 0 }
    fn renderer_query_b(&mut self, _m: i32) -> usize { 0 }
    fn device_submit_pair(&mut self, _a: usize, _b: usize) {}
    fn device_scalar(&mut self) -> f32 { 0.0 }
    fn init_device(&mut self) {}
    fn device_cmd_a(&mut self, _a: i32, _b: i32) {}
    fn back_cmd_a(&mut self, _a: i32, _b: i32) {}
    fn back_cmd_b(&mut self, _a: i32, _b: i32) {}
    fn device_cmd_b(&mut self, _a: i32) {}
    fn device_cmd_c(&mut self, _a: i32) {}
    fn device_cmd_d(&mut self, _v: f32) {}
    fn state_cmd(&mut self, _i: i32, _a: &[i64]) {}
    fn present_frame(&mut self) {}
    fn scene_finalize(&mut self) { self.log.push("fin".into()); }
    fn extra_update(&mut self, _m: i32) { self.log.push("extra".into()); }
}

#[test]
fn main_loop_branch_a() {
    let mut fx = LoopRec { icheck: VecDeque::from(vec![false, false]), ..Default::default() };
    let mut st = MainLoopState { time_divisor: 1.0, ..Default::default() };
    run_main_loop_frame(&mut st, &mut fx);
    assert_eq!(st.counter, 0);
    assert!(fx.log.contains(&"rpass:false".to_string()));
    assert_eq!(fx.log.last().unwrap(), "leave");
}

#[test]
fn main_loop_branch_c_markers() {
    // interface checks true, branch_a blocked by rendered_flag, branch_b blocked
    let mut fx = LoopRec { icheck: VecDeque::from(vec![true, true]), ..Default::default() };
    let mut st = MainLoopState { rendered_flag: true, time_divisor: 1.0, counter: 3, ..Default::default() };
    run_main_loop_frame(&mut st, &mut fx);
    assert!(fx.log.contains(&"ma:1".to_string()));
    assert!(fx.log.contains(&"mb:22".to_string()));
    assert!(fx.log.contains(&"sfin".to_string()));
    assert_eq!(st.counter, 4);
}

// ---------- m09 tick ----------
#[derive(Default)]
struct TickRec {
    log: Vec<String>,
    primary: Option<usize>,
    special: Option<(i32, usize)>,
    waiting: bool,
}

impl TickFx for TickRec {
    fn get_primary(&mut self) -> Option<usize> { self.primary }
    fn get_special(&mut self) -> Option<(i32, usize)> { self.special }
    fn set_special_owner(&mut self, _o: usize) { self.log.push("setowner".into()); }
    fn clear_special_owner(&mut self) { self.log.push("clearowner".into()); }
    fn process_present(&mut self) -> bool { true }
    fn set_global_current(&mut self, _a: usize) { self.log.push("current".into()); }
    fn create_record(&mut self, _s: usize, _a: i32, _k: i32, _b: i32) -> i32 { 42 }
    fn dispatcher_register(&mut self, id: i32, h: usize, _f: usize) { self.log.push(format!("reg:{id}:{h}")); }
    fn context_name_value(&mut self) -> u32 { 3 }
    fn compute_value(&mut self, _s: i32, _k: i32, _t: i32, _n: u32, _i: i32, _c: i32, _p: usize) -> (f32, i32) { (9.0, 77) }
    fn process_set_value(&mut self, v: f32) { self.log.push(format!("setval:{v}")); }
    fn component_present(&mut self) -> bool { false }
    fn component_update(&mut self) {}
    fn controller_present(&mut self) -> bool { false }
    fn is_blocked(&mut self) -> bool { false }
    fn controller_check(&mut self) -> bool { false }
    fn player_pos(&mut self) -> [f32; 3] { [0.0; 3] }
    fn self_pos(&mut self) -> [f32; 3] { [0.0; 3] }
    fn vector_length(&mut self, _d: [f32; 3]) -> f32 { 0.0 }
    fn normalize_angle(&mut self, v: f32) -> f32 { v }
    fn controller_turn(&mut self, _p: [f32; 3], _m: i32) {}
    fn controller_set_flag(&mut self, _v: bool) {}
    fn apply_local(&mut self, _d: f32, _m: i32) {}
    fn update_140(&mut self) { self.log.push("u140".into()); }
    fn process_field28(&mut self) -> bool { true }
    fn process_resource(&mut self) -> Option<usize> { None }
    fn resource_field34(&mut self, _r: usize) -> bool { false }
    fn resource_update(&mut self, _r: usize, _m: i32) {}
    fn process_result_valid(&mut self, _m: i32) -> bool { false }
    fn process_target(&mut self, _a: usize) -> Option<usize> { None }
    fn process_is_busy(&mut self) -> bool { false }
    fn root_check(&mut self) -> bool { false }
    fn link_value(&mut self, _i: i32) -> i32 { 0 }
    fn target_set_mode(&mut self, _t: usize, _m: i32, _f: i32) {}
    fn target_start(&mut self, _t: usize, _a: f32, _b: i32, _c: i32, _d: i32, _e: i32, _f: i32) {}
    fn make_replacement(&mut self) -> Option<usize> { None }
    fn primary_check(&mut self, _p: usize) -> bool { true }
    fn process_is_done(&mut self) -> bool { false }
    fn process_notify(&mut self, _a: usize, _x: i32, _y: i32, _z: i32, _w: i32, _v: i32) { self.log.push("notify".into()); }
}

#[test]
fn tick_no_primary_returns() {
    let mut fx = TickRec::default();
    let mut st = TickState::default();
    tick_actor(&mut st, 1, 2, 0.1, None, false, 100, 200, 300, false, &mut fx);
    assert!(fx.log.is_empty());
}

#[test]
fn tick_ctx_source_registers_and_clears_waiting() {
    let mut fx = TickRec { primary: Some(5), special: Some((0x1c, 0)), ..Default::default() };
    let mut st = TickState { active: true, waiting: true, ..Default::default() };
    let ctx = TickContext { source: Some(9), flag: true, count: 1, topic: 2, index: 3, kind: 4, speaker: 5 };
    tick_actor(&mut st, 1, 2, 0.1, Some(ctx), true, 100, 200, 300, false, &mut fx);
    // source present -> register created(42) with handler_a(100); ready=false so no compute
    assert_eq!(fx.log, ["current", "reg:42:100", "u140", "setowner", "notify"]);
    assert!(!st.waiting);
    assert!(!st.active);
    assert!(st.last_flag);
}

#[test]
fn tick_ctx_waiting_computes_and_registers_rec() {
    let mut fx = TickRec { primary: Some(5), ..Default::default() };
    let mut st = TickState { active: true, waiting: true, ..Default::default() };
    let ctx = TickContext { source: None, flag: false, count: 1, topic: 2, index: 3, kind: 4, speaker: 5 };
    tick_actor(&mut st, 1, 2, 0.1, Some(ctx), true, 100, 200, 300, false, &mut fx);
    // compute returns rec id 77 -> both registrations use 77, then set value
    assert_eq!(fx.log, ["current", "reg:77:200", "reg:77:300", "setval:9", "u140"]);
}
