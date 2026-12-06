//! バッチ7: 再帰的な切り離し、フレーム更新、アニメーション再生、統計計算など。

/// VA 0076ffd0 の子ツリー。
pub struct DetachChild {
    /// ノード列: (ノード, フォーム鎖) フォーム鎖は先頭からのトークン列。
    pub nodes: Vec<(usize, Vec<usize>)>,
    /// 参照オブジェクト: (参照カウント, 自身判定値)
    pub reference: Option<(i32, usize)>,
    /// 要素列: (フラグ, 子ツリー)
    pub items: Vec<Option<(u32, Option<DetachChild>)>>,
    pub self_token: usize,
}

/// VA 0076ffd0: 子ツリーの切り離し（再帰）。
/// 各ノードについてフォーム鎖に目印が無ければ親へ付け直し、参照があれば数え減らして
/// 0 で破棄し参照を外す。再読みした参照が残っていれば条件付きで通知する。
/// その後、各要素の第 0 ビットを落として子ツリーへ再帰する。
pub fn detach_child_tree(
    child: &mut DetachChild,
    sentinel_form: usize,
    attach: &mut dyn FnMut(usize),
    destroy_ref: &mut dyn FnMut(),
    visit_ref: &mut dyn FnMut(usize),
) {
    let node_tokens: Vec<usize> = child.nodes.iter().map(|(t, _)| *t).collect();
    for (idx, token) in node_tokens.iter().enumerate() {
        let forms = child.nodes[idx].1.clone();
        let mut found = false;
        for f in forms.iter() {
            if *f == sentinel_form {
                found = true;
                break;
            }
        }
        if !found {
            attach(*token);
        }
    }
    if let Some((count, _)) = child.reference {
        let new_count = count - 1;
        if new_count == 0 {
            destroy_ref();
        }
        child.reference = None;
        let _ = new_count;
    }
    // 再読み: 直前に外したので通常は無し。残っていて自身と異なれば通知する。
    if let Some((_, owner)) = child.reference {
        if owner != child.self_token {
            visit_ref(child.self_token);
        }
    }
    let mut i = 0;
    while i < child.items.len() {
        if let Some((flags, sub)) = &mut child.items[i] {
            *flags &= 0xffff_fffe;
            if let Some(sub_child) = sub {
                detach_child_tree(sub_child, sentinel_form, attach, destroy_ref, visit_ref);
            }
        }
        i += 1;
    }
}

/// VA 0076c8f0 の所有者状態。
#[derive(Default)]
pub struct FrameUpdateState {
    pub count: i32,
    pub flag_finish: u8,
    pub flag_alt: u8,
}

/// VA 0076c8f0: フレーム更新。定数を時計値で割った比率へ管理値を加えて戻し、
/// 大域フラグがあれば分岐に応じた適用を行い、ホスト適用・仕上げ・再初期化の後に
/// カウンタを減らし、尽きたら大域フラグを立てて（必要なら）終了処理を行う。
#[allow(clippy::too_many_arguments)]
pub fn frame_rate_update(
    state: &mut FrameUpdateState,
    global_flag: &mut u8,
    ratio_constant: f64,
    apply_constant: f32,
    host_constant: f32,
    global_char: u8,
    mut set_mode: impl FnMut(i32),
    mut clear_sub: impl FnMut(),
    mut clock_value: impl FnMut() -> f32,
    mut clock_set: impl FnMut(f32),
    mut manager_value: impl FnMut() -> f32,
    mut manager_set: impl FnMut(f32),
    mut manager_apply: impl FnMut(u8, f32, i32),
    mut sub_apply: impl FnMut(f32),
    mut player_apply: impl FnMut(f32),
    mut host_apply: impl FnMut(f32),
    mut manager_finish: impl FnMut(),
    mut reset_self: impl FnMut(i32),
    mut finish_self: impl FnMut(),
) {
    set_mode(4);
    clear_sub();
    let r = (ratio_constant / clock_value() as f64) as f32;
    let b = manager_value();
    let s = r + b;
    manager_set(s);
    clock_set(r);
    if *global_flag != 0 {
        if state.flag_alt == 0 {
            if global_char != 0 {
                manager_apply(0, apply_constant, 1);
                manager_apply(1, apply_constant, 1);
                manager_apply(2, apply_constant, 1);
                manager_apply(3, apply_constant, 1);
            }
        } else {
            sub_apply(r);
        }
        player_apply(r);
    }
    host_apply(host_constant);
    manager_finish();
    reset_self(1);
    state.count -= 1;
    if state.count <= 0 {
        if state.flag_finish != 0 {
            *global_flag = 1;
            finish_self();
        } else {
            *global_flag = 1;
        }
        state.flag_finish = 0;
    }
}

