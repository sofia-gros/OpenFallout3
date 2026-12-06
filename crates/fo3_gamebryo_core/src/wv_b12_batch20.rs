//! バッチ20: スケジュール結果、参照解決、待機行動選択、対象/家具選択。

pub type V3 = [f32; 3];

/// VA 00762590 / 00762750 共通: 参照リストの解決と除去。
/// 各要素を ID 解決して変換し、変換できない要素は取り除く（原典の前任ポインタ走査と等価）。
pub fn fixup_ref_list(
    items: &mut Vec<Option<usize>>,
    mut resolve: impl FnMut(usize) -> Option<usize>,
) {
    let mut i = 0;
    while i < items.len() {
        match items[i] {
            Some(obj) => match resolve(obj) {
                Some(r) => {
                    items[i] = Some(r);
                    i += 1;
                }
                None => {
                    items.remove(i);
                }
            },
            None => {
                items.remove(i);
            }
        }
    }
}

/// VA 007623b0 の自己状態。
#[derive(Default)]
pub struct ScheduleState {
    pub f88: i32,
    pub f8c: i32,
}

/// VA 007623b0: スケジュール結果の取得。参照が無ければ 0。スケジュールの種別で
/// 値を決め、種別 6 ならアクター値、対象確認が立てば範囲呼び出しとリスト処理を行い、
/// リストが空なら先頭値を結果にして取り出す。
#[allow(clippy::too_many_arguments)]
pub fn get_schedule_result(
    state: &mut ScheduleState,
    actor: usize,
    actor_id: u32,
    actor_pos: V3,
    reference: Option<usize>,
    flag: bool,
    list_a: &mut Vec<usize>,
    list_b: &mut Vec<usize>,
    mut schedule_alt: impl FnMut(usize) -> Option<usize>,
    mut schedule: impl FnMut(usize) -> Option<usize>,
    mut schedule_kind: impl FnMut(usize) -> i32,
    mut schedule_value: impl FnMut(usize) -> i32,
    mut actor_value: impl FnMut(usize) -> i32,
    mut schedule_check: impl FnMut(usize) -> bool,
    mut schedule_field_a: impl FnMut(usize) -> i32,
    mut schedule_field_b: impl FnMut(usize) -> i32,
    mut ref_try_value: impl FnMut(usize, usize) -> Option<f32>,
    mut range_call: impl FnMut(u32, V3, f32, V3, f32, usize),
    setting_value: f32,
) -> i32 {
    let r = match reference {
        None => return 0,
        Some(r) => r,
    };
    let mut result: i32 = 0;
    let s = if flag { schedule_alt(r) } else { schedule(r) };
    if let Some(s) = s {
        if schedule_kind(s) == 0 {
            result = schedule_value(s);
        }
        if schedule_kind(s) == 6 {
            result = actor_value(actor);
        } else if schedule_check(s) {
            // リスト判定は原典の述語どおり（空のときに作業分岐へ入る）。
            if list_a.is_empty() {
                let k = schedule_kind(s);
                if k == 4 {
                    state.f88 = schedule_field_a(s);
                    state.f8c = 0;
                } else if k == 5 {
                    state.f88 = 0;
                    state.f8c = schedule_field_b(s);
                }
                let f2 = ref_try_value(r, actor).unwrap_or(setting_value);
                range_call(actor_id, actor_pos, f2, actor_pos, f2, actor);
                state.f8c = 0;
                state.f88 = 0;
                while let Some(head) = list_b.first().copied() {
                    list_a.push(head);
                    list_b.remove(0);
                }
                list_b.clear();
            }
            if !list_a.is_empty() {
                result = list_a[0] as i32;
                list_a.remove(0);
            }
        }
    }
    result
}

/// VA 00762590 の参照フィールド群。
#[derive(Default)]
pub struct RefFields {
    pub f158: Option<usize>,
    pub f140: Option<usize>,
    pub f160: Option<usize>,
    pub f1bc: Option<usize>,
    pub f164: Option<usize>,
}

/// VA 00762590: 参照の解決。基底呼び出しの後、各フィールドを ID 解決して変換し、
/// 版数 0x65 以上ではリストの解決と除去を行い、0x71 以上で追加フィールドを解決する。
#[allow(clippy::too_many_arguments)]
pub fn resolve_references(
    fields: &mut RefFields,
    list: &mut Vec<Option<usize>>,
    version: u32,
    a1: usize,
    a2: usize,
    a3: usize,
    mut cast_actor: impl FnMut(usize) -> usize,
    mut base_call: impl FnMut(usize, usize, usize),
    mut self_call: impl FnMut(),
    mut resolve_id: impl FnMut(usize) -> usize,
    mut cast_a: impl FnMut(usize) -> Option<usize>,
    mut cast_b: impl FnMut(usize) -> Option<usize>,
    mut resolve_a: impl FnMut(usize) -> usize,
    mut resolve_b: impl FnMut(usize) -> usize,
    mut register: impl FnMut(usize),
) {
    let actor = cast_actor(a3);
    base_call(a1, a2, a3);
    self_call();
    if let Some(v) = fields.f158 {
        fields.f158 = cast_a(resolve_id(v));
    }
    if let Some(v) = fields.f140 {
        fields.f140 = cast_b(resolve_id(v));
    }
    if let Some(v) = fields.f160 {
        fields.f160 = Some(resolve_a(v));
    }
    if let Some(v) = fields.f1bc {
        fields.f1bc = Some(resolve_b(v));
    }
    register(actor);
    if version >= 0x65 {
        fixup_ref_list(list, |obj| cast_b(resolve_id(obj)));
    }
    if version >= 0x71 {
        if let Some(v) = fields.f164 {
            fields.f164 = Some(resolve_a(v));
        }
    }
}

