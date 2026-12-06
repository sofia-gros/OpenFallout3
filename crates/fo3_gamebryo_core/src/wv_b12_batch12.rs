//! バッチ12: 転送、対象選択、リスト一掃、アクター値変更と心拍処理。

/// VA 00765580: 内部対象があれば取得し、あれば値で適用する。
pub fn forward_float_to_inner(
    inner_present: bool,
    f: f32,
    mut get_target: impl FnMut() -> Option<usize>,
    mut apply: impl FnMut(usize, f32),
) {
    if inner_present {
        if let Some(t) = get_target() {
            apply(t, f);
        }
    }
}

/// VA 0076dd30 の管理者状態。
#[derive(Default)]
pub struct TargetManagerState {
    pub slot: Option<usize>,
}

/// VA 0076dd30: 対象候補の選択。2 者の距離の小さい方と、現在のスロットの探査値とを比べ、
/// 自身が候補なら スロットを空にし、そうでなければ条件に応じて候補へ差し替える。
#[allow(clippy::too_many_arguments)]
pub fn choose_manager_target(
    state: &mut TargetManagerState,
    manager: usize,
    a: usize,
    b: usize,
    candidate: usize,
    max_best: f32,
    mut distance: impl FnMut(usize) -> f32,
    mut slot_test_first: impl FnMut(usize) -> bool,
    mut slot_probe_first: impl FnMut(usize) -> f32,
    mut slot_test_second: impl FnMut(usize) -> bool,
    mut slot_probe_second: impl FnMut(usize) -> f32,
) {
    let mut d1 = distance(a);
    let d2 = distance(b);
    if d2 < d1 {
        d1 = d2;
    }
    let mut best = max_best;
    if let Some(slot) = state.slot {
        if slot_test_first(slot) {
            best = slot_probe_first(slot);
        }
        if slot_test_second(slot) {
            let t = slot_probe_second(slot);
            if t < best {
                best = t;
            }
        }
    }
    if b == manager || a == manager {
        state.slot = None;
        return;
    }
    if (state.slot.is_none() && d1 <= 1200.0) || (state.slot.is_some() && best >= d1) {
        state.slot = Some(candidate);
    }
}

/// VA 00778920 の参照ノード。
#[derive(Clone, Copy)]
pub struct RefNode {
    pub token: usize,
    pub flags: u32,
}

/// VA 00778920: リスト一掃。3D を持つ参照は 2 つの適用を行って取り除き、
/// フラグの第 22 ビットを落とす。持たない参照は飛ばす。空ノードで終了する。
pub fn purge_refs_with_3d(
    nodes: &mut Vec<Option<RefNode>>,
    mut get_3d: impl FnMut(usize) -> Option<usize>,
    mut apply_first: impl FnMut(usize, bool, bool, bool, bool),
    mut apply_second: impl FnMut(usize, bool, bool, bool),
    mut clear_ref_flag: impl FnMut(usize, u32),
) {
    if nodes.is_empty() || (nodes.len() == 1 && nodes[0].is_none()) {
        return;
    }
    let mut i = 0;
    while i < nodes.len() {
        if i + 1 >= nodes.len() && nodes[i].is_none() {
            break;
        }
        match nodes[i] {
            Some(r) => {
                if get_3d(r.token).is_some() {
                    let v = get_3d(r.token).unwrap();
                    apply_first(v, true, true, true, true);
                    let v2 = get_3d(r.token).unwrap();
                    apply_second(v2, true, true, false);
                    nodes.remove(i);
                    clear_ref_flag(r.token, !(1 << 22));
                } else {
                    i += 1;
                }
            }
            None => {
                i += 1;
            }
        }
    }
}

/// VA 0076e6a0: 浮動小数でのアクター値変更。
/// 検証とフラグ確認を通れば値を調整し、旧値を控え、合成 (モード 2) して書き、
/// 通知と（体力で負なら）体力処理と最終通知を行う。
#[allow(clippy::too_many_arguments)]
pub fn modify_actor_value_float(
    values: &mut [f32],
    av: i32,
    amount_in: f32,
    source: usize,
    mut validate: impl FnMut(i32, f32) -> bool,
    mut has_flag: impl FnMut(i32, i32) -> bool,
    mut adjust: impl FnMut(i32, f32, usize) -> f32,
    mut has_base: impl FnMut(i32) -> bool,
    mut current: impl FnMut(i32) -> f32,
    mut combine: impl FnMut(f32, f32, i32) -> f32,
    mut notify_first: impl FnMut(i32),
    mut on_health: impl FnMut(usize, f32),
    mut notify_second: impl FnMut(i32, bool),
    mut notify_final: impl FnMut(i32, f32, f32, usize),
) {
    if !validate(av, amount_in) {
        return;
    }
    if has_flag(av, 0x100) {
        return;
    }
    let amount = adjust(av, amount_in, source);
    let old = if has_base(av) { current(av) } else { 0.0 };
    if av != -1 {
        let idx = av as usize;
        values[idx] = combine(values[idx], amount, 2);
    }
    notify_first(av);
    if av == 16 && amount < 0.0 {
        on_health(source, amount);
    }
    notify_second(av, false);
    notify_final(av, old, amount, source);
}

