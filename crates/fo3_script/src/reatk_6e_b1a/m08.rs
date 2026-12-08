//! m08: 0x006fae90, 0x006fb050, 0x006fb6c0, 0x006fbd90, 0x006fd990,
//! 0x006ff9e0, 0x006ffb90.
use crate::reatk_6e_b1a::{e, Log};

// ---- 0x006fae90: can-act predicate with early-out checks ----
pub struct CanAct {
    pub has_process: bool,
    pub state: i32,
    pub is_player: bool,
}

pub fn can_act(
    st: &CanAct,
    log: &mut Log,
    check141: &mut dyn FnMut() -> bool,
    check139: &mut dyn FnMut(i32) -> bool,
    process_kind: &mut dyn FnMut() -> i32,
    check140: &mut dyn FnMut() -> bool,
    check133: &mut dyn FnMut() -> bool,
    player_check: &mut dyn FnMut() -> bool,
) -> bool {
    if check141() {
        e(log, "check141()->true".into());
        return false;
    }
    if check139(0) {
        e(log, "check139(0)->true".into());
        return false;
    }
    if st.has_process {
        let kind = process_kind();
        e(log, format!("process_kind()->{kind}"));
        if kind == 12 || kind == 13 {
            return false;
        }
    }
    if check140() {
        e(log, "check140()->true".into());
        return false;
    }
    if st.state == 5 || st.state == 3 {
        e(log, format!("state={} blocks", st.state));
        return false;
    }
    if check133() {
        e(log, "check133()->true".into());
        return false;
    }
    if st.is_player && player_check() {
        e(log, "player_check()->true".into());
        return false;
    }
    true
}

// ---- 0x006fb050: scaled value; the scale constant is a named seam ----
pub struct ScaledValue {
    pub has_ref: bool,
    pub ref_field: u32,
}

pub fn scaled_value(
    value: i8,
    st: &ScaledValue,
    scale_const: f64,
    log: &mut Log,
    ref_value: &mut dyn FnMut() -> f32,
    target_value: &mut dyn FnMut() -> f32,
    global_value: &mut dyn FnMut() -> f32,
) -> f32 {
    if value != 0 {
        let result = if st.has_ref && st.ref_field != 0 {
            let r = ref_value();
            e(log, format!("ref_value(target)->{r}"));
            r
        } else {
            let r = target_value();
            e(log, format!("target_value()->{r}"));
            r
        };
        (result as f64 * scale_const) as f32
    } else {
        let g = global_value();
        e(log, format!("global_value()->{g}"));
        (g as f64 * scale_const) as f32
    }
}

// ---- 0x006fb6c0: transform a point by the Z rotation when active ----
pub struct RotPoint {
    pub has_process: bool,
    pub rot_z: f32,
    pub tls_owner: bool,
    pub tls_node: u32,
    pub loaded_node: u32,
}

pub fn rotated_point(
    pt: &mut [f32; 3],
    st: &RotPoint,
    log: &mut Log,
    check230: &mut dyn FnMut() -> bool,
    process_mode: &mut dyn FnMut() -> i32,
    check22c: &mut dyn FnMut(i32) -> bool,
    process_check6f0: &mut dyn FnMut() -> bool,
    get_extra: &mut dyn FnMut() -> Option<u32>,
    sin_cos: &mut dyn FnMut(f32) -> (f32, f32),
) -> bool {
    let mut result = false;
    if st.has_process {
        let active = (check230() && process_mode() != 6)
            || check22c(0)
            || process_check6f0();
        if active {
            let node = if st.tls_owner { st.tls_node } else { st.loaded_node };
            let again = check22c(0);
            e(log, format!("transform_point(node={node},flag={})", !again));
            if let Some(extra) = get_extra() {
                e(log, format!("extra_flags({extra})|=0x1000"));
            }
            let (sn, cs) = sin_cos(st.rot_z);
            let (x, y, z) = (pt[0], pt[1], pt[2]);
            // Z-rotation matrix product as defined by the original operator.
            pt[0] = x * cs + y * (-sn) + z * 0.0;
            pt[1] = x * sn + y * cs + z * 0.0;
            pt[2] = x * 0.0 + y * 0.0 + z * 1.0;
            result = true;
        }
    }
    result
}

