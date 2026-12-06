//! バッチ4: 保存リスト、階層フラグ伝播、リスト破棄、コピー構築など。

/// VA 0076a960: リストと配列を保存ストリームへ書き出す。
/// 先に件数の仮値 (2 バイト) を書き、リスト要素（先頭ノード自身から、要素が無いノードで終了）と
/// 配列要素（大域件数分、要素が無くても件数は増える）を (種別 1 バイト, 値 4 バイト) で書き、
/// 最後に保存しておいた位置へ件数を埋め戻す。
pub fn save_keyed_list(
    list_items: &[Option<(i8, f32)>],
    array_items: Option<&[Option<(i8, f32)>]>,
    array_global_count: i32,
    mut write: impl FnMut(&[u8]),
    mut patch_count: impl FnMut(i16),
) {
    let mut count: i32 = 0;
    write(&0i16.to_le_bytes());
    for item in list_items {
        match item {
            None => break,
            Some((ty, value)) => {
                write(&[*ty as u8]);
                write(&value.to_le_bytes());
            }
        }
        count += 1;
    }
    let total = if array_items.is_some() { array_global_count } else { 0 };
    if total != 0 {
        let entries = array_items.unwrap();
        let mut i = 0;
        while i < total {
            if let Some((ty, value)) = entries[i as usize] {
                write(&[ty as u8]);
                write(&value.to_le_bytes());
            }
            count += 1;
            i += 1;
        }
    }
    patch_count(count as i16);
}

/// VA 0076faf0 の破棄対象状態。
pub struct TeardownState {
    pub a_present: bool,
    pub b_present: bool,
    pub ref_present: bool,
    pub global_1: i32,
    pub global_2: i32,
    pub global_3: i32,
    pub block: [u8; 0x60],
}

/// VA 0076faf0: フラグ群があり第 2・第 3 フラグが無く x が 0 なら何もしない。
/// 呼び出し (x, y) を行い、x が非 0 なら戻る。そうでなければ 2 オブジェクトを破棄し、
/// 参照を解放し、大域 3 値を 0 にし、ブロックを 0 で埋め、管理者へ (大域値, 1, 1) を渡す。
/// 参照解放はカウンタを減らし 0 になれば自己破棄する（シーム側の契約）。
pub fn teardown_when_idle(
    state: &mut TeardownState,
    flags: Option<(bool, bool)>,
    x: i32,
    y: i32,
    manager_value: i32,
    mut call: impl FnMut(i32, i32),
    mut delete_a: impl FnMut(),
    mut delete_b: impl FnMut(),
    mut release_ref: impl FnMut(),
    mut manager_call: impl FnMut(i32, i32, i32),
) {
    if let Some((b1, b2)) = flags {
        if !b1 && !b2 && x == 0 {
            return;
        }
    }
    call(x, y);
    if x != 0 {
        return;
    }
    delete_a();
    state.a_present = false;
    delete_b();
    state.b_present = false;
    if state.ref_present {
        release_ref();
        state.ref_present = false;
    }
    state.global_1 = 0;
    state.global_2 = 0;
    state.global_3 = 0;
    state.block = [0; 0x60];
    manager_call(manager_value, 1, 1);
}

/// VA 0076f380: ノードの種別が 0・4・2・3 のいずれかなら、親を辿りながら
/// 各ノードの保持者の対象へ 0x200000 フラグを立てる。
/// 親も保持者も無いノード、または親が無いノード（保持者処理の後）で止まる。
/// 種別取得は条件の各項で短絡評価される。
pub fn mark_ancestor_targets(
    nodes: &[(Option<usize>, Option<usize>)],
    start: usize,
    target_flags: &mut [u32],
    mut get_type: impl FnMut() -> i32,
) {
    if get_type() == 0 || get_type() == 4 || get_type() == 2 || get_type() == 3 {
        let mut p = start;
        loop {
            let (parent, holder) = nodes[p];
            if parent.is_none() && holder.is_none() {
                break;
            }
            if let Some(h) = holder {
                target_flags[h] |= 0x0020_0000;
            }
            if parent.is_none() {
                break;
            }
            p = parent.unwrap();
        }
    }
}

/// VA 00775cf0: エントリ一覧を走査して対象エントリの有無と同所有者の有無を調べ、
/// 所有者のリストが空でなく未登録なら一覧の先頭へ加え、
/// エントリの所有者が現在のものと一致すれば通知する。
/// 同所有者フラグは原典でも計算のみで使われない（計算順序の保存のため残す）。
pub fn register_entry_if_new(
    entries: &mut Vec<usize>,
    entry: usize,
    entry_owner: usize,
    current_owner: usize,
    owner_list_empty: bool,
    owner_list_present: bool,
    mut owner_of: impl FnMut(usize) -> usize,
    mut notify_current: impl FnMut(usize),
) {
    let mut same_owner = false;
    let mut found = false;
    for &item in entries.iter() {
        if entry == item {
            found = true;
            break;
        }
        if !same_owner && owner_of(item) == entry_owner {
            same_owner = true;
        }
    }
    let _ = same_owner;
    if owner_list_present && !owner_list_empty && !found {
        entries.insert(0, entry);
    }
    if entry_owner == current_owner {
        notify_current(entry);
    }
}

