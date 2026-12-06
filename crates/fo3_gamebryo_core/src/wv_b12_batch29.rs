//! バッチ29: 戦闘相手の同期、対象差し替え、所有者設定、アイテム可否、重量合計、実行可否。

/// VA 0076ee70 の対象見え方。
#[derive(Clone, Copy)]
pub struct SyncActor {
    pub token: usize,
    pub field: i32,
    pub deep: Option<(f32, usize)>, // (開始値, 内部トークン)
    pub result: f32,
}

/// VA 0076ee70: 戦闘相手の同期。両者が揃い、条件を満たせば両者へ値を送り、
/// それぞれ内部の差分を結果へ書く。
pub fn sync_combat_pair(
    first: Option<SyncActor>,
    second: Option<SyncActor>,
    process: Option<usize>,
    mut check_a: impl FnMut(usize) -> bool,
    mut check_b: impl FnMut(usize) -> bool,
    mut mode_value: impl FnMut() -> i32,
    mut send_value: impl FnMut(usize, i32),
    mut deep_value: impl FnMut(usize, i32) -> f32,
) -> (Option<SyncActor>, Option<SyncActor>) {
    let (mut first, mut second) = match (first, second) {
        (Some(f), Some(s)) => (f, s),
        other => return other,
    };
    let proc = match process {
        None => return (Some(first), Some(second)),
        Some(p) => p,
    };
    if !check_a(proc) {
        return (Some(first), Some(second));
    }
    if !check_b(proc) {
        return (Some(first), Some(second));
    }
    if mode_value() != 5 {
        return (Some(first), Some(second));
    }
    if first.field != 1 {
        return (Some(first), Some(second));
    }
    send_value(first.token, 4);
    send_value(second.token, 4);
    if let Some((start, inner)) = first.deep {
        first.result = deep_value(inner, 1) - start;
    }
    if let Some((start, inner)) = second.deep {
        second.result = deep_value(inner, 1) - start;
    }
    (Some(first), Some(second))
}

/// VA 0076f450: 対象の差し替え。違う対象なら旧対象を解放し、新対象を取り付け、
/// ハンドルが有効ならリセットしてフィールドを 0 にする。
pub fn replace_target(
    target: &mut Option<usize>,
    new_target: Option<usize>,
    handle_valid: bool,
    extra_field: &mut i32,
    mut release: impl FnMut(usize, bool),
    mut attach: impl FnMut(usize, bool),
    mut handle_reset: impl FnMut(),
) {
    if *target != new_target {
        if let Some(t) = *target {
            release(t, true);
        }
        *target = new_target;
        if let Some(t) = new_target {
            attach(t, false);
        }
        if handle_valid {
            handle_reset();
            *extra_field = 0;
        }
    }
}

/// VA 0076fbe0: 所有者の設定。アクターの確認が通らなければ通知し、所有者を設定する。
pub fn set_owner(
    actor: usize,
    self_token: usize,
    mut actor_check: impl FnMut(usize, bool) -> bool,
    mut notify: impl FnMut(),
    mut actor_set_owner: impl FnMut(usize, usize),
) {
    if !actor_check(actor, true) {
        notify();
    }
    actor_set_owner(actor, self_token);
}

/// VA 00774bb0: アイテム使用可否。制限と種別と値で判定する。
pub fn item_is_usable(
    form_type: i32,
    restricted: bool,
    high_flag: u8,
    extra: Option<ExtraView>,
    mut extra_check: impl FnMut(usize) -> bool,
    mut extra_value: impl FnMut(usize) -> Option<f32>,
    mut form_value: impl FnMut() -> i32,
    mut check_usable: impl FnMut() -> bool,
) -> bool {
    let mut result = true;
    if restricted {
        if form_type != 0x28 || ((!(high_flag as i32)) & 1) == 0 {
            result = false;
        }
    }
    let mut value: Option<f32> = None;
    if let Some(e) = extra {
        if extra_check(e.token) {
            result = false;
        }
        value = extra_value(e.token);
    }
    let value = value.unwrap_or(form_value() as f32);
    match form_type {
        0x18 | 0x28 => {
            if value <= 0.0 {
                result = false;
            }
        }
        0x19 | 0x1d | 0x1e | 0x2f => {}
        0x1a => {
            if !check_usable() {
                result = false;
            }
        }
        0x29 => {
            result = false;
        }
        _ => {
            result = false;
        }
    }
    result
}

/// VA 00774bb0 の追加データ見え方。
#[derive(Clone, Copy)]
pub struct ExtraView {
    pub token: usize,
}

/// VA 00774cf0: 重量の合計。合計を 0 に戻し、フラグがあれば各要素の
/// キー値と件数を掛けて加える（double 経由）。
pub fn sum_weights(
    total: &mut f32,
    flag: bool,
    elements: &[(i32, i32)], // (キー, 件数)
    mut key_value: impl FnMut(i32) -> f64,
) {
    *total = 0.0;
    if !flag {
        return;
    }
    for (key, count) in elements {
        let w = *count as f64;
        *total = (key_value(*key) * w + *total as f64) as f32;
    }
}

