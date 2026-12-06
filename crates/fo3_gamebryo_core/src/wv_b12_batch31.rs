//! バッチ31: 照準エフェクト、タイマーリスト、エントリ登録、配列消去、会話開始（別形）。

pub type M3 = [[f32; 3]; 3];

const IDENTITY: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// VA 00778a90 の静的状態。
pub struct AimEffectState {
    pub smooth_yaw: f32,
    pub smooth_pitch: f32,
    pub blend_global: f32,
    pub matrix_global: M3,
    pub aim_nodes: [Option<usize>; 256],
    pub effect_nodes: [Option<usize>; 256],
}

impl Default for AimEffectState {
    fn default() -> Self {
        Self {
            smooth_yaw: 0.0,
            smooth_pitch: 0.0,
            blend_global: 0.0,
            matrix_global: IDENTITY,
            aim_nodes: [None; 256],
            effect_nodes: [None; 256],
        }
    }
}

/// VA 00778a90: 照準エフェクトの更新。第 1 部で照準ノードへブレンド済み回転を適用し、
/// 第 2 部で形態に応じた回転を大域行列とエフェクトへ書き込む。
#[allow(clippy::too_many_arguments)]
pub fn update_aim_effect(
    state: &mut AimEffectState,
    item: Option<(u8, usize)>, // (種別値, 時間ソース)
    process_ready: bool,
    has_process: bool,
    dt: f32,
    blend_rate_setting: f32,
    blend_scale_setting: f32,
    timing_value: f32,
    names_table: &[i32],
    mut get_timing: impl FnMut() -> usize,
    mut lookup_name: impl FnMut(i32, f32) -> Option<(String, M3)>,
    mut thread_root: impl FnMut() -> Option<usize>,
    mut find_node: impl FnMut(usize, &str) -> Option<usize>,
    mut held_node: impl FnMut() -> Option<usize>,
    mut aim_compute: impl FnMut(usize, &mut f32, &mut f32),
    mut make_rotation: impl FnMut(f32, f32) -> M3,
    mut blend_factor: impl FnMut(i32) -> f32,
    mut check_special: impl FnMut() -> bool,
    mut node_inner: impl FnMut(usize) -> Option<usize>,
    mut create_effect: impl FnMut() -> usize,
    mut find_global_a: impl FnMut(usize) -> Option<usize>,
    mut find_global_b: impl FnMut(usize) -> Option<usize>,
    mut copy_effect: impl FnMut(usize, usize),
    mut set_node_inner: impl FnMut(usize, usize),
    mut rotation_angles: impl FnMut(M3) -> (f32, f32, f32),
    mut set_effect_matrix: impl FnMut(usize, M3),
    mut multiply: impl FnMut(M3, M3) -> M3,
    mut make_rotation_b: impl FnMut(f32, f32, f32) -> M3,
    mut check_active: impl FnMut() -> bool,
    mut context_flag: impl FnMut(usize) -> bool,
    mut self_root: usize,
    mut find_node_b: impl FnMut(usize, &str) -> Option<usize>,
    mut apply_pitch: impl FnMut(f32),
    mut apply_yaw: impl FnMut(f32),
    blend_scale_b: f32,
) {
    let mut blend = 0.0f32;
    let mut rotation = IDENTITY;
    let mut first_done = false;
    if has_process && process_ready {
        let timing = get_timing();
        let mut which: usize = 0;
        let mut node: Option<usize> = None;
        let name: Option<(String, M3)>;
        if let Some((kind, _)) = item {
            if kind > 2 {
                let form = names_table[kind as usize];
                let found = lookup_name(form, timing_value);
                name = found;
                which = kind as usize;
                if let Some((_, rot)) = &name {
                    rotation = *rot;
                }
            } else {
                name = Some((String::new(), IDENTITY));
            }
        } else {
            name = Some((String::new(), IDENTITY));
        }
        if item.is_none() || item.map(|(k, _)| k <= 2).unwrap_or(false) {
            // 対象なし経路: スレッド側ノードから照準を計算して滑らかにする。
            let root = thread_root();
            let mut ay = 0.0f32;
            let mut ax = 0.0f32;
            if let Some(r) = root {
                node = find_node(r, "aim");
            }
            if let Some(_held) = held_node() {
                if let Some(n) = node {
                    aim_compute(n, &mut ay, &mut ax);
                }
            }
            state.smooth_yaw -= (state.smooth_yaw - ay) * dt * blend_rate_setting;
            state.smooth_pitch -= (state.smooth_pitch - ax) * dt * blend_rate_setting;
            rotation = make_rotation(state.smooth_yaw, state.smooth_pitch);
        }
        if name.is_some() {
            let name_str = name.as_ref().unwrap().0.clone();
            let mut n = state.aim_nodes[which];
            if n.is_none() {
                if let Some(r) = thread_root() {
                    n = find_node(r, &name_str);
                    state.aim_nodes[which] = n;
                }
            }
            if let Some(node_t) = n {
                if let Some((kind, _)) = item {
                    if kind > 2 {
                        blend = blend_factor(2);
                    } else {
                        blend = 1.0;
                    }
                } else {
                    blend = 1.0;
                }
                let special = check_special();
                if !special {
                    blend *= blend_scale_setting;
                }
                let diff = blend - state.blend_global;
                let rate = blend_rate_setting * dt;
                if diff != 0.0 {
                    if diff.abs() > rate {
                        if diff > 0.0 {
                            if !special {
                                state.blend_global += rate;
                                blend = state.blend_global;
                            } else {
                                state.blend_global = blend;
                            }
                        } else {
                            state.blend_global -= rate;
                            blend = state.blend_global;
                        }
                    } else {
                        state.blend_global = blend;
                    }
                }
                match node_inner(node_t) {
                    None => {
                        let fresh = create_effect();
                        set_node_inner(node_t, fresh);
                    }
                    Some(inner) => {
                        if let Some(old) = find_global_a(inner) {
                            if find_global_b(old).is_none() {
                                let fresh = create_effect();
                                copy_effect(fresh, old);
                                set_node_inner(node_t, fresh);
                            }
                        }
                    }
                }
                if let Some(inner) = node_inner(node_t) {
                    if let Some(effect) = find_global_b(inner) {
                        let (x, y, z) = rotation_angles(rotation);
                        let scaled = make_rotation_b(blend * x, blend * y, blend * z);
                        set_effect_matrix(effect, multiply(IDENTITY, scaled));
                    }
                }
                first_done = true;
            }
        }
    }
    let _ = first_done;
    state.matrix_global = IDENTITY;
    if has_process {
        if let Some((kind, time_source)) = item {
            if process_ready {
                let mut form = names_table[kind as usize];
                if check_active() && context_flag(time_source) {
                    form = 0;
                }
                let found = lookup_name(form, timing_value);
                if let Some((name_str, rot)) = found {
                    rotation = rot;
                    if form == 0 {
                        blend = blend_factor(0);
                        blend = blend_scale_b * blend;
                        let (x, y, z) = rotation_angles(rotation);
                        apply_pitch(blend * x);
                        apply_yaw(blend * z);
                        state.matrix_global = make_rotation_b(-z * blend, blend * y, blend * x);
                    } else {
                        let mut n = state.effect_nodes[form as usize];
                        if n.is_none() {
                            n = find_node_b(self_root, &name_str);
                            state.effect_nodes[form as usize] = n;
                        }
                        if let Some(node_t) = n {
                            if node_inner(node_t).is_none() {
                                let fresh = create_effect();
                                set_node_inner(node_t, fresh);
                            }
                            if let Some(inner) = node_inner(node_t) {
                                if let Some(effect) = find_global_b(inner) {
                                    let (x, y, z) = rotation_angles(rotation);
                                    state.matrix_global = make_rotation_b(blend * x, blend * y, blend * z);
                                    let scaled_x = blend * x;
                                    set_effect_matrix(effect, state.matrix_global);
                                    state.matrix_global = make_rotation_b(-z * blend, blend * y, scaled_x);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// VA 00779290 のタイマー要素。
#[derive(Clone, Copy)]
pub struct TimerItem {
    pub token: usize,
    pub time: f32,
    pub kind: i32,
}

/// VA 00779290: タイマーリストの更新。期限切れ要素を先頭から繰り返し除去し、
/// 残りの要素の時間を引く。
pub fn update_timer_list(items: &mut Vec<TimerItem>, dt: f32, mut free_item: impl FnMut(usize)) {
    let mut i = 0;
    while i < items.len() {
        let item = items[i];
        if item.time <= 0.0 && item.kind != 5 && item.kind != 8 {
            items.remove(i);
            free_item(item.token);
            i = 0; // 原典は除去のたびに先頭へ戻る
        } else {
            i += 1;
        }
    }
    for item in items.iter_mut() {
        item.time -= dt;
    }
}

/// VA 00779360: 一致要素の除去。識別子が一致し、リンク条件を満たす最初の要素を取り除く。
pub fn remove_matching_entry(
    items: &mut Vec<(usize, usize, usize)>, // (トークン, 識別子, リンク)
    identity: usize,
    link: Option<usize>,
    mut free_item: impl FnMut(usize),
) {
    for i in 0..items.len() {
        let (token, id, item_link) = items[i];
        if id == identity && (link.is_none() || link == Some(item_link)) {
            items.remove(i);
            free_item(token);
            break;
        }
    }
}

/// VA 007793c0 のエントリ。
#[derive(Clone, Copy)]
pub struct KeyEntry {
    pub token: usize,
    pub key: i32,
    pub value: f32,
    pub obj: Option<usize>,
}

/// VA 007793c0: キー付きエントリの登録。有効中は何もしない。同じキーがあれば
/// 取り出して再利用し、無ければ新規に作り、値を設定して先頭へ追加する。
pub fn register_key_entry(
    active: bool,
    entries: &mut Vec<KeyEntry>,
    id: i32,
    value: f32,
    obj: Option<usize>,
    next_token: &mut usize,
    mut obj_notify: impl FnMut(usize),
) {
    if active {
        return;
    }
    if entries.is_empty() {
        // 先頭節点の確保は呼び出し側の責務として、ここでは空のまま進む。
    }
    let mut entry: Option<KeyEntry> = None;
    for i in 0..entries.len() {
        if entries[i].key == id {
            entry = Some(entries.remove(i));
            break;
        }
    }
    let mut e = match entry {
        Some(e) => e,
        None => {
            *next_token += 1;
            KeyEntry { token: *next_token, key: 0, value: 0.0, obj: None }
        }
    };
    e.key = id;
    e.value = value;
    if let Some(o) = obj {
        obj_notify(o);
    }
    e.obj = obj;
    entries.insert(0, e);
}

/// VA 0077a0e0: 登録リストへの追加。対象の条件で早期復帰し、既存なら値を更新し、
/// 無ければ新規節点を追加する。
pub fn register_list_entry(
    entries: &mut Vec<(usize, bool, bool)>, // (対象, フラグA, フラグB)
    target: usize,
    a2: bool,
    a3: bool,
    target_blocked_a: bool,
    target_blocked_b: bool,
) {
    if target_blocked_a {
        return;
    }
    if target_blocked_b {
        return;
    }
    for e in entries.iter_mut() {
        if e.0 == target {
            e.2 = a3;
            e.1 = a2;
            return;
        }
    }
    entries.push((target, a2, a3));
}

/// VA 0077a250: キー要素の除去。値が一致する節点の値を解放し、
/// 次節点の内容を引き継ぐ（末尾なら値を 0 にする）。
pub fn remove_key_node(
    nodes: &mut Vec<(Option<i32>, usize)>, // (値, トークン)
    key: i32,
    mut free_value: impl FnMut(i32),
    mut clear_node: impl FnMut(usize),
    mut free_node: impl FnMut(usize),
) {
    let mut i = 0;
    while i < nodes.len() {
        match nodes[i].0 {
            None => return,
            Some(v) => {
                if v == key {
                    free_value(v);
                    if i + 1 < nodes.len() {
                        let (next_value, next_token) = nodes[i + 1];
                        nodes[i].0 = next_value;
                        clear_node(next_token);
                        free_node(next_token);
                        nodes.remove(i + 1);
                    } else {
                        nodes[i].0 = None;
                    }
                    return;
                }
            }
        }
        i += 1;
    }
}

/// VA 0077a2c0: 配列の消去。各要素へ呼び出しを行い、ストレージを解放して
/// 件数等を 0 に戻し、経過を 0 にする。
pub fn clear_array(
    elements: &mut Vec<usize>,
    elapsed: &mut f32,
    mut call_each: impl FnMut(usize),
    mut free_storage: impl FnMut(),
) {
    for e in elements.iter() {
        call_each(*e);
    }
    free_storage();
    elements.clear();
    *elapsed = 0.0;
}

/// VA 0077a3b0: 会話の開始（別形）。対象リストを管理者から取り、フラグを立て、
/// パッケージを組み立てて取り付け、対象へ通知する。
#[allow(clippy::too_many_arguments)]
pub fn start_dialogue_alt(
    target: usize,
    a2: i32,
    a3: i32,
    a4: i32,
    process: usize,
    self_token: usize,
    mut manager_find: impl FnMut() -> usize,
    mut set_list: impl FnMut(usize),
    mut set_flag: impl FnMut(bool),
    mut apply_state: impl FnMut(bool),
    mut process_register: impl FnMut(usize, i32, usize),
    mut process_set_flag: impl FnMut(usize, i32),
    mut create_package: impl FnMut(i32) -> usize,
    mut package_flags: impl FnMut(usize, i32),
    mut create_obj_a: impl FnMut() -> usize,
    mut obj_a_init_a: impl FnMut(usize, i32),
    mut obj_a_init_b: impl FnMut(usize, usize),
    mut package_attach_a: impl FnMut(usize, usize),
    mut delete_temp: impl FnMut(usize),
    mut create_obj_b: impl FnMut() -> usize,
    mut package_attach_b: impl FnMut(usize, usize),
    mut package_set_value: impl FnMut(usize, i32),
    mut package_target_a: impl FnMut(usize, i32),
    mut package_target_b: impl FnMut(usize, usize),
    mut package_target_range: impl FnMut(usize, i32),
    mut process_call: impl FnMut(usize),
    mut self_call: impl FnMut(i32),
    mut process_apply: impl FnMut(usize, i32, i32, i32),
    mut attach_package: impl FnMut(usize, i32, i32),
    mut target_notify: impl FnMut(usize),
) {
    let list = manager_find();
    set_list(list);
    set_flag(true);
    apply_state(true);
    process_register(process, 0, self_token);
    process_set_flag(process, 0);
    let pkg = create_package(0x25);
    package_flags(pkg, 6);
    let a = create_obj_a();
    obj_a_init_a(a, 0);
    obj_a_init_b(a, self_token);
    package_attach_a(pkg, a);
    delete_temp(a);
    let b = create_obj_b();
    package_attach_b(pkg, b);
    delete_temp(b);
    package_set_value(pkg, 0x1d);
    package_target_a(pkg, 0);
    package_target_b(pkg, target);
    package_target_range(pkg, 0);
    process_call(process);
    self_call(1);
    process_apply(process, a2, a4, a3);
    attach_package(pkg, 0, 1);
    target_notify(target);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_list_expires() {
        let mut items = vec![
            TimerItem { token: 1, time: 0.0, kind: 1 },
            TimerItem { token: 2, time: 5.0, kind: 5 },
            TimerItem { token: 3, time: -1.0, kind: 2 },
        ];
        let mut freed = Vec::new();
        update_timer_list(&mut items, 0.5, |t| freed.push(t));
        assert_eq!(freed, vec![1, 3]);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].time, 4.5);
    }

    #[test]
    fn key_entry_reuse() {
        let mut entries = vec![KeyEntry { token: 1, key: 7, value: 1.0, obj: None }];
        let mut next = 10;
        register_key_entry(false, &mut entries, 7, 2.0, None, &mut next, |_| {});
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].value, 2.0);
    }
}