/// VA 0077a1b0: リストを破棄する。各要素を順に解放し、次ノードがある間は
/// 次ノードを片付けて解放し、その要素を先頭へずらす。最後に先頭ノードを片付けて解放する。
pub fn destroy_item_list(
    chain: &mut Vec<(usize, usize)>, // (ノード, 要素) 先頭から
    list_present: bool,
    mut free_item: impl FnMut(usize),
    mut clear_node: impl FnMut(usize),
    mut free_node: impl FnMut(usize),
) {
    if !list_present {
        return;
    }
    while !chain.is_empty() && chain[0].1 != 0 {
        let item = chain[0].1;
        free_item(item);
        if chain.len() > 1 {
            let (next_node, next_item) = chain.remove(1);
            chain[0].1 = next_item;
            clear_node(next_node);
            free_node(next_node);
        } else {
            chain[0].1 = 0;
        }
    }
    if !chain.is_empty() {
        let head = chain[0].0;
        clear_node(head);
        free_node(head);
        chain.clear();
    }
}

/// VA 0076b280 のコピー先状態（0076b030 と同じ形）。
pub use crate::wv_b12_batch3::StreamLoadState as ListCopyState;

/// VA 0076b280: 自身を片付けてから元リストを複写する。元が無ければ戻る。
/// 内部があれば複写し、各要素を複製して種別で振り分ける（0076b030 と同じ振り分け）。
/// 要素が無いノードに当たったら即座に戻る。
pub fn copy_keyed_list(
    state: &mut ListCopyState,
    source: Option<&[Option<(i8, f32)>]>,
    source_has_inner: bool,
    mut clear_self: impl FnMut(),
    mut copy_inner: impl FnMut(),
    mut lookup_info_flags: impl FnMut(i8) -> Option<u32>,
    mut add_typed: impl FnMut(i8, (i8, f32)),
) {
    clear_self();
    let src = match source {
        None => return,
        Some(s) => s,
    };
    if source_has_inner {
        copy_inner();
    }
    for item in src {
        let entry = match item {
            None => return,
            Some(e) => *e,
        };
        let k = entry.0;
        let info = lookup_info_flags(k);
        if matches!(info, Some(flags) if flags & 1 != 0) {
            add_typed(k, entry);
        } else {
            if let Some(old) = state.current_item.take() {
                state.pushed_front.insert(0, old);
            }
            state.current_item = Some(entry);
        }
    }
}

/// VA 00772570 の所有者状態。
#[derive(Default)]
pub struct TargetOwnerState {
    pub field_pending: i32,
    pub target: Option<usize>,
    pub handle_active: bool,
    pub field_after: i32,
}

/// VA 00772570: 前処理の後、引数配列の第 4 値で対象を解決する。
/// 対象があれば初期化して解放し後処理を行う。無ければ保留フィールドを処理し、
/// 現在対象があればフラグを立てて外し、ハンドルが有効なら初期化する。
#[allow(clippy::too_many_arguments)]
pub fn replace_target_from_params(
    state: &mut TargetOwnerState,
    params: &[i32],
    mut pre_process: impl FnMut(&[i32]),
    mut resolve: impl FnMut(&[i32], i32) -> Option<usize>,
    mut init_target: impl FnMut(usize),
    mut free_target: impl FnMut(usize),
    mut post_process: impl FnMut(&[i32]),
    mut clear_target_slot: impl FnMut(),
    mut set_target_flag: impl FnMut(usize, bool),
    mut handle_is_active: impl FnMut() -> bool,
    mut reset_handle: impl FnMut(),
) {
    pre_process(params);
    let key = params[3];
    let resolved = resolve(params, key);
    match resolved {
        Some(t) => {
            init_target(t);
            free_target(t);
            post_process(params);
        }
        None => {
            if state.field_pending != 0 {
                clear_target_slot();
            }
            state.field_pending = 0;
            if let Some(target) = state.target.take() {
                set_target_flag(target, true);
                if handle_is_active() {
                    reset_handle();
                    state.handle_active = false;
                    state.field_after = 0;
                }
            }
        }
    }
}

/// VA 00775750 の更新状態。
#[derive(Default)]
pub struct IdleUpdateState {
    pub flag_main: bool,
    pub flag_secondary: bool,
    pub global_flag: i32,
}