/// VA 00774f40: 実行可否の検査。失敗理由ごとにメッセージを出して false を返し、
/// 全て通れば対象の確認結果を返す。
#[allow(clippy::too_many_arguments)]
pub fn check_can_run(
    process: Option<usize>,
    field_value: Option<usize>,
    mut manager_check: impl FnMut() -> bool,
    mut show_message: impl FnMut(i32, bool),
    mut manager_list: impl FnMut() -> Option<usize>,
    mut list_is_empty: impl FnMut(usize) -> bool,
    mut list_clear: impl FnMut(usize),
    mut list_free: impl FnMut(usize),
    mut first_node: impl FnMut() -> Option<usize>,
    mut node_next: impl FnMut(usize) -> Option<usize>,
    mut node_is_empty: impl FnMut(usize) -> bool,
    mut node_item_check: impl FnMut(usize) -> bool,
    mut player_check_a: impl FnMut() -> bool,
    mut player_count_a: impl FnMut() -> i32,
    mut player_count_b: impl FnMut() -> i32,
    mut player_check_b: impl FnMut() -> bool,
    mut target_check: impl FnMut(usize) -> bool,
    mut fallback_target: impl FnMut() -> Option<usize>,
    mut fallback_check: impl FnMut(usize) -> bool,
) -> bool {
    if manager_check() {
        show_message(0, true);
        return false;
    }
    if let Some(list) = manager_list() {
        if !list_is_empty(list) {
            show_message(1, true);
            list_clear(list);
            list_clear(list);
            list_free(list);
            return false;
        }
    }
    let mut node = first_node();
    if process.is_some() {
        while let Some(n) = node {
            let next = node_next(n);
            if node_is_empty(n) {
                break;
            }
            if node_item_check(n) {
                show_message(2, true);
                return false;
            }
            node = next;
        }
    }
    if field_value.is_none() {
        show_message(3, true);
        return false;
    }
    if player_check_a() {
        show_message(4, false);
        return false;
    }
    if player_count_a() < 1 || player_count_b() < 1 {
        show_message(2, true);
        return false;
    }
    if player_check_b() {
        show_message(5, true);
        return false;
    }
    let ok = match field_value {
        Some(t) => !target_check(t),
        None => match fallback_target() {
            Some(t) => !fallback_check(t),
            None => false,
        },
    };
    if !ok {
        show_message(6, true);
    }
    ok
}

/// VA 00775430 の自己状態。
#[derive(Default)]
pub struct SetState {
    pub state: bool,
    pub flag: bool,
}

/// VA 00775430: 設定状態の切替。変化を記録して状態を反転し、関連と条件で
/// 大域値の控え・適用呼び出し・フラグ設定を行い、変化したかを返す。
#[allow(clippy::too_many_arguments)]
pub fn toggle_set_state(
    state: &mut SetState,
    input: bool,
    global_flag: bool,
    related: Option<usize>,
    related_flags: u32,
    saved_pos: &mut [f32; 3],
    related_pos: [f32; 3],
    global_out: &mut i32,
    global_setting: i32,
    mgr_flags: (bool, bool),
    mut query: impl FnMut(i32) -> bool,
    mut is_set: impl FnMut() -> bool,
    mut apply: impl FnMut(bool),
) -> bool {
    let changed = state.state == input;
    state.state = !input;
    if state.state && query(0) {
        *global_out = global_setting;
    }
    if !global_flag && related.is_some() && is_set() && changed {
        *saved_pos = related_pos;
        apply(!is_set());
    } else if !global_flag && related.is_some() && (related_flags & 1) != 0 && !is_set() {
        state.flag = true;
    }
    if changed && mgr_flags.0 && mgr_flags.1 {
        state.flag = state.state;
        apply(true);
    }
    changed
}

/// VA 00775520: 要求状態の適用。適用済みか上限超過なら何もしない。
/// 大域フラグで適用結果が変わり、対象があり新状態が 0 なら適用を呼ぶ。
pub fn apply_requested_state(
    requested: u8,
    applied: &mut u8,
    global_value: f32,
    limit: f32,
    global_flag: bool,
    has_target: bool,
    mut apply: impl FnMut(i32),
) {
    if requested == *applied || global_value > limit {
        return;
    }
    let proceed = {
        *applied = requested;
        !global_flag
    };
    if proceed && has_target && requested == 0 {
        apply(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usable_checks() {
        assert!(item_is_usable(0x19, false, 0, None, |_| false, |_| None, || 3, || true));
        assert!(!item_is_usable(0x29, false, 0, None, |_| false, |_| None, || 3, || true));
        assert!(!item_is_usable(0x28, false, 0, None, |_| false, |_| None, || 0, || true));
    }

    #[test]
    fn weights_sum() {
        let mut total = 9.0;
        sum_weights(&mut total, true, &[(1, 2), (2, 3)], |k| k as f64 * 0.5);
        assert_eq!(total, 4.0);
    }
}
