//! バッチ15: 対象入替、遮蔽判定、フェード/被写界深度、照準計算、入力長押し。

pub type V3 = [f32; 3];

fn vadd(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn vsub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn vlen(a: V3) -> f32 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
fn vdot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }

/// VA 00772b70: 現在要素の入替確認。要素 ID が一方のフィールドと一致し、
/// 対応する側のフラグが立っていれば、もう一方の値を要素へ適用する。その後呼び出しを行う。
pub fn check_item_swap(
    item: Option<(u32, u32)>, // (id, 適用先へ渡す識別子は呼び出し側で解決)
    field_a: u32,
    field_b: u32,
    inner_flags: u32,
    mut current_target_flags: impl FnMut() -> u32,
    mut apply: impl FnMut(u32),
    mut finish: impl FnMut(),
) {
    if let Some((id, _)) = item {
        if id == field_b && (inner_flags & 1) != 0 {
            apply(field_a);
        } else if id == field_a && (current_target_flags() & 1) != 0 {
            apply(field_b);
        }
        finish();
    }
}

/// VA 00772ce0 のピッカー状態。
#[derive(Default)]
pub struct PickerState {
    pub initialized: bool,
}

/// VA 00772ce0: 遮蔽判定。ピッカーを遅延初期化し、3 方向のレイで当たりを見て、
/// 法線との内積が正で除外集合に親が含まれなければ遮蔽とする。
/// 全て外れれば自己側の確認結果を返す。
#[allow(clippy::too_many_arguments)]
pub fn check_blocked(
    picker: &mut PickerState,
    root: Option<usize>,
    pos: V3,
    height_value: f32,
    mut init_picker: impl FnMut(),
    mut set_target: impl FnMut(Option<usize>),
    mut pick: impl FnMut(V3, V3, bool) -> Option<(V3, usize)>,
    mut set_contains: impl FnMut(usize) -> bool,
    mut reset_picker: impl FnMut(bool),
    mut fallback_check: impl FnMut() -> bool,
) -> bool {
    let root = match root {
        None => return false,
        Some(r) => r,
    };
    if !picker.initialized {
        picker.initialized = true;
        init_picker();
    }
    let mut p = pos;
    let mut blocked = false;
    p[2] += height_value * 0.25;
    set_target(Some(root));
    let dirs: [V3; 3] = [[0.0, 24.0, 0.0], [24.0, -24.0, 0.0], [-24.0, -24.0, 0.0]];
    for dir in dirs {
        let start = vadd(p, dir);
        if let Some((normal, parent)) = pick(start, dir, false) {
            if vdot(dir, normal) > 0.0 && !set_contains(parent) {
                blocked = true;
            }
        }
        if blocked {
            break;
        }
    }
    set_target(None);
    reset_picker(false);
    if blocked {
        return true;
    }
    fallback_check()
}

/// VA 00773160 のフェード状態。
#[derive(Default)]
pub struct FadeState {
    pub value: f32,
    pub rate: f32,
    pub flags: u32,
}

/// VA 00773160: フェードの更新。遅延生成し、条件で目標を切り替え、
/// 歩幅ずつ近づけて範囲へ丸め、値とレートを書き戻す。
pub fn update_fade(
    fade: &mut Option<FadeState>,
    mode_flag: bool,
    global_flag: &mut bool,
    max_value: f32,
    step_divisor: f32,
    dt: f32,
    rate_value: f32,
    mut create: impl FnMut() -> Option<FadeState>,
    mut is_active: impl FnMut() -> bool,
) {
    if fade.is_none() {
        *fade = create();
        if let Some(f) = fade {
            f.flags |= 1;
        }
    }
    let f = fade.as_mut().unwrap();
    let mut target = 0.0;
    let mut cur = f.value;
    if is_active() && !mode_flag {
        *global_flag = true;
        target = max_value;
    } else {
        *global_flag = false;
    }
    if target != cur {
        let step = 1.0 / step_divisor * dt;
        if cur < target {
            cur += step;
        } else {
            cur -= step;
        }
        cur = if cur > max_value { max_value } else if cur < 0.0 { 0.0 } else { cur };
    }
    f.value = cur;
    f.rate = rate_value;
}

/// VA 00773290 のモディファイア状態。
#[derive(Default, Clone, Copy)]
pub struct ModifierState {
    pub strength: f32,
}

