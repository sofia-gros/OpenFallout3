//! バッチ30: 姿勢ブレンド、アイテム移転、アイテム投下、アニメーション登録、印走査、視野更新。

pub type V3 = [f32; 3];
pub type M3 = [[f32; 3]; 3];

fn vlen(a: V3) -> f32 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
fn vsub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn vadd(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }

/// VA 007757e0 の自己状態。
#[derive(Default)]
pub struct BlendState {
    pub current: f32,
    pub result_angle: f32,
    pub node_rotation: M3,
    pub sub_rotation: M3,
}

/// VA 007757e0: 姿勢ブレンドとピッチ計算。ブレンド値を目標へ寄せ、
/// 回転行列から前方向を取り、なす角を結果へ書き、回転を各ノードへ設定する。
#[allow(clippy::too_many_arguments)]
pub fn update_posture_blend(
    state: &mut BlendState,
    base_target: f32,
    duration_normal: f32,
    duration_full: f32,
    dt: f32,
    has_node: bool,
    heading: f32,
    pitch_value: f32,
    zero_const: f32,
    mut group_of: impl FnMut() -> u32,
    mut mode_value: impl FnMut() -> i32,
    mut check_special: impl FnMut() -> bool,
    mut check_active: impl FnMut() -> bool,
    mut make_x_rotation: impl FnMut(f32) -> M3,
    mut make_z_rotation: impl FnMut(f32) -> M3,
    mut multiply: impl FnMut(M3, M3) -> M3,
) {
    let mut target = base_target;
    let group = group_of();
    if (mode_value() != 4 && ((group.wrapping_sub(0x18) <= 0x72) || check_special())) || check_active() {
        target = 1.0;
    }
    if state.current != target {
        let duration = if target == 1.0 { duration_full } else { duration_normal };
        let step = (target - state.current) * (dt / duration);
        state.current += step;
        if step < 0.0 && state.current < target {
            state.current = target;
        } else if step > 0.0 && state.current > target {
            state.current = target;
        }
        target = state.current;
    }
    let mut rotation: M3;
    if has_node {
        rotation = make_x_rotation(pitch_value);
    } else {
        rotation = make_z_rotation(heading);
        let pitch = make_x_rotation(pitch_value);
        rotation = multiply(rotation, pitch);
    }
    let forward: V3 = [
        rotation[0][1],
        rotation[1][1],
        rotation[2][1],
    ];
    let fy = forward[1];
    let fx = forward[0];
    let mut dot = fx * fx + fy * fy;
    if zero_const > dot {
        dot = zero_const;
    } else if dot > 1.0 {
        dot = 1.0;
    }
    state.result_angle = dot.acos() * (1.0 - target);
    if forward[2] < 0.0 {
        state.result_angle *= -1.0;
    }
    let pitch = make_x_rotation(state.result_angle);
    let result = multiply(rotation, pitch);
    if has_node {
        state.node_rotation = result;
        state.sub_rotation = make_z_rotation(heading);
    } else {
        state.sub_rotation = rotation;
    }
}