/// VA 0076cd60: アニメーション再生。識別子の最上位ビットを落とし、グループを求める。
/// グループ 0xff なら戻る。再生中なら戻る。保持していればそれを、分割可能なら -3 したものを、
/// それ以外は選択した識別子を（グループ整合の確認のうえで）再生する。
#[allow(clippy::too_many_arguments)]
pub fn play_animation(
    raw_id: u32,
    arg: i32,
    group_table: &[(bool, i32)],
    mut group_of: impl FnMut(u32) -> i32,
    mut is_playing_entry: impl FnMut(i32, u32) -> bool,
    mut anim_id_for_kind: impl FnMut(i32) -> i32,
    mut proc_has: impl FnMut(u32) -> bool,
    mut proc_play: impl FnMut(u32, i32, i32, i32),
    mut can_split: impl FnMut(u32) -> bool,
    mut pick_id: impl FnMut(i32, i32, bool) -> u32,
    mut proc_busy: impl FnMut() -> i32,
    mut group_fallback_ok: impl FnMut(i32) -> bool,
) {
    let mut id = raw_id;
    if raw_id & 0x8000 != 0 {
        id &= 0x7fff;
    }
    let group = group_of(id);
    if group == 0xff {
        return;
    }
    // 再生中判定（グループ表のフラグが前提）
    let (flag, kind) = group_table[group as usize];
    let playing = if flag {
        let mut k = kind;
        match k {
            0x14 => k = 1,
            0x15 => k = 4,
            _ => {}
        }
        let a = anim_id_for_kind(k);
        is_playing_entry(a, id)
    } else {
        false
    };
    if playing {
        return;
    }
    if proc_has(id) {
        proc_play(id, arg, -1, -1);
        return;
    }
    if can_split(id) {
        let id2 = id.wrapping_sub(3);
        if proc_has(id2) {
            proc_play(id2, arg, -1, -1);
            return;
        }
    }
    let nid = pick_id(group, 0, proc_busy() == 0);
    if group_of(nid) != group {
        if !group_fallback_ok(group) {
            return;
        }
        if group_of(nid) != group - 3 {
            return;
        }
    }
    proc_play(nid, arg, -1, -1);
}

/// VA 00774af0: 保持者からノードと制御を取得して対象へ変換し、検査を通れば返す。
/// 保持者が無ければ無し。変換結果が無いか検査に落ちれば無しを返す。
pub fn validated_current_object(
    mut get_holder: impl FnMut() -> Option<usize>,
    mut holder_node: impl FnMut(usize) -> Option<usize>,
    mut node_control: impl FnMut(usize) -> Option<usize>,
    mut control_get: impl FnMut(usize, i32) -> usize,
    mut convert: impl FnMut(usize) -> Option<usize>,
    mut check: impl FnMut(usize) -> bool,
) -> Option<usize> {
    let mut result: Option<usize> = None;
    if let Some(h) = get_holder() {
        let node = holder_node(h);
        let obj = match node {
            Some(n) => match node_control(n) {
                Some(c) => control_get(c, 0),
                None => 0,
            },
            None => 0,
        };
        result = convert(obj);
        match result {
            None => return None,
            Some(r) => {
                if !check(r) {
                    return None;
                }
            }
        }
    }
    result
}

/// VA 0076e270: 統計値の合算。所有者が有効なら、第 1・第 2 配列と
/// （索引 16 だけは専用値、それ以外は第 3 配列）を表引き結果へ順に加える。
pub fn compute_stat_total(
    owner_active: bool,
    index: usize,
    first: &[f32],
    second: &[f32],
    third: &[f32],
    special: f32,
    mut table_get: impl FnMut(i32) -> i32,
) -> i32 {
    if owner_active {
        let a = first[index];
        let b = second[index];
        let c = if index != 16 { third[index] } else { special };
        let mut result = table_get(index as i32);
        result += c as i32;
        result += b as i32;
        result += a as i32;
        return result;
    }
    0
}