/// VA 00773290: 被写界深度と放射ブラーの更新。両者を遅延生成し、モードと対象で
/// 目標強度を決め、歩幅ずつ近づけて丸め、強度と距離/強さを書き戻す。
#[allow(clippy::too_many_arguments)]
pub fn update_depth_and_blur(
    dof: &mut Option<ModifierState>,
    blur: &mut Option<ModifierState>,
    mode: i32,
    target_pos: Option<V3>,
    self_pos: V3,
    max_a: f32,
    max_f: f32,
    step_divisor: f32,
    dt: f32,
    mut create_dof: impl FnMut() -> Option<ModifierState>,
    mut create_blur: impl FnMut() -> Option<ModifierState>,
    mut set_flag: impl FnMut(bool),
    mut dof_set_strength: impl FnMut(f32),
    mut dof_set_distance: impl FnMut(f32),
    mut blur_set_strength: impl FnMut(f32),
    mut blur_set_intensity: impl FnMut(f32),
) {
    if dof.is_none() {
        *dof = create_dof();
        if dof.is_some() {
            set_flag(true);
        }
    }
    if blur.is_none() {
        *blur = create_blur();
        if blur.is_some() {
            set_flag(true);
        }
    }
    let mut p = 0.0;
    let mut s = 0.0;
    let mut i = 0.0;
    let mut h = dof.unwrap().strength;
    let mut eb = blur.unwrap().strength;
    if (mode == 2 || mode == 3) && target_pos.is_some() {
        s = max_a;
        p = max_f;
        i = vlen(vsub(target_pos.unwrap(), self_pos));
    }
    if p != h {
        let step = (1.0 / step_divisor) * dt;
        if p > h {
            h += step;
        } else {
            h -= step;
        }
        h = h.clamp(0.0, max_f);
    }
    if s != eb {
        let step = (1.0 / step_divisor) * dt;
        if s > eb {
            eb += step;
        } else {
            eb -= step;
        }
        eb = eb.clamp(0.0, max_a);
    }
    dof_set_strength(h);
    dof_set_distance(i);
    blur_set_strength(eb);
    blur_set_intensity(i);
}

/// VA 00774600: リストの N 番目を返す。
pub fn list_nth<T: Copy>(list: &[T], index: usize) -> Option<T> {
    list.get(index).copied()
}

/// VA 00774840 の保持状態。
#[derive(Default)]
pub struct HoldState {
    pub timer: f32,
    pub flag: bool,
    pub done: bool,
}

/// VA 00774840: 入力長押しの検出。ボタンの状態で 3 分岐し、長押しが成立したら
/// 集合への登録可否で 2 種類の通知と音を出し、完了フラグを立てる。
/// 後段で UI のフィールド条件による解除通知を行う。
#[allow(clippy::too_many_arguments)]
pub fn update_hold_input(
    state: &mut HoldState,
    dt: f32,
    limit: f32,
    global_target: Option<usize>,
    player_flags: u32,
    ui_field: bool,
    ui_flags: (bool, bool),
    mut query: impl FnMut(i32, i32) -> bool,
    mut set_insert: impl FnMut(Option<usize>, i32) -> bool,
    mut set_remove: impl FnMut(Option<usize>, i32, i32),
    mut ui_call: impl FnMut(i32, i32, i32),
    mut play_sound: impl FnMut(i32),
    mut field_call: impl FnMut(Option<usize>, i32),
) {
    if !state.done && query(0xe, 2) && state.timer < limit {
        state.flag = true;
    } else if !query(0xe, 1) && !query(0xe, 0) {
        state.flag = false;
        state.timer = 0.0;
        state.done = false;
    } else {
        state.timer += dt;
        if !state.done && ui_field && state.timer > limit {
            let p = global_target.map(|g| g + 1);
            if set_insert(p, 1) {
                ui_call(1, 0, 1);
                ui_call(0, 0, 1);
                play_sound(0);
                set_remove(p, 0, 0);
            } else if (player_flags & 4) == 0 {
                ui_call(1, 1, 1);
                ui_call(0, 1, 1);
                play_sound(1);
                field_call(global_target, 0);
            }
            state.done = true;
        }
    }
    if (ui_flags.0 || ui_flags.1) && !ui_field {
        ui_call(1, 0, 1);
        ui_call(0, 0, 1);
        set_remove(global_target.map(|g| g + 1), 0, 0);
    }
}

/// VA 00774b50: 特定種別の確認。内部の 2 段先の種別が 0xA7 か 0xB2 なら 1、
/// そうでなければ別の確認が非 0 かを返す。
pub fn check_special_type(
    inner: Option<usize>,
    mut sub_of: impl FnMut(usize) -> Option<usize>,
    mut type_of: impl FnMut(usize) -> i32,
    mut other_check: impl FnMut() -> i32,
) -> bool {
    if let Some(a) = inner {
        if let Some(b) = sub_of(a) {
            let t = type_of(b);
            if t == 0xA7 || type_of(b) == 0xB2 {
                let _ = t;
                return true;
            }
        }
    }
    other_check() != 0
}