/// VA 00776670: アイテムの移転。種別の再生可否を確認し、所有者付け直しと
/// コンテナ移転を行い、種別で通知を切り替えて除去する。
#[allow(clippy::too_many_arguments)]
pub fn transfer_item(
    reference: usize,
    base_type: i32,
    amount: i32,
    notify_in: bool,
    is_persistent: bool,
    has_file: bool,
    flag2: bool,
    process_right: Option<ProcessItem>,
    process_left: Option<ProcessItem>,
    left_ammo: Option<usize>,
    base: usize,
    mut is_playable: impl FnMut(i32) -> bool,
    mut prepare: impl FnMut(),
    mut update_scene: impl FnMut(),
    mut find_entries: impl FnMut() -> Vec<Option<usize>>,
    mut entry_is_ref: impl FnMut(usize) -> bool,
    mut entry_set_owner: impl FnMut(usize, Option<usize>),
    mut clear_entry_list: impl FnMut(),
    mut menu_open: impl FnMut() -> bool,
    mut menu_mode: impl FnMut() -> bool,
    mut get_container: impl FnMut() -> Option<usize>,
    mut is_owned: impl FnMut() -> bool,
    mut find_owner: impl FnMut() -> Option<usize>,
    mut transfer: impl FnMut(usize, i32),
    mut is_exempt: impl FnMut() -> bool,
    mut state_set: impl FnMut(Option<usize>),
    mut is_thrown: impl FnMut() -> bool,
    mut set_count: impl FnMut(bool, i32),
    mut clear_ref: impl FnMut(),
    mut remove: impl FnMut(i32, bool, bool),
    mut equip: impl FnMut(usize, bool),
    mut is_player: impl FnMut() -> bool,
    mut delete_ref: impl FnMut(),
    self_token: usize,
) {
    let mut notify = notify_in;
    match base_type {
        0x29 => {
            if !is_playable(base_type) {
                return;
            }
        }
        0x28 => {
            if !is_playable(base_type) {
                return;
            }
        }
        _ => {}
    }
    prepare();
    update_scene();
    let entries = find_entries();
    for entry in &entries {
        if let Some(e) = entry {
            if entry_is_ref(*e) {
                entry_set_owner(*e, Some(self_token));
            } else {
                entry_set_owner(*e, None);
            }
        }
    }
    clear_entry_list();
    if !menu_open() && !menu_mode() {
        match get_container() {
            Some(container) => {
                if !is_owned() && base_type != 0x33 {
                    let owner = find_owner();
                    if is_persistent || has_file || flag2 {
                        transfer(reference, amount);
                    } else if let Some(o) = owner {
                        transfer(o, amount);
                    }
                    if !is_exempt() {
                        state_set(Some(container));
                    } else {
                        state_set(None);
                    }
                } else {
                    state_set(None);
                }
            }
            None => {
                state_set(None);
            }
        }
    }
    let mut equipped = false;
    match base_type {
        0x29 => {
            notify = false;
        }
        0x28 => {
            if is_thrown() {
                if let Some(right) = process_right {
                    if right.form == base {
                        if process_left.is_some() {
                            set_count(false, process_left.unwrap().count + amount);
                        }
                        if process_right.is_some() {
                            set_count(true, right.count + amount);
                        }
                        equipped = true;
                    }
                }
            }
        }
        _ => {}
    }
    let mut destroy = false;
    if is_persistent || has_file {
        clear_ref();
        remove(amount, notify, equipped);
    } else if flag2 {
        clear_ref();
        remove(amount, false, equipped);
    } else {
        remove(amount, false, equipped);
        destroy = true;
    }
    let right_ok = match process_right {
        None => true,
        Some(r) => r.count == 0,
    };
    if right_ok {
        if let Some(left) = process_left {
            if Some(base) == left_ammo {
                equip(left.form, is_player());
            }
        }
    }
    if destroy {
        delete_ref();
    }
}

/// VA 00776670 のプロセスアイテム。
#[derive(Clone, Copy)]
pub struct ProcessItem {
    pub form: usize,
    pub count: i32,
}

