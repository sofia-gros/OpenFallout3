//! バッチ27: 能力値の加算（2 形）、カルマ、カメラ距離、修正適用、武器装填。

pub type V3 = [f32; 3];

fn vsub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn vadd(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn vmul(a: V3, s: f32) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
fn vlen(a: V3) -> f32 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
fn vlen2(a: V3) -> f32 { a[0] * a[0] + a[1] * a[1] + a[2] * a[2] }

/// VA 0076b8d0: 能力値への加算。現在値を取り、エントリがあれば加算して書き戻し、
/// 無ければ基底へ加える。通知 2 件と記録を行う。
pub fn mod_actor_value_entry(
    av: i32,
    amount: i32,
    mut has_value: impl FnMut(i32) -> bool,
    mut get_value: impl FnMut(i32) -> f32,
    mut get_entry: impl FnMut(i32) -> (f32, bool),
    mut set_entry: impl FnMut(i32, f32),
    mut base_mod: impl FnMut(i32, i32),
    mut notify_a: impl FnMut(i32),
    mut notify_b: impl FnMut(i32, bool),
    mut record: impl FnMut(i32, f32, f32),
) {
    let old = if has_value(av) { get_value(av) } else { 0.0 };
    let (entry, found) = get_entry(av);
    let _ = entry;
    if found {
        set_entry(av, amount as f32 + old);
    } else {
        base_mod(av, amount);
    }
    notify_a(av);
    notify_b(av, true);
    record(av, old, amount as f32);
}

/// VA 0076b9a0: 能力値への加算（部分値形）。構造は VA 0076b8d0 と同じで、
/// 対象の集合と親への委譲が異なる。
pub fn mod_actor_value_part(
    key: i32,
    value: f32,
    mut has_value: impl FnMut(i32) -> bool,
    mut get_part: impl FnMut(i32) -> f32,
    mut get_entry: impl FnMut(i32) -> bool,
    mut set_entry: impl FnMut(i32, f32),
    mut parent_set: impl FnMut(i32, f32),
    mut notify_a: impl FnMut(i32),
    mut notify_b: impl FnMut(i32, bool),
    mut record: impl FnMut(i32, f32, f32),
) {
    let initial = if has_value(key) { get_part(key) } else { 0.0 };
    let found = get_entry(key);
    if found {
        set_entry(key, initial + value);
    } else {
        parent_set(key, value);
    }
    notify_a(key);
    notify_b(key, true);
    record(key, initial, value);
}

/// VA 0076c6e0: 修正グループの適用。ダメージは調整後に、他はそのまま、
/// 対象配列の該当要素へ適用関数で書き込む。インデックス -1 は対象外。
pub fn apply_modifier_group(
    group: i32,
    actor_value: i32,
    value: f32,
    attacker: Option<usize>,
    state_value: &mut f32,
    data: &mut [f32],
    modifier_data: &mut [f32],
    script_data: &mut [f32],
    mut adjust: impl FnMut(i32, f32) -> f32,
    mut apply: impl FnMut(f32, f32, Option<usize>) -> f32,
) {
    match group {
        0 => {
            // DAMAGE
            let adjusted = adjust(actor_value, value);
            match actor_value {
                0x10 => {
                    *state_value = apply(*state_value, adjusted, attacker);
                }
                _ => {
                    if actor_value != -1 {
                        let idx = actor_value as usize;
                        data[idx] = apply(data[idx], adjusted, attacker);
                    }
                }
            }
        }
        1 => {
            // TEMPORARY
            if actor_value != -1 {
                let idx = actor_value as usize;
                modifier_data[idx] = apply(modifier_data[idx], value, attacker);
            }
        }
        2 => {
            // SCRIPTS
            if actor_value != -1 {
                let idx = actor_value as usize;
                script_data[idx] = apply(script_data[idx], value, attacker);
            }
        }
        _ => {}
    }
}

/// VA 0076ca80: カルマの増減。範囲へ丸め、大小でメッセージと音を分け、
/// 境界条件を満たせば能力値へ適用する。
pub fn adjust_karma(
    delta_in: i32,
    min_value: i32,
    max_value: i32,
    threshold: i32,
    mut get_karma: impl FnMut() -> i32,
    mut show_message: impl FnMut(i32, i32),
    mut play_sound: impl FnMut(&str, i32),
    mut mod_value: impl FnMut(i32, i32, i32),
) {
    let karma = get_karma();
    let mut delta = delta_in;
    if delta < 0 {
        if karma + delta < min_value {
            delta = min_value - karma;
        }
        if delta < -threshold {
            show_message(0, 0);
        } else {
            show_message(1, 0);
        }
        play_sound("UIKarmaDown", 0x121);
    } else {
        if karma + delta > max_value {
            delta = max_value - karma;
        }
        if delta < threshold {
            show_message(2, 0);
        } else {
            show_message(3, 0);
        }
        play_sound("UIKarmaUp", 0x121);
    }
    if (delta <= 0 || karma < max_value) && (delta >= 0 || karma > min_value) {
        mod_value(0x17, delta, 0);
    }
}

/// VA 0076be80 のカメラ状態。
pub struct CameraState {
    pub smoothed: V3,
    pub distance: f32,
    pub flag_a: bool,
    pub flag_b: u8,
    pub extra: f32,
    pub fade: f32,
    pub fade_flag: bool,
    pub ref_pos: V3,
}

/// VA 0076be80 の設定値。
pub struct CameraSettings {
    pub min_distance: f32,
    pub max_distance: f32,
    pub mult_a: f32,
    pub mult_b: f32,
    pub smooth_factor: f32,
    pub ray_margin: f32,
    pub scale: f32,
    pub mode_min: f32,
}

/// VA 0076be80: カメラ距離の更新。要求点を平滑化し、レイで長さを補正し、
/// モード差分で距離を増減させて範囲へ丸め、遮蔽でフェードを調整し、
/// 最終点を要求点へ書き戻す。
#[allow(clippy::too_many_arguments)]
pub fn update_camera_distance(
    state: &mut CameraState,
    requested: &mut V3,
    target: V3,
    force: u8,
    mode: i32,
    prev_mode: i32,
    global_now: f32,
    dt: f32,
    mgr_mode: i32,
    no_fade: bool,
    settings: &CameraSettings,
    helper: Option<usize>,
    mut helper_ready: impl FnMut(usize) -> bool,
    mut helper_init: impl FnMut(usize, usize),
    mut get_handle: impl FnMut() -> usize,
    mut helper_ray: impl FnMut(usize, V3, V3) -> Option<V3>,
    mut input_blocked: impl FnMut() -> bool,
    mut helper_collide: impl FnMut(usize, V3) -> bool,
    mut get_controller: impl FnMut() -> Option<usize>,
    mut height_value: impl FnMut() -> f32,
    mut apply_fade: impl FnMut(),
) {
    let mut point: V3;
    let mut st: i8 = (mode - prev_mode) as i8;
    let mut multiplier = 1.0f32;
    if st != 0 {
        if force != 0 || state.flag_a {
            st = 0;
        } else {
            multiplier = (global_now - settings.min_distance)
                / (settings.max_distance - settings.min_distance)
                * settings.mult_a
                + settings.mult_b;
        }
    }
    if force != 0 || state.flag_a {
        point = *requested;
        state.smoothed = point;
    } else {
        point = *requested;
        if state.flag_b != 0 {
            let delta = vsub(point, state.smoothed);
            let step = vmul(
                [
                    settings.smooth_factor * delta[0],
                    settings.smooth_factor * delta[1],
                    settings.smooth_factor * delta[2],
                ],
                dt,
            );
            state.smoothed = vadd(state.smoothed, step);
            point = state.smoothed;
        } else {
            state.smoothed = point;
        }
    }
    let direction = vsub(point, target);
    let mut length = vlen(direction);
    state.flag_b = 0;
    if let Some(h) = helper {
        let start = target;
        let mut end = point;
        if !helper_ready(h) {
            let handle = get_handle();
            helper_init(h, handle);
        }
        if let Some(hit_end) = helper_ray(h, start, end) {
            end = hit_end;
            let seg = vsub(end, start);
            if length - vlen(seg) > 2.0 {
                state.flag_b = 1;
            }
            length = vlen(seg) - settings.ray_margin * 0.5;
        }
    }
    let scaled = settings.scale * dt * multiplier;
    if st != 0 {
        if st == 1 {
            // 加算して上限を超える場合は長さへ固定する（原典のヘルパー加算を再現）。
            let added = state.distance + st as f32 * scaled;
            if added > length {
                state.distance = length;
                state.extra = 0.0;
                st = 0;
            } else {
                state.distance = added;
            }
        } else {
            state.distance += st as f32 * scaled;
        }
        if state.distance > settings.max_distance {
            state.distance = settings.max_distance;
            state.extra = 0.0;
            st = 0;
        } else if state.distance < 0.0 {
            state.distance = 0.0;
            state.extra = 0.0;
            st = 0;
        }
    } else if force != 0 || state.flag_a {
        state.distance = length;
        state.flag_a = false;
    } else {
        if length <= state.distance {
            state.distance = length;
        } else if length < state.distance + scaled {
            state.distance = length;
        } else {
            state.distance += scaled;
        }
        if state.flag_b == 0 && state.distance < settings.min_distance {
            state.distance = settings.min_distance;
        }
        if state.distance > settings.max_distance {
            state.distance = settings.max_distance;
        }
    }
    let endpoint = vadd(target, vmul(direction, state.distance));
    let mut blocked = false;
    if st != 0 || mgr_mode == 4 {
        if st < 0 {
            if state.distance < settings.mode_min {
                state.distance = 0.0;
                st = 0;
                state.extra = 0.0;
            }
        } else if state.distance < settings.mode_min {
            state.distance = settings.mode_min;
        }
    } else if !input_blocked() && mgr_mode != 4 {
        if let Some(h) = helper {
            let controller = get_controller();
            if helper_collide(h, endpoint) {
                let _ = controller;
                blocked = true;
            }
        }
    }
    if blocked && !no_fade {
        if state.fade > 0.0 && !state.fade_flag {
            state.fade -= dt * 4.0;
            if state.fade < 0.0 {
                state.fade = 0.0;
            }
            apply_fade();
        }
    } else {
        if state.fade < 1.0 {
            state.fade += dt * 4.0;
            if state.fade > 1.0 || st != 0 || mgr_mode == 4 {
                state.fade = 1.0;
            }
            apply_fade();
        }
        state.fade_flag = false;
    }
    let final_point = vadd(target, vmul(direction, state.distance));
    if st != 0 {
        let offset = vsub(*requested, final_point);
        state.extra = vlen2(offset) / dt;
        if st == -1 {
            let ref_pos = state.ref_pos;
            if vlen(offset) >= vlen(vsub(*requested, ref_pos)) {
                state.extra = 0.0;
                state.distance = 0.0;
            }
        }
    }
    *requested = final_point;
}

/// VA 0076d680: 保留中の武器適用。プレイヤーに保留があれば状態を確認し、
/// 武器参照なら適用して通知する。最後に保留を消す。
pub fn apply_pending_weapon(
    pending: Option<usize>,
    state_value: i32,
    provider_ref: Option<usize>,
    is_weapon: bool,
    mut apply_ref: impl FnMut(usize, usize),
    mut apply_pending: impl FnMut(usize),
    mut notify: impl FnMut(),
    mut clear_pending: impl FnMut(),
) {
    if let Some(p) = pending {
        if state_value == 2 {
            if let Some(r) = provider_ref {
                if is_weapon {
                    apply_ref(r, p);
                    apply_pending(p);
                    notify();
                }
            }
        }
        clear_pending();
    }
}

/// VA 0076d360: 武器の装填。弾薬を取り（投擲なら自身）、数を数えて上限で丸め、
/// モードで分岐しながらアニメーション適用と装填を行う。
#[allow(clippy::too_many_arguments)]
pub fn reload_weapon(
    actor: Option<usize>,
    mode: i32,
    actor_clip: i32,
    actor_group_base: u32,
    actor_flags: u32,
    process: Option<usize>,
    process_state: i32,
    process_current: Option<usize>,
    process_current_value: i32,
    mgr_mode: i32,
    mut get_ammo: impl FnMut(usize) -> Option<usize>,
    mut is_thrown: impl FnMut(usize) -> bool,
    mut count_ammo: impl FnMut(usize) -> i32,
    mut anim_id: impl FnMut(u32, Option<usize>) -> i32,
    mut anim_group_of: impl FnMut(i32) -> u32,
    mut get_anim: impl FnMut() -> usize,
    mut anim_play: impl FnMut(usize, i32),
    mut self_play: impl FnMut(i32, i32),
    mut notify: impl FnMut(i32, usize),
    mut set_body_kind: impl FnMut(usize, i32),
    mut load_ammo: impl FnMut(usize, i32, i32, i32, i32, i32),
    mut check_loading: impl FnMut() -> bool,
    mut check_global: impl FnMut() -> bool,
    mut anim_set_field: impl FnMut(usize, i32),
    mut anim_reset_pair: impl FnMut(usize),
    mut self_call: impl FnMut(i32),
    anim_field: usize,
) -> bool {
    let actor = match actor {
        None => return false,
        Some(a) => a,
    };
    let mut body = get_ammo(actor);
    if body.is_none() && is_thrown(actor) {
        body = Some(actor);
    }
    let body = match body {
        None => return false,
        Some(b) => b,
    };
    let mut index = count_ammo(body);
    if body != actor {
        let max = actor_clip;
        if index >= max {
            index = max;
        }
    }
    if mode == 2 {
        if let Some(cur) = process_current {
            let b0 = actor_clip;
            if b0 != process_current_value && index != process_current_value {
                let group = actor_group_base + 0x8E;
                let id = anim_id(group, None);
                if anim_group_of(id) == group {
                    let anim = get_anim();
                    anim_play(anim, id);
                    self_play(id, 1);
                    notify(9, anim_field);
                }
            }
        }
    }
    let mut proceed = index != 0;
    if proceed {
        if let Some(cur) = process_current {
            let _ = cur;
            let b0 = actor_clip;
            if b0 == process_current_value || index == process_current_value {
                proceed = false;
            }
        }
    }
    if !proceed {
        return false;
    }
    if body == actor {
        set_body_kind(body, 0x29);
        if process.is_none() || process_state > 1 || check_global() || check_loading() {
            load_ammo(body, index, 0, 1, 0, 0);
        }
        set_body_kind(body, 0x28);
    } else {
        load_ammo(body, index, 0, 1, 0, 0);
    }
    if mode == 1 {
        let anim = get_anim();
        let group = actor_group_base + 0x8E;
        let id = anim_id(group, Some(anim));
        if anim_group_of(id) == group {
            if (actor_flags & 2) != 0 {
                anim_reset_pair(anim);
                anim_play(anim, id);
                self_play(id, 1);
                notify(9, anim_field);
            } else {
                anim_set_field(anim, id);
            }
        }
    }
    if mgr_mode == 0 {
        self_call(9);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn karma_clamps() {
        let mut applied = None;
        adjust_karma(-100, -10, 10, 5, || 0, |_, _| {}, |_, _| {},
            |av, d, _| applied = Some((av, d)));
        assert_eq!(applied, Some((0x17, -10)));
    }

    #[test]
    fn modifier_damage() {
        let mut state = 1.0f32;
        let mut data = [0.0f32; 0x20];
        let mut mods = [0.0f32; 0x20];
        let mut scripts = [0.0f32; 0x20];
        apply_modifier_group(0, 0x10, 5.0, None, &mut state, &mut data, &mut mods, &mut scripts,
            |_, v| v * 2.0, |cur, v, _| cur + v);
        assert_eq!(state, 11.0);
    }
}
