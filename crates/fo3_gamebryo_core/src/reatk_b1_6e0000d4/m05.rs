//! 006e6a40: startup view render. Callees are seams recorded in trace
//! order; flag/extra mutations on the node are modelled in ViewState.

#[derive(Default)]
pub struct ViewState {
    pub node_flags: u32,
    pub hidden_flags: u32,
    pub resource_ready: i32,
    pub counter: i32,
    pub node_extra: Option<([f32; 3], f32)>,
    pub out_pos: [f32; 3],
    pub out_origin: [f32; 3],
}

pub struct ViewIn {
    pub context_type: i32,
    pub context_single: i32,
    pub flag_16f216: bool,
    pub port_cond: bool,
    pub hidden_present: bool,
    pub menu_bcc0: bool,
    pub menu_b960: bool,
    pub player_721eb0: bool,
    pub child_present: bool,
    pub menu_present: bool,
    pub menu_is_default: bool,
    pub flag_16ef70: bool,
    pub efb0: i32,
    pub renderer_type: i32,
    pub flag_a099: bool,
    pub scene_mode: i32,
    pub holder_present: bool,
    pub holder_node_hidden: bool,
    pub alternate_angle: f32,
    pub normal_angle: f32,
    pub origin: [f32; 3],
    pub root_center: [f32; 3],
}

pub fn view_default() -> ViewIn {
    ViewIn { context_type: 0, context_single: 0, flag_16f216: false, port_cond: false,
        hidden_present: false, menu_bcc0: false, menu_b960: false, player_721eb0: false,
        child_present: false, menu_present: false, menu_is_default: false,
        flag_16ef70: false, efb0: 0, renderer_type: 0, flag_a099: false, scene_mode: 0,
        holder_present: false, holder_node_hidden: false, alternate_angle: 0.0,
        normal_angle: 0.0, origin: [0.0; 3], root_center: [0.0; 3] }
}

pub fn run_view(inp: &ViewIn, st: &mut ViewState) -> Vec<&'static str> {
    let mut log: Vec<&'static str> = Vec::new();
    st.node_flags &= !1;
    log.push("node_clear_flag");
    log.push("screen_mode22");
    st.resource_ready = 0;
    log.push("heap_scope34");
    if (inp.context_type == 1 || inp.context_type == 2) && inp.context_single == 1 {
        log.push("context_set_mode");
    }
    if inp.flag_16f216 && inp.port_cond {
        log.push("view_port_global");
    } else {
        log.push("view_port_full");
    }
    log.push("scene_aaf0_alt");
    log.push("step_ada410_alt");
    log.push("view_839f90");
    if inp.hidden_present {
        log.push("menu_699c10");
        st.hidden_flags &= !1;
        if inp.menu_bcc0 {
            if inp.menu_b960 && inp.player_721eb0 {
                log.push("active_flags_set");
            }
            log.push("create_effect");
            log.push("camera_aad3a0");
            if inp.child_present {
                log.push("child_clear_flag");
            }
            log.push("menu_699c10");
            log.push("camera_set_effect");
            if inp.menu_b960 && inp.player_721eb0 {
                log.push("attach_first");
                log.push("attach_second");
                log.push("attach_third");
            }
            log.push("attach_active");
            log.push("render_effect");
            log.push("release_camera");
            log.push("camera_aad3d0");
            if inp.menu_b960 && inp.player_721eb0 {
                log.push("active_flags_clear");
            }
        }
    }
    if !inp.menu_present || inp.menu_is_default {
        if !inp.menu_b960 || !inp.player_721eb0 {
            log.push("step_b0dfd0_on");
            log.push("screen_mode22");
            log.push("resource_render");
            st.counter -= 1;
            log.push("step_b0dfd0_off");
        }
    }
    if inp.flag_16ef70 && inp.efb0 >= 2 {
        log.push("heap_scope27");
        if inp.menu_b960 && inp.flag_16ef70 && inp.efb0 >= 2 && inp.player_721eb0 {
            log.push("step_aeeb20");
            log.push("step_c24b70");
            log.push("step_aeec60_6");
            if inp.flag_16f216 {
                log.push("scene_root_61dc20");
            }
        }
        log.push("resource_ae7f00");
        if inp.renderer_type == 0 {
            log.push("step_aeec60_0");
        }
    }
    if inp.flag_a099 {
        log.push("node_settings");
        st.node_flags &= !0x800;
        if st.node_extra.is_none() {
            st.node_extra = Some((inp.origin, 0.0));
            log.push("create_extra");
        }
        st.out_pos = inp.root_center;
        st.out_origin = inp.origin;
    }
    if inp.scene_mode != 4 {
        log.push("scene_aaf0_normal");
    }
    log.push("step_ada410_normal");
    if inp.holder_present {
        if !inp.holder_node_hidden {
            log.push("holder_render");
        }
        log.push("holder_57fea0");
    }
    log.push("scene_aaf0_alt2");
    log.push("step_ada410_alt2");
    log
}
