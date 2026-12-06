//! バッチ28: 切替、エントリ再生、移動合計、能力値適用（3 形）、リンクタイマー。

pub type V3 = [f32; 3];

/// VA 0076d870: 有効状態の反転。管理者の有効を反転し、オプションと組み合わせて
/// 書き込み、UI 側へも反映する。有効化時は位置と 2 フィールドを控える。反転結果を返す。
pub fn toggle_enabled(
    option: bool,
    manager_enabled: &mut bool,
    manager_option: &mut bool,
    saved: &mut (V3, i32, i32),
    self_fields: (i32, i32),
    pos_factor: f32,
    mut ui_set_enabled: impl FnMut(bool),
    mut get_position: impl FnMut() -> V3,
    mut height_of: impl FnMut() -> f32,
) -> bool {
    let enabled = !*manager_enabled;
    *manager_enabled = enabled;
    let new_option = enabled && option;
    *manager_option = new_option;
    ui_set_enabled(enabled);
    if enabled {
        let mut position = get_position();
        position[2] += height_of() * pos_factor;
        *saved = (position, self_fields.0, self_fields.1);
    }
    enabled
}

/// VA 0076d910: エントリの再生。有効なら位置と値を設定して再生し、
/// 無効なら表から引き直してハンドル 3 件をコピーする。
pub fn play_entry(
    entry_valid: bool,
    entry: &mut [usize; 3],
    index: i32,
    pos: V3,
    value: i32,
    mut entry_reset: impl FnMut(),
    mut entry_set_pos: impl FnMut(f32, f32, f32),
    mut entry_set_value: impl FnMut(i32),
    mut entry_play: impl FnMut(i32),
    mut lookup: impl FnMut(i32) -> Option<i32>,
    mut create_entry: impl FnMut(i32) -> [usize; 3],
) {
    if entry_valid {
        entry_reset();
        entry_set_pos(pos[0], pos[1], pos[2]);
        entry_set_value(value);
        entry_play(0);
    } else if let Some(id) = lookup(index) {
        let created = create_entry(id);
        *entry = created;
    }
}

/// VA 0076dcb0: マスクの適用。管理者の内部へ委譲し、マスクに 0x400 があれば
/// 種別が 0x11 のときに末尾へ追加設定を行う。
pub fn apply_mask(
    mask: i32,
    on: bool,
    self_id: u32,
    inner: Option<usize>,
    mut manager_apply: impl FnMut(i32, bool),
    mut group_of: impl FnMut(u32) -> u32,
    mut tail_call: impl FnMut(usize),
    mut get_inner: impl FnMut() -> Option<usize>,
) {
    manager_apply(mask, on);
    if (mask & 0x400) != 0 {
        if inner.is_some() {
            if group_of(self_id) == 0x11 {
                if let Some(tail) = get_inner() {
                    tail_call(tail);
                }
            }
        }
    }
}

/// VA 0076df50: 移動量の合計。対象の 2 値を double で加えて float 化し、設定する。
pub fn sum_movement(
    target: usize,
    mut value_a: impl FnMut(usize) -> f64,
    mut value_b: impl FnMut(usize) -> f64,
    mut base_of: impl FnMut(usize) -> usize,
    mut set_value: impl FnMut(usize, f32),
) {
    let first = value_a(target);
    let second = value_b(target);
    let base = base_of(target);
    set_value(base, (first + second) as f32);
}

/// VA 0076e350: 能力値の適用（整数・一時的）。フラグで早期復帰し、調整した値を
/// 一時的データへ適用し、通知と記録を行う。インデックス 0x10 の負値は追加処理を行う。
pub fn apply_temp_value_int(
    index: i32,
    value_in: i32,
    actor: Option<usize>,
    flags_blocked: bool,
    modifier_data: &mut [f32],
    mut adjust: impl FnMut(i32, i32, Option<usize>) -> i32,
    mut has_value: impl FnMut(i32) -> bool,
    mut get_value: impl FnMut(i32) -> f32,
    mut apply: impl FnMut(f32, f32, i32) -> f32,
    mut notify_a: impl FnMut(i32),
    mut health_call: impl FnMut(Option<usize>, f32),
    mut notify_b: impl FnMut(i32, bool),
    mut record: impl FnMut(i32, f32, f32, Option<usize>),
) {
    if flags_blocked {
        return;
    }
    let value = adjust(index, value_in, actor);
    let cur = if has_value(index) { get_value(index) } else { 0.0 };
    let fvalue = value as f32;
    let delta = fvalue;
    if index != -1 {
        let idx = index as usize;
        modifier_data[idx] = apply(modifier_data[idx], delta, 2);
    }
    notify_a(index);
    if index == 0x10 && value < 0 {
        health_call(actor, fvalue);
    }
    notify_b(index, false);
    record(index, cur, fvalue, actor);
}