// ---- 0x006fbd90: accumulate a scaled value and store it ----
pub struct AccumScale {
    pub kind_is_nine: bool,
    pub has_helper: bool,
    pub helper_field: u32,
}

pub fn accumulate_scale(
    scale: f32,
    st: &AccumScale,
    log: &mut Log,
    helper_value: &mut dyn FnMut() -> f32,
    sub_value: &mut dyn FnMut() -> f32,
    clamp_value: &mut dyn FnMut(f32, bool) -> f32,
    check35c: &mut dyn FnMut() -> bool,
    global_fetch: &mut dyn FnMut() -> f32,
) -> f32 {
    let base = if st.has_helper && st.helper_field != 0 {
        let v = helper_value();
        e(log, format!("helper_value(sub)->{v}"));
        v
    } else {
        let v = sub_value();
        e(log, format!("sub_value()->{v}"));
        v
    };
    let v = clamp_value(base, st.kind_is_nine) * scale;
    e(log, format!("clamped_scaled={v}"));
    let mut w = 0.0f32;
    if check35c() {
        e(log, "check35c()->true".into());
        w = global_fetch();
        e(log, format!("global_fetch(player)->{w}"));
        w *= scale;
    }
    let total = w + v;
    e(log, format!("store_6120(0x10,{total})"));
    total
}

// ---- 0x006fd990: state transition with remapping ----
pub struct Transition {
    pub state: i32,
    pub has_process: bool,
    pub process_field28: i32,
    pub tls_owner: bool,
    pub tls_node: u32,
    pub holder_node: u32,
}

pub fn state_transition(
    mut new_state: i32,
    st: &mut Transition,
    global_flag: bool,
    log: &mut Log,
    extra_flagged: &mut dyn FnMut() -> Option<u32>,
    fallback_flags: Option<u32>,
    check5830: &mut dyn FnMut() -> bool,
    get_anim: &mut dyn FnMut() -> u32,
    extra_entry: &mut dyn FnMut() -> u32,
    sit_state: &mut dyn FnMut() -> i32,
) {
    // IsFlagged: the extra lookup runs twice when it yields an object, and
    // the second result replaces the fallback object. The seam yields the
    // object's flags word directly (None = no object).
    let flagged = {
        let first = extra_flagged();
        e(log, "extra_flagged()".into());
        let object_flags: Option<u32> = match first {
            Some(_) => {
                let second = extra_flagged();
                e(log, "extra_flagged()".into());
                second
            }
            None => fallback_flags,
        };
        match object_flags {
            Some(flags) => ((flags >> 1) & 1) != 0,
            None => false,
        }
    };
    if global_flag && flagged && (new_state == 2 || new_state == 1) {
        new_state = 6;
    }
    if new_state == 6 && !check5830() {
        e(log, "check5830()->false".into());
        new_state = 0;
    }
    if st.state == 0 && (new_state == 1 || new_state == 2 || new_state == 6) {
        e(log, "controller_df740()".into());
    }
    if new_state == 2 {
        if st.has_process {
            let anim = get_anim();
            e(log, format!("get_anim()->{anim}"));
            if anim != 0 {
                e(log, "anim_reset(1,1)".into());
            }
        }
        let entry = extra_entry();
        e(log, format!("extra_entry()->{entry}"));
        if entry != 0 {
            e(log, "entry_c030(self)".into());
        }
        e(log, "extra_read(locals)".into());
        e(log, "locals_0140()".into());
        e(log, "locals_03b0()".into());
        e(log, "extra_write(locals)".into());
        let node = if st.tls_owner { st.tls_node } else { st.holder_node };
        e(log, format!("renderer_f630(node={node},0,0)"));
    }
    if new_state != 0 {
        if st.has_process && st.process_field28 == 0 {
            let s1 = sit_state();
            e(log, format!("sit_state()->{s1}"));
            let hit = if s1 == 3 {
                true
            } else {
                let s2 = sit_state();
                e(log, format!("sit_state()->{s2}"));
                s2 == 4
            };
            if hit {
                e(log, "process_fd20(self,0)".into());
            }
        }
    }
    if st.state != new_state {
        e(log, "set_flag(0x400)".into());
    }
    let old = st.state;
    st.state = new_state;
    if old != new_state && ((old == 2 && new_state != 1) || new_state == 2) {
        e(log, "state_fb820()".into());
    }
}

