//! バッチ6: 値調整、遅延生成、対象別値設定、通知など。

/// VA 0076ae70: キーで要素を探して値を加算調整する。
/// 要素が無ければ、値が 0 で自身フラグも無い場合は戻り、そうでなければ新規要素 (8 バイト)
/// を用意して追加する（確保失敗時はバリアを挟んで空要素を追加）。
/// 要素があれば値を加算し、モード 0 は正を、モード 1 は負を 0 に丸め、書き戻し、
/// 結果が 0 で自身フラグが無ければ除去する。
pub fn adjust_keyed_value(
    self_flag: u8,
    key: i32,
    value_in: f32,
    mode: i32,
    mut find: impl FnMut(i32) -> Option<usize>,
    mut node_value: impl FnMut(usize) -> f32,
    mut set_node_value: impl FnMut(usize, f32),
    mut allocate: impl FnMut(u32) -> Option<usize>,
    mut init_node: impl FnMut(usize, i8, f32),
    mut barrier: impl FnMut(),
    mut add_node: impl FnMut(usize),
    mut remove_node: impl FnMut(usize),
) {
    let node = find(key);
    match node {
        None => {
            if value_in == 0.0 && self_flag == 0 {
                return;
            }
            match allocate(8) {
                Some(fresh) => {
                    init_node(fresh, key as i8, value_in);
                    add_node(fresh);
                }
                None => {
                    barrier();
                    add_node(0);
                }
            }
        }
        Some(n) => {
            let mut value = value_in + node_value(n);
            match mode {
                0 => {
                    if value > 0.0 {
                        value = 0.0;
                    }
                }
                1 => {
                    if value < 0.0 {
                        value = 0.0;
                    }
                }
                _ => {}
            }
            set_node_value(n, value);
            if value == 0.0 && self_flag == 0 {
                remove_node(n);
            }
        }
    }
}

/// VA 0076d080 のヘルパー状態。
#[derive(Default)]
pub struct LazyHelperState {
    pub present: bool,
    pub vec: (i32, i32, i32),
    pub field: usize,
}

/// VA 0076d080: ヘルパーが無ければ生成して大域親で初期化し、ベクトルへ (a, b, c) を書き、
/// 引数種別が 0x39 ならそのものを、0x41 なら取得した識別子（非 0 のとき）をフィールドへ入れ、
/// 最後にヘルパーを対象へ適用する（モード 0）。
pub fn update_lazy_helper(
    state: &mut LazyHelperState,
    a: i32,
    b: i32,
    c: i32,
    arg: (u8, usize, i32), // (種別, 引数トークン, 取得識別子)
    global_parent: i32,
    out_token: usize,
    mut create: impl FnMut(),
    mut init_with_parent: impl FnMut(i32),
    mut get_id: impl FnMut(usize) -> i32,
    mut apply: impl FnMut(usize, i32),
) {
    if !state.present {
        create();
        state.present = true;
        init_with_parent(global_parent);
    }
    state.vec = (a, b, c);
    let (ty, token, _) = arg;
    if ty == 0x39 {
        state.field = token;
    } else if ty == 0x41 {
        let id = get_id(token);
        if id != 0 {
            state.field = id as usize;
        }
    }
    apply(out_token, 0);
}

/// VA 007791a0: 対象ごとのバイト値を設定する。
/// 既存なら値が違うときだけ (自身, 旧値, 新値) を通知して書き換え、共通処理を呼ぶ。
/// 無ければ要素を作って先頭へ入れ、(自身, 0, 新値) を通知して共通処理を呼ぶ。
pub fn set_target_byte(
    entries: &mut Vec<(usize, u8)>,
    target_present: bool,
    target: usize,
    value: u8,
    self_token: usize,
    mut allocate_entry: impl FnMut() -> usize,
    mut notify: impl FnMut(usize, u32, u8),
    mut common_tick: impl FnMut(),
) {
    if !target_present {
        return;
    }
    for e in entries.iter_mut() {
        if e.0 == target {
            let old = e.1;
            if old != value {
                notify(self_token, old as u32, value);
                e.1 = value;
                common_tick();
            }
            return;
        }
    }
    let entry_token = allocate_entry();
    let new_entry = (target, value);
    if !entries.iter().any(|e| e.0 == entry_token && entry_token == target) {
        entries.insert(0, new_entry);
    }
    notify(self_token, 0, value);
    common_tick();
}