/// VA 007769f0: アイテムの投下。セル内ならバッグへ入れ、武器なら投射物を止め、
/// 配置してノード位置を調整する。配置参照を返す。
#[allow(clippy::too_many_arguments)]
pub fn drop_item(
    object: usize,
    extra: Option<usize>,
    number: i32,
    point: V3,
    rotate: V3,
    form_type: i32,
    pending: &mut Option<usize>,
    mut manager_call: impl FnMut(),
    mut get_cell: impl FnMut() -> Option<usize>,
    mut env_check: impl FnMut() -> bool,
    mut cell_bag: impl FnMut(usize) -> Option<usize>,
    mut cell_create_bag: impl FnMut(usize) -> Option<usize>,
    mut place_item: impl FnMut(Option<usize>, Option<usize>, i32, bool, Option<usize>, V3, V3) -> Option<usize>,
    mut process_check: impl FnMut() -> Option<usize>,
    mut process_weapon: impl FnMut(usize) -> Option<usize>,
    mut anim_call: impl FnMut(),
    mut find_named: impl FnMut(usize) -> Option<usize>,
    mut set_flag_bits: impl FnMut(usize, u32),
    mut extra_check: impl FnMut(usize) -> bool,
    mut is_item_form: impl FnMut(usize) -> bool,
    mut get_3d: impl FnMut(usize) -> Option<usize>,
    mut node_update_a: impl FnMut(usize),
    mut node_update_b: impl FnMut(usize),
    mut get_pos: impl FnMut(usize) -> V3,
    mut bound_center: impl FnMut(usize) -> V3,
    mut set_local: impl FnMut(usize, V3),
    mut ref_set_pos: impl FnMut(usize, V3),
    mut node_call_a: impl FnMut(usize),
    mut node_call_b: impl FnMut(usize),
    mut add_dropped: impl FnMut(usize),
    mut set_ref_flags: impl FnMut(usize, u32),
    mut ref_call: impl FnMut(usize, bool),
    mut notify: impl FnMut(Option<usize>),
) -> Option<usize> {
    manager_call();
    let cell = get_cell();
    if env_check() && cell.is_some() {
        let c = cell.unwrap();
        let mut bag = cell_bag(c);
        if bag.is_none() {
            bag = cell_create_bag(c);
        }
        if let Some(b) = bag {
            place_item(Some(object), extra, number, false, Some(b), point, rotate);
            return None;
        }
    } else if form_type == 0x29 {
        if let Some(proc) = process_check() {
            if process_weapon(proc) == Some(object) {
                anim_call();
                if let Some(round) = find_named(0) {
                    set_flag_bits(round, 1);
                }
                if let Some(round) = find_named(0) {
                    set_flag_bits(round, 1);
                }
            }
        }
    }
    if let (Some(p), Some(e)) = (*pending, extra) {
        if p == object && extra_check(e) {
            *pending = None;
        }
    }
    let item = if is_item_form(object) { Some(object) } else { None };
    let reference = place_item(item, extra, number, true, None, point, rotate);
    if let Some(r) = reference {
        match get_3d(r) {
            Some(node) => {
                node_update_a(node);
                node_update_b(node);
                let location = get_pos(r);
                let shift = vsub(location, bound_center(node));
                let location = vadd(location, shift);
                set_local(node, location);
                ref_set_pos(r, location);
                node_call_a(node);
                node_call_b(node);
            }
            None => {
                add_dropped(r);
                set_ref_flags(r, 0x400000);
                ref_call(r, true);
            }
        }
        notify(item);
    }
    reference
}

/// VA 00778640: アニメーションキューの登録。保持者の値でサブを設定し、
/// 経路を差し替えて登録し、キューを解放する処理を 2 系統で行う。
pub fn register_animation_queue(
    a: i32,
    b: usize,
    is_toddler: bool,
    gender_value: i32,
    base_path: &str,
    own_path: &str,
    mut holder_check: impl FnMut() -> i32,
    mut holder_set: impl FnMut(i32),
    mut get_queue: impl FnMut(&str) -> Option<usize>,
    mut register_path: impl FnMut(String, usize),
    mut queue_apply: impl FnMut(Option<usize>, i32, usize),
    mut queue_clear: impl FnMut(usize),
    mut queue_free: impl FnMut(usize),
    mut scene_call: impl FnMut(&str, i32, usize),
) {
    if holder_check() == 1 {
        holder_set(1);
    } else {
        holder_set(0);
    }
    let queue = get_queue(base_path);
    let mut path = base_path.to_string();
    let sep = path.rfind('\\').unwrap_or(0);
    if is_toddler {
        path.truncate(sep);
        path.push_str("\\Locomotion\\Toddler\\IdleAnims");
        register_path(path.clone(), queue.unwrap_or(0));
    }
    if gender_value == 1 {
        path.truncate(sep);
        path.push_str("\\Locomotion\\Female\\IdleAnims");
    } else {
        path.truncate(sep);
        path.push_str("\\Locomotion\\Male\\IdleAnims");
    }
    register_path(path.clone(), queue.unwrap_or(0));
    queue_apply(queue, a, b);
    if let Some(q) = queue {
        queue_clear(q);
        queue_free(q);
    }
    scene_call(base_path, a, b);
    let queue2 = get_queue(own_path);
    queue_apply(queue2, a, b);
    if let Some(q) = queue2 {
        queue_clear(q);
        queue_free(q);
    }
}

