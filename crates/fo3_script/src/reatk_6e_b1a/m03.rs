//! m03: 0x006e9530, 0x006ead80, 0x006ec4e0, 0x006ecba0, 0x006ed270,
//! 0x006ef0a0, 0x006ef430, 0x006f00a0.
use crate::reatk_6e_b1a::{e, Log};

// ---- 0x006e9530: main startup sequence ----
pub struct StartupRun {
    pub thread_count: i32,
    pub has_reset_obj: bool,
    pub reset_flag: bool,
    pub flag_ef94: bool,
    pub manager: u32,
    pub context: u32,
}

pub fn startup_run(
    argument: u32,
    st: &StartupRun,
    log: &mut Log,
    stage_first: &mut dyn FnMut(u32, u32, bool, bool) -> u32,
    menu_check: &mut dyn FnMut(i32, i32) -> bool,
) {
    let concurrent = st.thread_count >= 2;
    if st.has_reset_obj {
        if st.reset_flag {
            e(log, "reset_4c170()".into());
        }
        e(log, "stage_dd50(3)".into());
    }
    let result = stage_first(st.context, argument, false, concurrent);
    e(log, format!("stage_5e90(ctx,{argument},false,{concurrent})->{result}"));
    e(log, format!("stage_6580(mgr,ctx,{concurrent},{argument})"));
    if menu_check(0x41e, 0) {
        e(log, "menu_aa50()".into());
    }
    if menu_check(0x3f6, 0) {
        e(log, "menu_aa60()".into());
    }
    if st.flag_ef94 {
        e(log, format!("stage_73f0({concurrent},{result},ctx,{argument})"));
    } else if argument != 0 {
        e(log, "global_aeeb20()".into());
    }
    e(log, format!("stage_7be0({result},mgr,ctx,false)"));
    if menu_check(0x424, 0) {
        e(log, "global_758c0()".into());
    }
}

// ---- 0x006ead80: build a render target through the factory ----
pub struct TargetBuild {
    pub mode: i32,
    pub fov_a: f32,
    pub fov_b: f32,
    pub pair_a: u32,
    pub pair_b: u32,
}

pub fn render_target_build(
    target: u32,
    a2: i32,
    st: &TargetBuild,
    log: &mut Log,
    factory_make: &mut dyn FnMut() -> u32,
) {
    if st.mode != 4 {
        e(log, format!("renderer_eaf0({},0,0,0)", st.fov_a));
    }
    e(log, format!("global_da410({})", st.fov_a));
    e(log, "pair_create(0x101)".into());
    let d = factory_make();
    e(log, format!("factory_make()->{d}"));
    if st.mode != 4 {
        e(log, format!("renderer_eaf0({},0,{d},0)", st.fov_b));
    }
    e(log, "tls_set(0x27)".into());
    e(log, format!("target_8fb0(factory,{d},{a2})->on {target}"));
    if d != 0 {
        e(log, format!("delete({d})"));
    }
    e(log, "tls_restore()".into());
    // Pair destructor runs last: deletes its two held objects in order.
    if st.pair_a != 0 {
        e(log, format!("delete(pair_a={})", st.pair_a));
    }
    if st.pair_b != 0 {
        e(log, format!("delete(pair_b={})", st.pair_b));
    }
}

// ---- 0x006ec4e0: present one frame ----
pub struct FramePresent {
    pub thread_count: i32,
    pub has_reset_obj: bool,
    pub reset_flag: bool,
    pub helper_value: i32,
    pub quiet_flag: bool,
    pub context_field: i32,
    pub flag_ef94: bool,
    pub counter: i32,
    pub manager: u32,
    pub context: u32,
}

pub fn frame_present(
    argument: u32,
    skip: bool,
    st: &mut FramePresent,
    log: &mut Log,
    node_flags: &mut dyn FnMut() -> u32,
    stage_active: &mut dyn FnMut() -> u32,
    stage_state: &mut dyn FnMut() -> bool,
    stage_first: &mut dyn FnMut(u32, bool, bool) -> u32,
    result_surface: &mut dyn FnMut(u32) -> u32,
) {
    let flags = node_flags();
    let visible = (flags as u8) & 1;
    let concurrent = st.thread_count >= 2;
    e(log, "pair_b0e0d0(1,1)".into());
    if st.has_reset_obj {
        if st.reset_flag {
            e(log, "reset_4c170()".into());
        }
        e(log, "stage_dd50(3)".into());
    }
    let active = stage_active();
    e(log, format!("stage_5bd0()->{active}"));
    e(log, "stage_5ae0()".into());
    let state = stage_state();
    e(log, format!("stage_6460()->{state}"));
    e(log, "stage_8da0()".into());
    let result = stage_first(argument, false, concurrent);
    e(log, format!("stage_5e90(ctx,{argument},false,{concurrent})->{result}"));
    let ok = visible == 0 && !skip && st.helper_value == 0 && !st.quiet_flag;
    e(log, format!("stage_b5e0({active},{ok},1,{state})"));
    if ok {
        e(log, "stage_65f0()".into());
        if st.context_field == 0 {
            let surf = result_surface(result);
            e(log, format!("surface_ec60(false,{surf})"));
        }
        e(log, format!("stage_6a40(ctx,0,{active},{result})"));
    } else {
        e(log, "counter_d1f0(false,22)".into());
        e(log, "counter_d230(true,22)".into());
    }
    if argument != 0 {
        e(log, "global_aeeb20()".into());
    }
    st.counter = st.counter.wrapping_sub(1);
    e(log, "pair_b0e0d0(0,0)".into());
    if st.flag_ef94 {
        e(log, format!("stage_73f0({concurrent},{result},ctx,{argument})"));
    } else if argument != 0 {
        e(log, "global_aeeb20()".into());
    }
    e(log, format!("stage_7be0({result},mgr,ctx,false)"));
}