/// VA 0076e460: 能力値の適用（小数・一時的）。構造は VA 0076e350 と同じで型が異なる。
pub fn apply_temp_value_float(
    index: i32,
    value_in: f32,
    actor: Option<usize>,
    flags_blocked: bool,
    modifier_data: &mut [f32],
    mut adjust: impl FnMut(i32, f32, Option<usize>) -> f32,
    mut has_value: impl FnMut(i32) -> bool,
    mut get_value: impl FnMut(i32) -> f32,
    mut apply: impl FnMut(f32, f32, i32) -> f32,
    mut notify_a: impl FnMut(i32),
    mut health_call: impl FnMut(Option<usize>, f32),
    mut notify_b: impl FnMut(i32, bool),
    mut record: impl FnMut(i32, f32, f32, Option<usize>),
) {
    if flags_blocked {
        return;
    }
    let value = adjust(index, value_in, actor);
    let cur = if has_value(index) { get_value(index) } else { 0.0 };
    if index != -1 {
        let idx = index as usize;
        modifier_data[idx] = apply(modifier_data[idx], value, 2);
    }
    notify_a(index);
    if index == 0x10 && value < 0.0 {
        health_call(actor, value);
    }
    notify_b(index, false);
    record(index, cur, value, actor);
}

/// VA 0076e570: 能力値の適用（整数・恒常的）。事前確認が通らなければ何もしない。
/// 構造は VA 0076e350 と同じで対象データが異なる。
pub fn apply_perm_value_int(
    index: i32,
    amount: i32,
    actor: Option<usize>,
    flags_blocked: bool,
    permanent_data: &mut [f32],
    mut pre_check: impl FnMut(i32, f32) -> bool,
    mut adjust: impl FnMut(i32, i32, Option<usize>) -> i32,
    mut has_value: impl FnMut(i32) -> bool,
    mut get_value: impl FnMut(i32) -> f32,
    mut apply: impl FnMut(f32, f32, i32) -> f32,
    mut notify_a: impl FnMut(i32),
    mut health_call: impl FnMut(Option<usize>, f32),
    mut notify_b: impl FnMut(i32, bool),
    mut record: impl FnMut(i32, f32, f32, Option<usize>),
) {
    if !pre_check(index, amount as f32) {
        return;
    }
    if flags_blocked {
        return;
    }
    let result = adjust(index, amount, actor);
    let cur = if has_value(index) { get_value(index) } else { 0.0 };
    let value = result as f32;
    let delta = value;
    if index != -1 {
        let idx = index as usize;
        permanent_data[idx] = apply(permanent_data[idx], delta, 2);
    }
    notify_a(index);
    if index == 0x10 && result < 0 {
        health_call(actor, value);
    }
    notify_b(index, false);
    record(index, cur, value, actor);
}

/// VA 0076eda0 のリンク状態。
#[derive(Default)]
pub struct LinkTimerState {
    pub link: Option<usize>,
    pub link_inner_zero: bool,
    pub timer: f32,
    pub active: bool,
    pub complete: bool,
}

/// VA 0076eda0: リンクとタイマーの更新。リンク内部が 0 なら切り離して消し、
/// リンクがあればタイマーを加算、無ければ 0 にする。件数で有効/完了を更新する。
pub fn update_link_timer(
    state: &mut LinkTimerState,
    delta: f32,
    mut detach: impl FnMut(usize),
    mut count_query: impl FnMut() -> (u32, u32),
) {
    if let Some(link) = state.link {
        if state.link_inner_zero {
            detach(link);
            state.link = None;
        }
    }
    if state.link.is_some() {
        state.timer = delta + state.timer;
    } else {
        state.timer = 0.0;
    }
    let (count, total) = count_query();
    if count > 0 {
        state.active = true;
        state.complete = count == total;
    } else {
        state.active = false;
        state.complete = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_flips() {
        let mut enabled = false;
        let mut option = false;
        let mut saved = ([0.0; 3], 0, 0);
        let r = toggle_enabled(true, &mut enabled, &mut option, &mut saved, (7, 8), 2.0,
            |_| {}, || [1.0, 2.0, 3.0], || 10.0);
        assert!(r && enabled && option);
        assert_eq!(saved.0[2], 23.0);
        assert_eq!((saved.1, saved.2), (7, 8));
    }

    #[test]
    fn link_timer_counts() {
        let mut state = LinkTimerState { link: Some(1), timer: 1.0, ..Default::default() };
        update_link_timer(&mut state, 0.5, |_| {}, || (3, 3));
        assert_eq!(state.timer, 1.5);
        assert!(state.active && state.complete);
    }
}