/// VA 00769a50 のプロセス状態。
#[derive(Default)]
pub struct ProcessState {
    pub present: bool,
    pub level: i32,
}

/// VA 00769a50 の所有者状態。
#[derive(Default)]
pub struct MobileProcessState {
    pub ref_first: usize,
    pub ref_second: usize,
    pub process: ProcessState,
    pub flags: u32,
}

/// VA 00769a50: プロセスレベルの設定。
/// 基底処理の後、2 つの参照を再引き当てし、プロセスがあればレベルを設定する。
/// ノード取得ができ未処理状態でなければ格下げを行い、プロセスが無くフラグ条件を満たせば
/// プロセスを生成してレベル由来の値を設定する。最後にノードがあれば条件に応じて適用する。
#[allow(clippy::too_many_arguments)]
pub fn set_process_level(
    state: &mut MobileProcessState,
    a: i32,
    mut base_process: impl FnMut(i32),
    mut resolve_ref: impl FnMut(usize) -> usize,
    mut resolve_ref_second: impl FnMut(usize) -> usize,
    mut process_set_level: impl FnMut(i32),
    mut process_check: impl FnMut() -> i32,
    mut has_something: impl FnMut() -> bool,
    mut is_done: impl FnMut() -> bool,
    mut downgrade: impl FnMut(),
    mut create_process: impl FnMut(),
    mut compute_level: impl FnMut() -> i32,
    mut set_computed: impl FnMut(i32),
    mut get_node: impl FnMut() -> Option<usize>,
    mut apply_node: impl FnMut(i32, i32),
) {
    base_process(a);
    state.ref_first = if state.ref_first != 0 { resolve_ref(state.ref_first) } else { 0 };
    state.ref_second = if state.ref_second != 0 { resolve_ref_second(state.ref_second) } else { 0 };
    if state.process.present {
        process_set_level(a);
        state.process.level = a;
    }
    if has_something() && !is_done() {
        if !state.process.present || process_check() == 0 {
            downgrade();
        }
    }
    if !state.process.present && state.flags & 0x820 == 0 {
        create_process();
        state.process.present = true;
        let lv = compute_level();
        set_computed(lv);
        state.process.level = lv;
    }
    let node = get_node();
    if node.is_some() {
        if !state.process.present || state.process.level == 3 || state.process.level == 2 {
            apply_node(0, 1);
        }
    }
}

/// VA 00772620 の文字列群（大域文字列データのシーム）。
pub struct PoisonStrings {
    pub no_weapon: String,
    pub common_arg: String,
    pub blocked: String,
    pub format_prefix: String,
    pub choice_yes: String,
    pub choice_no: String,
}

/// VA 00772620: 毒付与の通知。対象が無ければ戻る。
/// 参照から武器が得られなければ第 1 通知、参照検査が立てば第 2 書式の通知、
/// そうでなければ保留へ対象を入れ、書式化した文面で選択肢付き通知を行う。
/// 通知引数は (文面, 0, 0, コールバック有無はシーム側, 件数, 0x17, 追加文字列...) を保つ。
pub fn notify_poison(
    poison_present: bool,
    poison_token: usize,
    pending: &mut usize,
    strings: &PoisonStrings,
    mut get_ref: impl FnMut() -> Option<usize>,
    mut cast_weapon: impl FnMut(usize) -> Option<(usize, String)>,
    mut ref_blocked: impl FnMut(usize) -> bool,
    mut notify: impl FnMut(String, i32, i32, &[String]),
) {
    if !poison_present {
        return;
    }
    let reference = get_ref();
    let weapon = match reference {
        Some(r) => cast_weapon(r),
        None => None,
    };
    match (reference, weapon) {
        (_, None) => {
            notify(strings.no_weapon.clone(), 1, 0x17, &[strings.common_arg.clone()]);
        }
        (Some(r), Some((_, name))) => {
            if ref_blocked(r) {
                notify(strings.blocked.clone(), 1, 0x17, &[strings.common_arg.clone()]);
            } else {
                *pending = poison_token;
                let text = format!("{}{}?", strings.format_prefix, name);
                notify(text, 2, 0x17, &[strings.choice_yes.clone(), strings.choice_no.clone()]);
            }
        }
        (None, Some(_)) => unreachable!(),
    }
}

