// Render target setup and frame presentation. Evidence: bodies
// 006e5e90 and 006ec680.

/// Viewport rectangle (left, right, top, bottom).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RectF {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

/// 0x006e5e90: when the renderer-present flag is set and `skip` is false
/// (heap scope 0x27): create the target via the loader seam with
/// (context, 4, 0, 0, 0), reset it, store it in the global slot; when the
/// context size differs from the target size in either dimension, compute
/// sx = min(context_width * 1.05 / target_width, 1.0) and the analogous
/// sy in double precision, and set the camera port to
/// {0, sx, sy, 0}. Then the mode seam (7, target surface). Otherwise
/// (heap scope 0x26): with an argument, the mode seam receives the context
/// surface when concurrent, else the argument target's surface; without
/// an argument, the clear seam (7, null). Returns the created target id
/// or none.
pub struct SetupEnv {
    pub renderer_present: bool,
    pub context_size: (u32, u32),
    pub target_size: (u32, u32),
    pub target_id: u32,
}

pub fn render_target_setup(
    env: &SetupEnv,
    argument_present: bool,
    skip: bool,
    concurrent: bool,
    log: &mut Vec<String>,
) -> Option<u32> {
    let mut result = None;
    if env.renderer_present && !skip {
        log.push("heap_scope:39".to_string());
        log.push("loader_create:4:0:0:0".to_string());
        log.push("target_reset".to_string());
        log.push("global_store_target".to_string());
        result = Some(env.target_id);
        if env.context_size.0 != env.target_size.0 || env.context_size.1 != env.target_size.1 {
            let rx = env.context_size.0 as f32 as f64 * 1.05 / env.target_size.0 as f64;
            let sx = if rx < 1.0 { rx } else { 1.0 } as f32;
            let ry = env.context_size.1 as f32 as f64 * 1.05 / env.target_size.1 as f64;
            let sy = if ry < 1.0 { ry } else { 1.0 } as f32;
            log.push(format!("camera_port:0:{sx}:{sy}:0"));
        }
        log.push("mode_call:7:target_surface".to_string());
    } else {
        log.push("heap_scope:38".to_string());
        if argument_present {
            if concurrent {
                log.push("mode_call:7:context_surface".to_string());
            } else {
                log.push("mode_call:7:argument_surface".to_string());
            }
        } else {
            log.push("mode_call_clear:7".to_string());
        }
    }
    result
}

/// Environment for 0x006ec680 (frame presentation).
pub struct PresentEnv {
    pub captured_state: bool,
    pub setup_result: Option<u32>,
    pub renderer_flag200_zero: bool,
    pub visible: bool,
    pub skip: bool,
    pub blocker_flag: bool,
    pub global_blocker: bool,
    pub active_present: bool,
    pub active_flagged: bool,
    pub have_sizes: bool,
    pub width: u32,
    pub height: u32,
    pub scale_base: f32,
    pub scale_global: f32,
    pub camera_fov: f32,
    pub hud_manager_ok: bool,
    pub menu_mode: i32,
    pub hud_global: bool,
    pub aux_flag: bool,
    pub aux_count_flag: i32,
    pub aux_list_count: u32,
    pub player_ref_present: bool,
    pub renderer_present: bool,
    pub argument_present: bool,
    pub aux_children: bool,
    pub aux_blocked: bool,
    /// None: the reset global is absent. Some(reset): it is present and its
    /// reset flag has the given value.
    pub reset_global: Option<bool>,
}

/// 0x006ec680: frame presentation, in original order: capture state,
/// pre seam, setup call (skip=false), state restore; conditional mode-5
/// call; ok = !visible && !skip && !blocker && !global_blocker; flag the
/// active object (remembering its prior bit); size split when sizes are
/// available (part = width * (scale seam * global * 0.5), rest = width -
/// part, both truncated); mid seam; restore the active flag bit to its
/// prior value; camera/hud readiness; when camera-positive and ok, show
/// (plus conditional mode-0 call); aux list call under its three
/// conditions; the ok branch (post seams, conditional not-shown notify,
/// main render) versus the else branch (two notifies in order); camera
/// pick block; final renderer/argument branch; size cleanup; final seam.
pub fn frame_present(env: &PresentEnv, concurrent: bool, log: &mut Vec<String>) {
    if let Some(reset) = env.reset_global {
        if reset {
            log.push("reset_cleanup".to_string());
        }
        log.push("reset_call:3".to_string());
    }
    log.push("capture_state".to_string());
    log.push("pre_call".to_string());
    log.push("setup_call".to_string());
    log.push(format!("state_restore:{}", env.captured_state));
    if env.renderer_flag200_zero {
        log.push("mode_call:5:result_surface".to_string());
    }
    let ok = !env.visible && !env.skip && !env.blocker_flag && !env.global_blocker;
    let mut was_flagged = false;
    if ok && env.active_present {
        was_flagged = env.active_flagged;
        log.push("active_flag_set".to_string());
    }
    if env.have_sizes {
        let total = env.width as f32;
        let scale = env.scale_base * env.scale_global * 0.5;
        let part = total * scale;
        let rest = total - part;
        log.push(format!("size_split:{}:0:{}:{}", part as u32, rest as u32, env.height));
    }
    log.push(format!("mid_call:ok={ok}"));
    if ok && env.active_present {
        log.push(if was_flagged { "active_flag_set" } else { "active_flag_clear" }.to_string());
    }
    let camera_positive = env.camera_fov > 0.0;
    let hud_ready = env.hud_manager_ok && env.menu_mode == 0 && env.hud_global;
    let mut shown = false;
    if camera_positive && ok {
        shown = true;
        log.push("show_result".to_string());
        if env.renderer_flag200_zero {
            log.push("mode_call:0:result_surface".to_string());
        }
    }
    if env.aux_flag && env.aux_count_flag >= 2 && env.aux_list_count > 0 {
        log.push("aux_list_call".to_string());
    }
    if ok {
        log.push("post_ok_call".to_string());
        if env.renderer_flag200_zero {
            log.push("mode_call:0:result_surface".to_string());
        }
        if !shown {
            log.push("notify_show:22".to_string());
        }
        log.push("main_render".to_string());
    } else {
        log.push("notify_hide:22".to_string());
        log.push("notify_show:22".to_string());
    }
    if camera_positive {
        log.push("camera_list_call".to_string());
    }
    if hud_ready && env.menu_mode == 0 && env.player_ref_present {
        log.push("pick_and_draw".to_string());
    }
    if env.renderer_present {
        log.push(format!("final_render:concurrent={concurrent}"));
        if env.aux_children && !env.aux_blocked {
            log.push("aux_children_call".to_string());
        }
    } else if env.argument_present {
        log.push("argument_cleanup".to_string());
    }
    if env.have_sizes {
        log.push("size_cleanup".to_string());
    }
    log.push("final_call".to_string());
}