/// VA 00778890: 印付き参照の走査。リストを取り、参照で印付きの要素があれば
/// プレイヤーのフラグを立て、リストを解放する。
pub fn scan_marked_references(
    player_flag: &mut bool,
    mut get_list: impl FnMut() -> Option<usize>,
    mut list_items: impl FnMut(usize) -> Vec<Option<(bool, bool)>>,
    mut list_clear: impl FnMut(usize),
    mut list_free: impl FnMut(usize),
) {
    let list = get_list();
    *player_flag = false;
    let list = match list {
        None => return,
        Some(l) => l,
    };
    for item in list_items(list) {
        if let Some((is_ref, is_marked)) = item {
            if is_ref && is_marked {
                *player_flag = true;
                break;
            }
        }
    }
    list_clear(list);
    list_clear(list);
    list_free(list);
}

/// VA 00777db0 の視野状態。
#[derive(Default)]
pub struct FovState {
    pub current_vertical: f32,
    pub current_horizontal: f32,
    pub flag: bool,
    pub last_target: Option<usize>,
}

/// VA 00777db0 の設定値。
pub struct FovSettings {
    pub normal_vertical: f32,
    pub scope: f32,
    pub normal_horizontal: f32,
    pub base_weapon: f32,
    pub speed: f32,
    pub step_const: f32,
    pub ratio_a: f32,
    pub ratio_b: f32,
    pub ratio_div: f32,
    pub min_vertical: f32,
    pub max_step: f32,
    pub blend_a: f32,
    pub blend_b: f32,
    pub blend_c: f32,
}