/// VA 00775750: 主フラグが立っている場合の保留解除処理。
/// 検査で非 0、大域モード 4、のいずれかで戻る。大域文字が 0 で自己検査を通れば
/// サブ呼び出し（2 回評価）を辿って文脈検査を行い、非 0 なら戻る。
/// その後主フラグを落とし、大域フラグを 1 にし、副フラグがあれば適用 (0) を呼び、
/// 副フラグを落とす。
#[allow(clippy::too_many_arguments)]
pub fn release_idle_flag(
    state: &mut IdleUpdateState,
    global_mode: i32,
    global_char: u8,
    mut check_blocking: impl FnMut() -> i32,
    mut self_check: impl FnMut() -> bool,
    mut call_sub: impl FnMut() -> Option<usize>,
    mut context_check: impl FnMut(usize) -> i32,
    mut apply: impl FnMut(i32),
) {
    if state.flag_main {
        if check_blocking() != 0 {
            return;
        }
        if global_mode == 4 {
            return;
        }
        if global_char == 0 {
            if self_check() {
                if let Some(first) = call_sub() {
                    let again = call_sub().unwrap_or(first);
                    if context_check(again) != 0 {
                        return;
                    }
                }
            }
        }
        state.flag_main = false;
        if state.flag_secondary {
            state.global_flag = 1;
            apply(0);
        } else {
            state.global_flag = 1;
        }
        state.flag_secondary = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn save_list_counts() {
        let out = RefCell::new(Vec::new());
        let patched = RefCell::new(0i16);
        save_keyed_list(
            &[Some((1i8, 2.0f32)), Some((3, 4.0))],
            Some(&[None, Some((5i8, 6.0f32))]),
            2,
            |b| out.borrow_mut().extend_from_slice(b),
            |c| *patched.borrow_mut() = c,
        );
        assert_eq!(*patched.borrow(), 4);
        assert_eq!(out.borrow().len(), 2 + 5 + 5 + 5);
    }

    #[test]
    fn teardown_guard() {
        let mut st = TeardownState { a_present: true, b_present: true, ref_present: true, global_1: 1, global_2: 2, global_3: 3, block: [9; 0x60] };
        let calls = RefCell::new(0);
        teardown_when_idle(&mut st, Some((false, false)), 0, 0, 7, |_, _| *calls.borrow_mut() += 1, || {}, || {}, || {}, |_, _, _| {});
        assert_eq!(*calls.borrow(), 0);
        assert!(st.a_present);
        teardown_when_idle(&mut st, Some((false, false)), 3, 0, 7, |_, _| *calls.borrow_mut() += 1, || {}, || {}, || {}, |_, _, _| {});
        assert_eq!(*calls.borrow(), 1);
        assert!(st.a_present);
    }

    #[test]
    fn ancestor_marking() {
        let nodes = [(Some(1), Some(0)), (None, Some(1))];
        let mut flags = [0u32, 0];
        let mut calls = 0;
        mark_ancestor_targets(&nodes, 0, &mut flags, || {
            calls += 1;
            2
        });
        assert_eq!(flags, [0x200000, 0x200000]);
        assert_eq!(calls, 3); // 0? no, 4? no, 2? yes -> 3 calls
    }

    #[test]
    fn destroy_list_order() {
        let mut chain = vec![(10usize, 100usize), (11, 101), (12, 102)];
        let log = RefCell::new(Vec::new());
        destroy_item_list(&mut chain, true,
            |i| log.borrow_mut().push(('i', i)),
            |n| log.borrow_mut().push(('c', n)),
            |n| log.borrow_mut().push(('f', n)));
        assert_eq!(*log.borrow(), vec![
            ('i', 100), ('c', 11), ('f', 11),
            ('i', 101), ('c', 12), ('f', 12),
            ('i', 102), ('c', 10), ('f', 10),
        ]);
        assert!(chain.is_empty());
    }

    #[test]
    fn register_entry() {
        let mut entries = vec![5usize, 6];
        let notified = RefCell::new(Vec::new());
        register_entry_if_new(&mut entries, 7, 42, 42, false, true, |_| 1, |e| notified.borrow_mut().push(e));
        assert_eq!(entries, vec![7, 5, 6]);
        assert_eq!(*notified.borrow(), vec![7]);
        register_entry_if_new(&mut entries, 7, 42, 1, false, true, |_| 1, |_| {});
        assert_eq!(entries, vec![7, 5, 6]);
    }

    #[test]
    fn idle_release() {
        let mut st = IdleUpdateState { flag_main: true, flag_secondary: true, global_flag: 0 };
        let applied = RefCell::new(Vec::new());
        release_idle_flag(&mut st, 0, 1, || 0, || false, || None, |_| 0, |v| applied.borrow_mut().push(v));
        assert!(!st.flag_main && !st.flag_secondary);
        assert_eq!(st.global_flag, 1);
        assert_eq!(*applied.borrow(), vec![0]);
        let mut st2 = IdleUpdateState { flag_main: true, flag_secondary: false, global_flag: 0 };
        release_idle_flag(&mut st2, 4, 1, || 0, || false, || None, |_| 0, |_| {});
        assert!(st2.flag_main);
    }
}