/// VA 0076e7c0 / 0076eab0 の心拍まわりの共通処理。
/// 閾値の取得は比較のたびに呼ばれる（短絡評価の順序を保つ）。
#[allow(clippy::too_many_arguments)]
fn health_heartbeat(
    old_ratio: f32,
    new_ratio: f32,
    delta_negative: bool,
    source: usize,
    delta: f32,
    high_direct: f32,
    mut high_call: impl FnMut() -> f32,
    mut low_call: impl FnMut() -> f32,
    sound_name_first: &str,
    sound_name_second: &str,
    mut damage_effect: impl FnMut(usize, f32),
    mut heartbeat_stop: impl FnMut(i32),
    mut heartbeat_reset_first: impl FnMut(),
    mut heartbeat_reset_second: impl FnMut(),
    mut heartbeat_create: impl FnMut(&str, i32),
    mut heartbeat_enable: impl FnMut(bool),
) {
    if delta_negative {
        damage_effect(source, delta);
    }
    if new_ratio <= 0.0 || new_ratio > high_direct {
        heartbeat_stop(1000);
    } else if new_ratio <= high_call()
        && new_ratio > low_call()
        && (old_ratio <= low_call() || old_ratio > high_call())
    {
        heartbeat_reset_first();
        heartbeat_reset_second();
        heartbeat_create(sound_name_first, 0x31);
        heartbeat_enable(true);
    } else if old_ratio > low_call() && new_ratio <= low_call() {
        heartbeat_reset_first();
        heartbeat_reset_second();
        heartbeat_create(sound_name_second, 0x31);
        heartbeat_enable(true);
    }
}

/// VA 0076e7c0: 整数デルタでのアクター値変更（心拍処理付き）。
#[allow(clippy::too_many_arguments)]
pub fn modify_actor_value_int(
    av: i32,
    delta_in: i32,
    source: usize,
    high_direct: f32,
    mut validate: impl FnMut(i32, i32) -> bool,
    mut flag_blocking: impl FnMut(i32) -> bool,
    mut flag_mode: impl FnMut(i32) -> bool,
    mut current: impl FnMut(i32) -> f32,
    mut maximum: impl FnMut(i32) -> f32,
    mut adjust: impl FnMut(i32, i32, usize) -> i32,
    mut has_base: impl FnMut(i32) -> bool,
    mut apply: impl FnMut(i32, i32, i32, i32),
    mut notify_first: impl FnMut(i32),
    mut damage_effect: impl FnMut(usize, i32),
    mut heartbeat_stop: impl FnMut(i32),
    mut heartbeat_reset_first: impl FnMut(),
    mut heartbeat_reset_second: impl FnMut(),
    mut heartbeat_create: impl FnMut(&str, i32),
    mut heartbeat_enable: impl FnMut(bool),
    mut high_call: impl FnMut() -> f32,
    mut low_call: impl FnMut() -> f32,
    mut notify_second: impl FnMut(i32, bool),
    mut notify_final: impl FnMut(i32, f32, i32, usize),
) {
    if !validate(av, delta_in) {
        return;
    }
    if flag_blocking(av) {
        return;
    }
    let old_ratio = if av == 16 { current(16) / maximum(16) } else { 1.0 };
    let delta = adjust(av, delta_in, source);
    let old_value = if has_base(av) { current(av) } else { 0.0 };
    let mode = if flag_mode(av) { 1 } else { 0 };
    apply(2, av, delta, mode);
    notify_first(av);
    if av == 16 {
        let new_ratio = current(16) / maximum(16);
        health_heartbeat(
            old_ratio,
            new_ratio,
            (delta as f32) < 0.0,
            source,
            delta as f32,
            high_direct,
            &mut high_call,
            &mut low_call,
            "UIHealthHeartbeatALP",
            "UIHealthHeartbeatBLP",
            |s, d| damage_effect(s, d as i32),
            &mut heartbeat_stop,
            &mut heartbeat_reset_first,
            &mut heartbeat_reset_second,
            &mut heartbeat_create,
            &mut heartbeat_enable,
        );
    }
    notify_second(av, false);
    notify_final(av, old_value, delta, source);
}