/// VA 00777db0: 視野の更新。有効なら表示をリセットし、条件で視野を切り替え、
/// 対象がある場合はブレンドで寄せ、無い場合は歩幅で寄せる。
#[allow(clippy::too_many_arguments)]
pub fn update_fov(
    state: &mut FovState,
    elapsed: f32,
    enabled: bool,
    weapon_scope: Option<f32>,
    settings: &FovSettings,
    dt: f32,
    mut view_reset: impl FnMut(),
    mut is_scoped: impl FnMut() -> bool,
    mut check_special: impl FnMut() -> bool,
    mut check_active: impl FnMut() -> bool,
    mut call_zero: impl FnMut(),
    mut get_fov: impl FnMut() -> f32,
    mut set_fov: impl FnMut(f32),
    mut mode_value: impl FnMut() -> i32,
    mut target: impl FnMut() -> Option<usize>,
    mut state_matches: impl FnMut() -> bool,
    mut target_distance: impl FnMut(usize) -> (f32, f32),
    target_factor: f32,
    mut arc_value: impl FnMut(f32) -> f32,
    mut blend_configure: impl FnMut(bool, f32, f32, f32),
    mut blend_step: impl FnMut(bool, f32),
    mut blend_value: impl FnMut(bool) -> f32,
    mut blend_finished: impl FnMut() -> bool,
    mut set_flag_call: impl FnMut(bool),
    mgr_mode: i32,
    talking_flag: bool,
    set_flag_global: &mut bool,
) {
    if !enabled {
        return;
    }
    let mut weapon = settings.base_weapon;
    view_reset();
    let scoped = weapon_scope.is_some() && is_scoped();
    if scoped {
        weapon = weapon_scope.unwrap().abs();
    }
    if check_special() {
        if check_active() {
            call_zero();
        }
        state.current_vertical = settings.normal_horizontal;
        state.current_horizontal = settings.normal_vertical;
    } else if talking_flag && *set_flag_global {
        if get_fov() != settings.normal_vertical {
            set_fov(settings.normal_vertical);
        }
    } else {
        let mut vertical = settings.normal_vertical;
        let mut step = settings.scope;
        let horizontal = elapsed * settings.step_const / settings.speed;
        if check_active() && weapon > 5.0 && (mode_value() != 9 || mgr_mode == 4) {
            vertical = weapon;
            step = weapon / settings.normal_vertical * settings.scope;
        }
        if (mgr_mode == 2 || mgr_mode == 3) && target().is_some() && state_matches() {
            let t = target().unwrap();
            let (e, radius) = target_distance(t);
            let d = radius * target_factor / e;
            let c = settings.ratio_a - settings.ratio_b;
            let mut f = e / settings.ratio_div;
            if f > 1.0 {
                f = 1.0;
            }
            let h = settings.ratio_b + c * f;
            vertical = arc_value(d) * h;
            if vertical < settings.min_vertical {
                vertical = settings.min_vertical;
            }
            step = vertical;
            if step >= settings.max_step {
                step = settings.max_step;
            }
            if state.last_target != Some(t) {
                let i = if mgr_mode == 1 {
                    settings.blend_a
                } else if mgr_mode == 2 {
                    settings.blend_b
                } else {
                    settings.blend_c
                };
                blend_configure(true, state.current_horizontal, vertical, i);
                blend_configure(false, state.current_vertical, step, i);
                state.last_target = Some(t);
            }
            blend_step(true, dt);
            blend_step(false, dt);
            state.current_horizontal = blend_value(true);
            state.current_vertical = blend_value(false);
            if blend_finished() {
                set_flag_call(true);
                *set_flag_global = true;
            } else {
                set_flag_call(false);
                *set_flag_global = false;
            }
        } else if mgr_mode == 4 {
            state.last_target = None;
            state.current_horizontal = vertical;
            state.current_vertical = step;
            *set_flag_global = true;
        } else {
            state.last_target = None;
            if state.current_horizontal > vertical {
                state.current_horizontal -= horizontal;
                if state.current_horizontal < vertical {
                    state.current_horizontal = vertical;
                }
            } else if state.current_horizontal < vertical {
                state.current_horizontal += horizontal;
                if state.current_horizontal > vertical {
                    state.current_horizontal = vertical;
                }
            }
            if state.current_vertical > step {
                state.current_vertical -= horizontal;
                if state.current_vertical < step {
                    state.current_vertical = step;
                    *set_flag_global = true;
                } else {
                    *set_flag_global = false;
                }
            } else if state.current_vertical < step {
                state.current_vertical += horizontal;
                if state.current_vertical > step {
                    state.current_vertical = step;
                    *set_flag_global = true;
                } else {
                    *set_flag_global = false;
                }
            } else {
                *set_flag_global = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_marked() {
        let mut flag = true;
        scan_marked_references(&mut flag,
            || Some(1),
            |_| vec![Some((true, false)), Some((true, true))],
            |_| {}, |_| {});
        assert!(flag);
    }

    #[test]
    fn blend_posture() {
        let mut state = BlendState::default();
        update_posture_blend(&mut state, 0.5, 1.0, 0.5, 0.1, false, 0.0, 0.0, 0.0,
            || 0, || 0, || false, || false,
            |_| [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            |_| [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            |a, _| a);
        assert!(state.result_angle >= 0.0);
    }
}