/// VA 00762ab0 の自己状態。
#[derive(Default)]
pub struct IdlePickState {
    pub timer: f32,
    pub index: u32,
    pub current: Option<usize>,
    pub flag: bool,
    pub flags: u32,
}

/// VA 00762ab0: 待機行動の選択。対象種別で対象を取り直し、条件を満たせば
/// タイマー満了時に候補列から種別 1（順繰り）か種別 0（無作為）で選び、適用する。
/// タイマー未満了なら大域経過分だけ減らす。
#[allow(clippy::too_many_arguments)]
pub fn pick_idle_action(
    state: &mut IdlePickState,
    actor: usize,
    mut force: bool,
    actor_sub_list: Option<usize>,
    actor_node: Option<usize>,
    timer_global: f32,
    timer_global_b: f32,
    dt_global: f32,
    mut get_target: impl FnMut() -> Option<(usize, i32, Option<usize>, i32)>,
    mut check: impl FnMut(usize) -> bool,
    mut node_ready: impl FnMut(usize) -> bool,
    mut actor_blocked: impl FnMut(usize) -> bool,
    mut kind_of: impl FnMut(usize) -> i32,
    mut collect: impl FnMut(usize, usize) -> Vec<usize>,
    mut target_field: impl FnMut(usize) -> Option<usize>,
    mut rand: impl FnMut() -> u32,
    mut apply: impl FnMut(usize, usize, i32, i32, i32, i32),
) {
    let mut t = get_target();
    if let Some((tt, ty, _, fl)) = t {
        if ty == 0x1c {
            t = actor_sub_list.map(|s| (s, ty, None, fl));
            let _ = tt;
        }
    }
    let (target, _ty, sub, x_flags) = match t {
        None => return,
        Some(v) => v,
    };
    let u = actor_node;
    if state.flag {
        state.timer = 0.0;
        force = true;
    }
    if !check(actor) {
        return;
    }
    let x = match sub {
        None => return,
        Some(x) => x,
    };
    let u = match u {
        None => return,
        Some(u) => u,
    };
    if !node_ready(u) && !force {
        return;
    }
    if actor_blocked(actor) {
        return;
    }
    if state.timer <= 0.0 {
        let prev = state.current;
        state.flag = false;
        state.current = None;
        let k = kind_of(x);
        let arr = collect(x, actor);
        let n = arr.len() as u32;
        if n != 0 {
            match k {
                1 => {
                    if state.index != u32::MAX && state.index + 1 < n {
                        state.index += 1;
                    } else {
                        state.index = 0;
                    }
                    state.current = Some(arr[state.index as usize]);
                    if target_field(target) == state.current {
                        state.current = None;
                    }
                    if state.index + 1 >= n && (x_flags & 4) != 0 {
                        state.flags |= 0x40;
                    }
                    state.timer = timer_global;
                }
                0 => {
                    state.current = prev;
                    if prev.is_none() {
                        let r = rand() % n;
                        state.current = Some(arr[r as usize]);
                        state.index = r;
                    } else {
                        while state.current == prev && n > 1 {
                            let r = rand() % n;
                            state.current = Some(arr[r as usize]);
                            state.index = r;
                        }
                    }
                    if target_field(target) == state.current {
                        state.current = None;
                    }
                    if state.current.is_some() {
                        state.timer = timer_global_b;
                        if (x_flags & 4) != 0 {
                            state.flags |= 0x40;
                        }
                    }
                }
                _ => {}
            }
            if let Some(cur) = state.current {
                apply(actor, cur, 2, 1, 0, 1);
            }
        }
    } else {
        state.timer -= dt_global;
    }
}

