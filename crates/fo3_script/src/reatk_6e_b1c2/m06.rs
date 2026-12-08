//! Render-system initialisation and command construction (ordered event logs).

// VA 0x006e9ba0 (pure part): render flag word. Bits 1,2,4,8 from the four settings
// (each == 1), bit 0x10 always, and the canopy bit 0x20 OR'ed in last when the canopy
// setting is set and the shader level is at least 2.
pub fn render_flags(s680: i32, sa64: i32, s6ac: i32, s658: i32, canopy: bool, shader_level: i32) -> u32 {
    let mut f: u32 = 0x10;
    if s680 == 1 {
        f |= 1;
    }
    if sa64 == 1 {
        f |= 2;
    }
    if s6ac == 1 {
        f |= 4;
    }
    if s658 == 1 {
        f |= 8;
    }
    if canopy && shader_level >= 2 {
        f |= 0x20;
    }
    f
}

// VA 0x006e9ba0 (pure part): extra-bits word: 8 when the first setting is set, OR 2
// when the second is set.
pub fn extra_bits(first: bool, second: bool) -> u32 {
    let mut eb = if first { 8 } else { 0 };
    if second {
        eb |= 2;
    }
    eb
}

pub fn render_system_init(
    canopy: bool,
    has_overlay: bool,
    globals: &mut RenderGlobals,
    get_camera: &mut dyn FnMut() -> u32,
    source_value: u32,
    get_flag_a70: &mut dyn FnMut() -> u8,
    log: &mut Vec<String>,
) {
    log.push("create_world".to_string());
    log.push("create_root".to_string());
    log.push("set_shader_root".to_string());
    log.push("set_shader_path".to_string());
    log.push("init_shaders".to_string());
    log.push("set_viewport".to_string());
    log.push("set_byte0".to_string());
    log.push("register_root".to_string());
    for slot in ["acc88", "acc8c", "acc90", "acc94"] {
        log.push(format!("shadow_scene:{slot}"));
    }
    log.push("shadow_scene:get1".to_string());
    log.push("flag_ce=0".to_string());
    log.push("flag_cd=0".to_string());
    log.push("set_render_flags".to_string());
    log.push("set_extra_bits".to_string());
    log.push("set_cull_callback".to_string());
    globals.f0 = 0.0;
    globals.camera = get_camera();
    log.push("attach_root".to_string());
    log.push("create_alpha_node".to_string());
    log.push("create_value_node".to_string());
    log.push("set_at:0".to_string());
    log.push("create_bound_node".to_string());
    log.push("set_at:1".to_string());
    let _ = canopy; // identical arms: the pair below is unconditional in effect
    log.push("canopy_a".to_string());
    log.push("canopy_b".to_string());
    log.push("create_named_node".to_string());
    log.push("set_at:2".to_string());
    log.push("attach_child_a".to_string());
    log.push("attach_child_b".to_string());
    log.push("attach_child_c".to_string());
    globals.b48 = source_value;
    log.push("attach_lod_child".to_string());
    log.push("set_at:3".to_string());
    log.push("set_at:5".to_string());
    log.push("world_update".to_string());
    log.push("set_screen_parent".to_string());
    if !has_overlay {
        log.push("create_overlay".to_string());
    }
    globals.flag_a70 = get_flag_a70();
    log.push("final_call".to_string());
}

// VA 0x006f6630: command construction. The parent pre-call happens only when a parent
// exists; the trailing extra lookup dereferences the parent unconditionally in the
// original (recorded in STATUS as an unguarded use, modelled here as a seam value).
pub fn command_build(has_parent: bool, extra: Option<u64>, value: f32, log: &mut Vec<String>) {
    if has_parent {
        log.push("parent_pre".to_string());
    }
    log.push("alloc_command31".to_string());
    log.push("flags_or6".to_string());
    log.push("build_first".to_string());
    log.push("attach_first".to_string());
    log.push("drop_first".to_string());
    log.push("build_second".to_string());
    log.push("attach_second".to_string());
    log.push("param_zero".to_string());
    log.push("param_form".to_string());
    log.push("form_flag_true".to_string());
    log.push("drop_second".to_string());
    log.push("command_zero".to_string());
    if extra.is_some() {
        log.push("attach_extra".to_string());
    }
    log.push(format!("parent_value:{value}"));
    log.push("install_command".to_string());
}


// VA 0x006e9ba0 (flow): creation / attachment order of the startup scene objects.
// Both arms of the canopy test perform the same two calls in the original, so the
// event pair appears exactly once regardless of the setting.
pub struct RenderGlobals {
    pub f0: f32,
    pub camera: u32,
    pub b48: u32,
    pub flag_a70: u8,
}