/// VA 007617f0: リスト全要素の破棄。各要素について参照があれば通知と参照解放を行い、
/// 要素を解放し、次ノードを先頭へずらして片付ける。最後に先頭ノードを片付けて解放する。
pub fn destroy_ref_list(
    chain: &mut Vec<(usize, Option<(usize, Option<usize>)>)>, // (ノード, 要素(要素, 参照))
    list_present: bool,
    mut notify_ref: impl FnMut(usize, i32),
    mut release_ref: impl FnMut(usize) -> bool,
    mut delete_ref: impl FnMut(usize),
    mut free_item: impl FnMut(usize),
    mut clear_node: impl FnMut(usize),
    mut free_node: impl FnMut(usize),
) {
    if !list_present {
        return;
    }
    while !chain.is_empty() && chain[0].1.is_some() {
        let (item_token, reference) = chain[0].1.unwrap();
        if let Some(r) = reference {
            notify_ref(r, 0);
        }
        if let Some(r) = reference {
            if release_ref(r) {
                delete_ref(r);
            }
        }
        free_item(item_token);
        if chain.len() > 1 {
            let (next_node, next_item) = chain.remove(1);
            chain[0].1 = next_item;
            clear_node(next_node);
            free_node(next_node);
        } else {
            chain[0].1 = None;
        }
    }
    if !chain.is_empty() {
        let head = chain[0].0;
        clear_node(head);
        free_node(head);
        chain.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn adjust_clamps_by_mode() {
        let val = RefCell::new(5.0f32);
        adjust_keyed_value(1, 3, -10.0, 0,
            |_| Some(9),
            |_| *val.borrow(),
            |_, v| *val.borrow_mut() = v,
            |_| None, |_, _, _| {}, || {}, |_| {}, |_| {});
        assert_eq!(*val.borrow(), -5.0); // mode0 は正だけを丸める
        adjust_keyed_value(1, 3, -10.0, 1,
            |_| Some(9),
            |_| *val.borrow(),
            |_, v| *val.borrow_mut() = v,
            |_| None, |_, _, _| {}, || {}, |_| {}, |_| {});
        assert_eq!(*val.borrow(), 0.0); // -10 + -5 = -15 -> mode1 で 0
    }

    #[test]
    fn adjust_new_node() {
        let log = RefCell::new(Vec::new());
        adjust_keyed_value(0, 3, 2.0, 0,
            |_| None,
            |_| 0.0,
            |_, _| {},
            |_| Some(50),
            |t, k, v| log.borrow_mut().push((t, k, v)),
            || {},
            |t| log.borrow_mut().push((t, 0, 0.0)),
            |_| {});
        assert_eq!(*log.borrow(), vec![(50, 3, 2.0), (50, 0, 0.0)]);
        // value==0 and flag==0 -> nothing
        let log2 = RefCell::new(Vec::new());
        adjust_keyed_value(0, 3, 0.0, 0, |_| None, |_| 0.0, |_, _| {}, |_| Some(1), |_, _, _| {}, || {}, |t| log2.borrow_mut().push(t), |_| {});
        assert!(log2.borrow().is_empty());
    }

    #[test]
    fn set_byte_existing_and_new() {
        let mut entries = vec![(7usize, 1u8)];
        let log = RefCell::new(Vec::new());
        set_target_byte(&mut entries, true, 7, 2, 99, || 500,
            |s, o, n| log.borrow_mut().push((s, o, n)), || log.borrow_mut().push((0, 999, 0)));
        assert_eq!(entries, vec![(7, 2)]);
        set_target_byte(&mut entries, true, 8, 3, 99, || 501,
            |s, o, n| log.borrow_mut().push((s, o, n)), || {});
        assert_eq!(entries, vec![(8, 3), (7, 2)]);
    }

    #[test]
    fn destroy_ref_list_order() {
        let mut chain = vec![(10usize, Some((100usize, Some(200usize)))), (11, Some((101, None)))];
        let log = RefCell::new(Vec::new());
        destroy_ref_list(&mut chain, true,
            |r, f| log.borrow_mut().push(('n', r, f)),
            |_| true,
            |r| log.borrow_mut().push(('d', r, 0)),
            |i| log.borrow_mut().push(('f', i, 0)),
            |n| log.borrow_mut().push(('c', n, 0)),
            |n| log.borrow_mut().push(('x', n, 0)));
        assert_eq!(*log.borrow(), vec![
            ('n', 200, 0), ('d', 200, 0), ('f', 100, 0), ('c', 11, 0), ('x', 11, 0),
            ('f', 101, 0), ('c', 10, 0), ('x', 10, 0),
        ]);
    }
}