/// VA 0076eab0: 浮動小数デルタでのアクター値変更（心拍処理付き、0076e7c0 の別形）。
/// 阻止フラグは表の第 8、モードフラグは第 9 で判定し、効果音名は大域文字列から取る。
#[allow(clippy::too_many_arguments)]
pub fn modify_actor_value_float_heartbeat(
    av: i32,
    delta_in: f32,
    source: usize,
    high_direct: f32,
    sound_name_first: &str,
    sound_name_second: &str,
    mut validate: impl FnMut(i32, f32) -> bool,
    mut table_flag: impl FnMut(i32, i32) -> bool,
    mut current: impl FnMut(i32) -> f32,
    mut maximum: impl FnMut(i32) -> f32,
    mut adjust: impl FnMut(i32, f32, usize) -> f32,
    mut has_base: impl FnMut(i32) -> bool,
    mut apply: impl FnMut(i32, i32, f32, i32),
    mut notify_first: impl FnMut(i32),
    mut damage_effect: impl FnMut(usize, f32),
    mut heartbeat_stop: impl FnMut(i32),
    mut heartbeat_reset_first: impl FnMut(),
    mut heartbeat_reset_second: impl FnMut(),
    mut heartbeat_create: impl FnMut(&str, i32),
    mut heartbeat_enable: impl FnMut(bool),
    mut high_call: impl FnMut() -> f32,
    mut low_call: impl FnMut() -> f32,
    mut notify_second: impl FnMut(i32, bool),
    mut notify_final: impl FnMut(i32, f32, f32, usize),
) {
    if !validate(av, delta_in) {
        return;
    }
    if table_flag(av, 8) {
        return;
    }
    let old_ratio = if av == 16 { current(16) / maximum(16) } else { 1.0 };
    let delta = adjust(av, delta_in, source);
    let old_value = if has_base(av) { current(av) } else { 0.0 };
    let mode = if table_flag(av, 9) { 1 } else { 0 };
    apply(2, av, delta, mode);
    notify_first(av);
    if av == 16 {
        let new_ratio = current(16) / maximum(16);
        health_heartbeat(
            old_ratio,
            new_ratio,
            delta < 0.0,
            source,
            delta,
            high_direct,
            &mut high_call,
            &mut low_call,
            sound_name_first,
            sound_name_second,
            &mut damage_effect,
            &mut heartbeat_stop,
            &mut heartbeat_reset_first,
            &mut heartbeat_reset_second,
            &mut heartbeat_create,
            &mut heartbeat_enable,
        );
    }
    notify_second(av, false);
    notify_final(av, old_value, delta, source);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn choose_target() {
        let mut st = TargetManagerState::default();
        choose_manager_target(&mut st, 99, 1, 2, 7, 1e9,
            |a| if a == 1 { 500.0 } else { 300.0 },
            |_| false, |_| 0.0, |_| false, |_| 0.0);
        assert_eq!(st.slot, Some(7)); // d1=300 <= 1200
        choose_manager_target(&mut st, 99, 99, 2, 8, 1e9,
            |_| 10.0, |_| false, |_| 0.0, |_| false, |_| 0.0);
        assert_eq!(st.slot, None); // a == manager
    }

    #[test]
    fn modify_float_pipeline() {
        let mut values = [0.0f32; 32];
        values[16] = 50.0;
        let log = RefCell::new(Vec::new());
        modify_actor_value_float(&mut values, 16, -10.0, 3,
            |_, _| true,
            |_, _| false,
            |_, amt, _| amt,
            |_| true,
            |_| 50.0,
            |cur, amt, _| cur + amt,
            |av| log.borrow_mut().push(('a', av)),
            |_, amt| log.borrow_mut().push(('h', amt as i32)),
            |av, _| log.borrow_mut().push(('b', av)),
            |av, _, _, _| log.borrow_mut().push(('c', av)));
        assert_eq!(values[16], 40.0);
        assert_eq!(*log.borrow(), vec![('a', 16), ('h', -10), ('b', 16), ('c', 16)]);
    }

    #[test]
    fn purge_refs() {
        let mut nodes = vec![Some(RefNode { token: 1, flags: 0 }), Some(RefNode { token: 2, flags: 0 }), None];
        let log = RefCell::new(Vec::new());
        purge_refs_with_3d(&mut nodes,
            |t| if t == 1 { Some(9) } else { None },
            |v, _, _, _, _| log.borrow_mut().push(v),
            |v, _, _, _| log.borrow_mut().push(v + 1),
            |_, _| {});
        assert_eq!(nodes.len(), 2);
        assert_eq!(*log.borrow(), vec![9, 10]);
    }
}