// ---- 0x006ecba0: dispatch to one of three frame paths ----
pub fn frame_dispatch(
    a1: u32,
    a2: bool,
    a3: bool,
    flag: bool,
    world_vec: [i32; 3],
    log: &mut Log,
    menu_check: &mut dyn FnMut(i32, i32) -> bool,
) {
    e(log, format!("set_origin({world_vec:?})"));
    if a2 && !menu_check(0x3f5, 0) {
        e(log, format!("path_ab10({a1},{flag})"));
        return;
    }
    if flag {
        e(log, format!("path_ec4e0({a1},{a3})"));
        return;
    }
    e(log, format!("path_ec680({a1},{a3})"));
}

// ---- 0x006ed270: setting object constructor (registers itself) ----
pub struct SettingCtor {
    pub registry_present: bool,
    pub registered: Vec<(String, u32)>,
}

pub fn setting_ctor(name: &str, value: u32, st: &mut SettingCtor, log: &mut Log) {
    e(log, format!("base_init({name},{value})"));
    if !st.registry_present {
        e(log, "registry_alloc()".into());
        e(log, "registry_list_init()".into());
        st.registry_present = true;
    }
    e(log, format!("registry_register({name})"));
    st.registered.push((name.to_string(), value));
}

// ---- 0x006ef0a0: enter a locked state, saving the global limit ----
#[derive(Default)]
pub struct LockState {
    pub locked: bool,
    pub mode: bool,
    pub saved: i32,
}

pub fn state_lock(
    state: &mut LockState,
    locked: bool,
    mode: bool,
    global_limit: &mut i32,
    log: &mut Log,
) {
    e(log, "manager_2820()".into());
    e(log, "menu_58a850()".into());
    if locked {
        e(log, "enter_critical()".into());
    }
    state.locked = locked;
    state.mode = mode;
    state.saved = *global_limit;
    *global_limit = 0x7fff_ffff;
    e(log, "global_6195b0()".into());
}

// ---- 0x006ef430: compute view distance ----
pub struct ViewSettings {
    pub near_value: f32,
    pub mid_value: f32,
    pub mid_ptr_value: f32,
    pub blend: f32,
}

pub struct TesView {
    pub obj_handler_m4: Option<i32>,
    pub camera: Option<f32>,
    pub state_mode: i32,
}

pub fn view_distance(
    flag: bool,
    tes: Option<&TesView>,
    s: &ViewSettings,
    log: &mut Log,
    get_obj: &mut dyn FnMut() -> Option<i32>,
    camera_dist: &mut dyn FnMut() -> f32,
) -> f32 {
    if flag {
        return 20480.0;
    }
    let Some(tes) = tes else {
        return 353840.0;
    };
    // The getter is called twice by the original condition when it yields
    // an object: once for the null test, once for the handler test.
    let first = get_obj();
    e(log, "get_obj()".into());
    let handler_ok = match first {
        None => false,
        Some(_) => {
            let second = get_obj();
            e(log, "get_obj()".into());
            second == Some(0)
        }
    };
    let mut cam = |log: &mut Log| -> Option<f32> {
        if tes.camera.is_some() && tes.state_mode == 1 {
            let t = camera_dist();
            e(log, format!("camera_dist()->{t}"));
            Some(t)
        } else {
            None
        }
    };
    if handler_ok {
        let mut t = match cam(log) {
            Some(mut v) => {
                if v <= 0.0 || v > s.mid_ptr_value {
                    v = s.mid_ptr_value;
                }
                v
            }
            None => s.mid_value,
        };
        t = s.near_value + (t - s.near_value) * ((s.blend - 0.0) / (1.0 - 0.0));
        t
    } else {
        match cam(log) {
            Some(mut v) => {
                if v <= 0.0 || v > 353840.0 {
                    v = 353840.0;
                }
                v
            }
            None => 353840.0,
        }
    }
}

// ---- 0x006f00a0: reference-tracked object constructor ----
pub struct RefCtor {
    pub manager_present: bool,
    pub registry: Vec<u32>,
}

pub fn ref_ctor(data: u32, kind: i32, self_id: u32, st: &mut RefCtor, log: &mut Log) {
    e(log, format!("owner_init({data},{kind})"));
    if !st.manager_present {
        e(log, "manager_alloc()".into());
        st.manager_present = true;
    }
    e(log, format!("manager_add({self_id})"));
    st.registry.push(self_id);
}