// ---- 0x006ff9e0: delayed actor action ----
pub struct Delayed {
    pub state: i32,
    pub has_process: bool,
    pub process_field28: i32,
    pub timer: f32,
    pub delay: f32,
    pub is_player: bool,
    pub mode: i32,
}

pub fn delayed_action(
    a: bool,
    b: bool,
    st: &mut Delayed,
    log: &mut Log,
    check139: &mut dyn FnMut(i32) -> bool,
    check140: &mut dyn FnMut() -> bool,
    check724400: &mut dyn FnMut() -> bool,
    setting_main: &mut dyn FnMut() -> f32,
    setting_b54: &mut dyn FnMut() -> f32,
    setting_cb8: &mut dyn FnMut() -> f32,
    setting_cc4: &mut dyn FnMut() -> f32,
    time_scale: f64,
    check619160: &mut dyn FnMut() -> bool,
) {
    if check139(0) {
        e(log, "check139(0)->true".into());
        return;
    }
    if check140() {
        e(log, "check140()->true".into());
        return;
    }
    if st.state == 4 {
        return;
    }
    if !st.has_process || st.process_field28 != 0 {
        return;
    }
    if check724400() {
        e(log, format!("manager_3590(self,{a},{b})"));
        return;
    }
    if st.delay < st.timer {
        let t = st.timer;
        let s = setting_main();
        e(log, format!("setting_main()->{s}"));
        if (t - s) < st.delay {
            return;
        }
    }
    let s = setting_main();
    e(log, format!("setting_main()->{s}"));
    st.timer = s + st.delay;
    if st.is_player {
        if b && st.mode == 0 {
            let v = setting_b54();
            e(log, format!("sound_2700(dec0({v},0))"));
        }
        if !check619160() {
            let c1 = setting_cc4();
            let c2 = setting_cc4();
            let ms = (setting_cb8() as f64 * time_scale) as i32;
            e(log, format!("input_9c50({c1},{c2},{ms},0,0,0,false)"));
        }
    }
    if a {
        e(log, "manager_cbc0(self,0,2,2,0,0)".into());
    }
}

// ---- 0x006ffb90: is the found node's height within a value ----
pub struct HeightCheck {
    pub tls_owner: bool,
    pub tls_node: u32,
    pub holder_node: u32,
}

pub fn height_within(
    value: f32,
    st: &HeightCheck,
    log: &mut Log,
    get_ctx: &mut dyn FnMut() -> bool,
    find_node: &mut dyn FnMut(u32) -> Option<[f32; 3]>,
    ctx_pos: &mut dyn FnMut() -> [f32; 3],
) -> bool {
    let mut result = true;
    if get_ctx() {
        e(log, "get_ctx()->some".into());
        let node = if st.tls_owner {
            st.tls_node
        } else {
            st.holder_node
        };
        if node != 0 {
            if let Some(pos) = find_node(node) {
                e(log, format!("find_node({node})->pos={pos:?}"));
                let out = ctx_pos();
                e(log, format!("ctx_pos()->{out:?}"));
                let d = pos[2] - out[2];
                result = d <= value;
            }
        }
    }
    result
}