/// VA 00775640 のモード状態。
#[derive(Default)]
pub struct ModeSetState {
    pub flag_main: bool,
    pub flag_secondary: bool,
    pub mode: u8,
}

/// VA 00775640: モード設定。大域リセットの後、主フラグを立てる。
/// 引数が偽で自己検査を通れば初期化呼び出しを行い、共通呼び出しを挟む。
/// 引数が真ならノードフラグが立っていれば false、引数が偽でモードが 0 なら
/// ノードフラグを立てて false。どちらでもなければ副フラグを立てて最終処理へ進む。
pub fn set_display_mode(
    state: &mut ModeSetState,
    flag: bool,
    node_flags: &mut u32,
    mut reset_globals: impl FnMut(),
    mut self_check: impl FnMut() -> bool,
    mut init_call: impl FnMut(i32, i32, i32),
    mut common_call: impl FnMut(i32),
    mut final_apply: impl FnMut(bool) -> bool,
) -> bool {
    reset_globals();
    state.flag_main = true;
    if !flag && self_check() {
        init_call(0, 0, 0);
    }
    common_call(0);
    if flag {
        if *node_flags & 1 != 0 {
            return false;
        }
    } else if state.mode == 0 {
        if *node_flags & 1 == 0 {
            *node_flags |= 1;
        }
        return false;
    }
    state.flag_secondary = true;
    final_apply(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn detach_recursion() {
        let attached = RefCell::new(Vec::new());
        let mut child = DetachChild {
            nodes: vec![(1, vec![10, 99]), (2, vec![11])],
            reference: Some((1, 5)),
            items: vec![Some((3, Some(DetachChild { nodes: vec![], reference: None, items: vec![], self_token: 6 }))), None],
            self_token: 5,
        };
        let mut attach = |t: usize| attached.borrow_mut().push(t);
        let mut destroy = || attached.borrow_mut().push(999);
        let mut visit = |_| {};
        detach_child_tree(&mut child, 99, &mut attach, &mut destroy, &mut visit);
        // ノード1は目印あり -> 付け直し無し。ノード2は無し -> attach。参照は 0 で破棄。
        assert_eq!(*attached.borrow(), vec![2, 999]);
        assert_eq!(child.items[0].as_ref().unwrap().0, 2);
    }

    #[test]
    fn stat_total() {
        let first = [1.9f32; 20];
        let second = [2.5f32; 20];
        let third = [3.5f32; 20];
        let v = compute_stat_total(true, 3, &first, &second, &third, 100.0, |_| 10);
        assert_eq!(v, 10 + 3 + 2 + 1);
        let v16 = compute_stat_total(true, 16, &first, &second, &third, 100.0, |_| 0);
        assert_eq!(v16, 100 + 2 + 1);
        assert_eq!(compute_stat_total(false, 3, &first, &second, &third, 0.0, |_| 10), 0);
    }

    #[test]
    fn mode_set_paths() {
        let mut st = ModeSetState::default();
        let mut nf = 0u32;
        let r = set_display_mode(&mut st, false, &mut nf, || {}, || false, |_, _, _| {}, |_| {}, |_| true);
        assert!(!r);
        assert_eq!(nf, 1);
        let mut st2 = ModeSetState { mode: 1, ..Default::default() };
        let mut nf2 = 0u32;
        let r2 = set_display_mode(&mut st2, false, &mut nf2, || {}, || false, |_, _, _| {}, |_| {}, |_| true);
        assert!(r2);
        assert!(st2.flag_secondary);
    }

    #[test]
    fn validated_object() {
        let ok = validated_current_object(|| Some(1), |_| Some(2), |_| Some(3), |_, _| 4, |_| Some(5), |_| true);
        assert_eq!(ok, Some(5));
        let ng = validated_current_object(|| Some(1), |_| Some(2), |_| Some(3), |_, _| 4, |_| Some(5), |_| false);
        assert_eq!(ng, None);
        let none = validated_current_object(|| None, |_| None, |_| None, |_, _| 0, |_| None, |_| true);
        assert_eq!(none, None);
    }
}