/// VA 007633a0: 対象の選択。条件で検出を行い、リストから対象を選び（確認が立てば除去、
/// そうでなければ無作為位置）、設定と開始を行い、リセット条件で片付ける。
#[allow(clippy::too_many_arguments)]
pub fn select_target(
    target: &mut Option<usize>,
    list: &mut Vec<usize>,
    actor: usize,
    actor_active: bool,
    actor_kind: i32,
    mut detect: impl FnMut(usize, i32, i32),
    mut refresh: impl FnMut(),
    mut target_check: impl FnMut(usize) -> bool,
    mut rand: impl FnMut() -> i32,
    mut set_target: impl FnMut(Option<usize>),
    mut start: impl FnMut(usize, i32),
    mut actor_done: impl FnMut(usize) -> bool,
    mut reset: impl FnMut(i32),
    mut update: impl FnMut(usize, i32, i32, i32, i32, i32),
) {
    if actor_active && actor_kind == 0 && target.is_none() && list.is_empty() {
        detect(actor, 0, 0);
    }
    if actor_kind != 9 && actor_active {
        if target.is_none() && !list.is_empty() {
            *target = Some(list[0]);
            refresh();
            let t = target.unwrap();
            if target_check(t) {
                list.retain(|&x| x != t);
            } else {
                let count = list.len() as i32;
                let mut idx = rand() % count;
                if idx >= count {
                    idx = count;
                }
                if (idx as usize) < list.len() {
                    *target = Some(list[idx as usize]);
                }
                refresh();
            }
        }
        set_target(*target);
        if target.is_some() {
            start(actor, 0);
        }
        if actor_done(actor) {
            *target = None;
            refresh();
        }
    }
    if (actor_active && actor_kind == 9) || (target.is_none() && list.is_empty()) {
        reset(1);
        list.clear();
    }
    update(actor, 0, 2, 1, 0, 1);
}

/// VA 00763550: 家具の使用。完了なら待機開始して戻る。検出・家具選択・使用・
/// 完了処理を条件順に行い、最後に待機開始とフラグ後処理を行う。
#[allow(clippy::too_many_arguments)]
pub fn use_furniture(
    furniture: &mut Option<usize>,
    secondary: &mut Vec<usize>,
    actor: usize,
    elapsed: i32,
    is_character: bool,
    actor_state: i32,
    inventory: Option<(usize, Option<usize>)>, // (オブジェクト, 先頭要素)
    mut is_complete: impl FnMut() -> bool,
    mut start_idle: impl FnMut(usize, i32, i32, bool, bool, bool),
    mut detect: impl FnMut(usize, bool, i32),
    mut refresh: impl FnMut(),
    mut furniture_check: impl FnMut(usize) -> bool,
    mut rand: impl FnMut() -> i32,
    mut set_target: impl FnMut(Option<usize>),
    mut use_it: impl FnMut(usize, bool),
    mut actor_done: impl FnMut(usize) -> bool,
    mut process_furniture: impl FnMut(usize),
    mut inventory_call: impl FnMut(usize, Option<usize>, bool),
    mut set_complete: impl FnMut(bool),
    mut actor_flags: impl FnMut(usize) -> u32,
    mut actor_call_a: impl FnMut(usize),
    mut actor_call_b: impl FnMut(usize, i32),
) {
    let _package = ();
    if is_complete() {
        start_idle(actor, 0, 2, true, false, true);
        return;
    }
    if is_character && actor_state == 0 && furniture.is_none() && secondary.is_empty() {
        detect(actor, true, elapsed);
    }
    if is_character && actor_state != 4 {
        if furniture.is_none() && !secondary.is_empty() {
            *furniture = Some(secondary[0]);
            refresh();
            let f = furniture.unwrap();
            if furniture_check(f) {
                secondary.retain(|&x| x != f);
            } else {
                let index = secondary.len() as i32;
                let mut count = rand() % index;
                if count >= index {
                    count = index;
                }
                if (count as usize) < secondary.len() {
                    *furniture = Some(secondary[count as usize]);
                }
                refresh();
                let f2 = furniture.unwrap();
                secondary.retain(|&x| x != f2);
            }
        }
        set_target(*furniture);
        if furniture.is_some() {
            use_it(actor, false);
        }
        if actor_done(actor) {
            process_furniture(actor);
        }
    }
    if (is_character && actor_state == 4) || (furniture.is_none() && secondary.is_empty()) {
        if let Some((obj, item)) = inventory {
            inventory_call(obj, item, true);
        }
        set_complete(true);
        secondary.clear();
    }
    start_idle(actor, 0, 2, true, false, true);
    if (actor_flags(actor) & 0x400) != 0 {
        actor_call_a(actor);
        actor_call_b(actor, 0x400);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixup_removes_unresolved() {
        let mut items = vec![Some(1), Some(2), Some(3)];
        fixup_ref_list(&mut items, |v| if v == 2 { None } else { Some(v + 10) });
        assert_eq!(items, vec![Some(11), Some(13)]);
    }

    #[test]
    fn schedule_result_zero_without_ref() {
        let mut state = ScheduleState::default();
        let mut a = Vec::new();
        let mut b = Vec::new();
        let r = get_schedule_result(&mut state, 1, 1, [0.0; 3], None, false, &mut a, &mut b,
            |_| None, |_| None, |_| 0, |_| 0, |_| 0, |_| false, |_| 0, |_| 0,
            |_, _| None, |_, _, _, _, _, _| {}, 5.0);
        assert_eq!(r, 0);
    }
}
