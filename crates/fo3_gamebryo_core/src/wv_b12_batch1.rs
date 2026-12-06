//! バッチ1: 小規模な本体（曲線評価、転送、リスト走査、書式化された書き出し等）。

/// VA 0076b660: 曲線サンプルの評価。
/// time を 0 でクランプした値からスケール済み位置を求め、丸め関数の結果を添字にする。
/// 添字が 99 以上なら末尾サンプルを返す。time が 0 以下でも末尾サンプル。
/// それ以外は隣接サンプル間を (duration - time) / duration で線形補間する。
/// 丸め結果が負になる入力は原典では範囲外読み（未定義動作）であり対象外。
pub struct CurveSamples {
    pub samples: [f32; 100],
    pub time: f32,
    pub duration: f32,
}

pub fn evaluate_curve(
    curve: &CurveSamples,
    scale_factor: f64,
    round: impl Fn(f64) -> f64,
) -> f32 {
    let clamped = curve.time;
    let c = if clamped > 0.0 { clamped } else { 0.0 };
    let scaled = ((curve.duration - c) / curve.duration) as f64 * scale_factor;
    let rounded = round(scaled) as f32;
    let index = rounded as i32;
    if index >= 99 {
        return curve.samples[99];
    }
    if curve.time <= 0.0 {
        curve.samples[99]
    } else {
        let first = curve.samples[index as usize];
        let remaining = curve.duration - curve.time;
        (curve.samples[index as usize + 1] - first) * ((remaining - 0.0) / (curve.duration - 0.0))
            + first
    }
}

/// VA 007650b0: 内部オブジェクトがあればその値を、無ければ -1 を返す。
pub fn inner_value_or_minus_one(inner_value: Option<i32>) -> i32 {
    match inner_value {
        Some(v) => v,
        None => -1,
    }
}

/// VA 00772c70: 引数オブジェクトがあれば、その値と b をサブオブジェクトへ転送する。
pub fn forward_arg_value(arg_value: Option<i32>, b: i32, mut forward: impl FnMut(i32, i32)) {
    if let Some(v) = arg_value {
        forward(v, b);
    }
}

/// VA 0076b480: ソースの値と自身の 2 値を 3 引数関数へ渡し、結果を返す。
pub fn combine_source_and_pair(
    source_value: f32,
    second: f32,
    third: f32,
    combine: impl Fn(f32, f32, f32) -> f32,
) -> f32 {
    let first = source_value;
    combine(first, second, third)
}

/// VA 0076ee30: ペイロードリストの全要素を先頭から順に解放し、リストを片付け、件数を 0 にする。
pub struct PayloadListState {
    /// 先頭ノードから辿れるペイロード（トークン）の並び。先頭ノード自身の分を含む。
    pub payloads_in_chain_order: Vec<usize>,
    pub count: i32,
}

pub fn clear_payload_list(
    state: &mut PayloadListState,
    mut free_payload: impl FnMut(usize),
    mut clear_list: impl FnMut(),
) {
    let mut i = 0;
    while i < state.payloads_in_chain_order.len() {
        let payload = state.payloads_in_chain_order[i];
        free_payload(payload);
        i += 1;
    }
    clear_list();
    state.count = 0;
}

/// VA 007706a0: サブオブジェクトがあればその保持値を、無ければ 0（ヌル）を返す。
pub fn sub_value_or_null(sub_value: Option<usize>) -> usize {
    sub_value.unwrap_or(0)
}

/// VA 00772c00: プレイヤー経由で得たリスト内に sought と一致するデータがあるか探す。
/// データが 0 のノードに当たったらそこで打ち切る。
pub fn chain_contains(chain: Option<&[usize]>, sought: usize) -> bool {
    if let Some(nodes) = chain {
        let mut i = 0;
        while i < nodes.len() {
            let value = nodes[i];
            if value == 0 {
                break;
            }
            if value == sought {
                return true;
            }
            i += 1;
        }
    }
    false
}

/// VA 0076a7f0: 大域件数が非 0 で配列がある場合、各要素（非 0 のもの）を解放し、
/// 最後に配列自体を解放して配列を無しに戻す。
pub struct OwnedArrayState {
    pub items: Vec<usize>,
    pub present: bool,
    /// 配列自体のトークン（最後に解放される対象）。
    pub array_token: usize,
}

pub fn free_owned_array(
    state: &mut OwnedArrayState,
    global_count: i32,
    mut free_item: impl FnMut(usize),
) {
    if global_count != 0 && state.present {
        let mut i = 0;
        while i < global_count {
            if state.items[i as usize] != 0 {
                let item = state.items[i as usize];
                free_item(item);
            }
            i += 1;
        }
        let array_token = state.array_token;
        free_item(array_token);
        state.present = false;
        state.items = Vec::new();
    }
}

/// VA 0076dac0: 大域カウンタが正で、プロセスの結果オブジェクトとその値があれば、
/// 値・上限・自身・1・1 を通知関数へ渡す。結果取得は条件判定と値取得で 2 回呼ばれる。
pub fn notify_process_value(
    global_counter: i32,
    process_present: bool,
    mut result_field: impl FnMut() -> Option<usize>,
    self_token: usize,
    mut notify: impl FnMut(usize, i32, usize, i32, i32),
) {
    if global_counter > 0 {
        if process_present && result_field().is_some() {
            let value = result_field().unwrap_or(0);
            if value != 0 {
                notify(value, 0x7fff_ffff, self_token, 1, 1);
            }
        }
    }
}

/// VA 0076d170: ヘルパーがあれば解放（引数 1）し、ヘルパーを無しに戻し、パスの片付けを行う。
pub struct HelperSlot {
    pub present: bool,
}

pub fn release_helper_and_clear_path(
    slot: &mut HelperSlot,
    mut release: impl FnMut(i32),
    mut clear_path: impl FnMut(),
) {
    if slot.present {
        release(1);
    }
    slot.present = false;
    clear_path();
}

/// VA 0076aaa0 の書き出し対象区分。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrittenPart {
    /// 要素の種別 1 バイト。
    TypeByte(u8),
    /// 要素の値 4 バイト。
    Value(i32),
}

/// VA 0076aaa0: リスト要素と（あれば）テーブル要素を順に書き出し、最後に件数と開始印を締めに渡す。
/// リストは先頭ノード自身から辿る。テーブルは大域件数分だけ走査する。
pub fn write_items_and_table(
    list_items: &[Option<(u8, i32)>],
    table_entries: Option<&[Option<(u8, i32)>]>,
    table_global_count: u32,
    mut begin: impl FnMut() -> i32,
    mut write: impl FnMut(WrittenPart),
    mut finish: impl FnMut(i32, i32),
) {
    let mut count: i32 = 0;
    let mark = begin();
    for item in list_items {
        if let Some((ty, value)) = item {
            write(WrittenPart::TypeByte(*ty));
            write(WrittenPart::Value(*value));
            count += 1;
        }
    }
    if let Some(entries) = table_entries {
        let mut i: u32 = 0;
        while i < table_global_count {
            if let Some((ty, value)) = entries[i as usize] {
                write(WrittenPart::TypeByte(ty));
                write(WrittenPart::Value(value));
                count += 1;
            }
            i += 1;
        }
    }
    finish(count, mark);
}

/// VA 0076b780: グループ未保持なら世界から取得して自身を登録し、その後グループへ引数を渡す。
pub struct GroupSlot {
    pub group: Option<u32>,
}

pub fn ensure_group_and_apply(
    slot: &mut GroupSlot,
    self_token: u32,
    actor_token: u32,
    mut obtain_group: impl FnMut() -> u32,
    mut register_self: impl FnMut(u32, u32),
    mut apply_to_actor: impl FnMut(u32, u32),
) {
    if slot.group.is_none() {
        slot.group = Some(obtain_group());
        let g = slot.group.unwrap();
        register_self(g, self_token);
    }
    let g = slot.group.unwrap();
    apply_to_actor(g, actor_token);
}

/// VA 0076cc20 の大域状態。
#[derive(Default)]
pub struct ModeGlobals {
    pub copy_source_flag: bool,
    pub copy_source_value: f32,
    pub copied_value: f32,
    pub flag_b: bool,
    pub flag_c: bool,
    pub flag_d: bool,
    pub float_1: f32,
    pub float_2: f32,
    pub float_3: f32,
    pub float_4: f32,
    pub float_5: f32,
}

/// VA 0076cc20: フラグが立っていれば値をコピーし、諸フラグと浮動小数値を決まった順で初期化し、
/// 途中で 1 を引数に 1 回呼び出す。
pub fn reset_mode_globals(g: &mut ModeGlobals, mut notify: impl FnMut(i32)) {
    if g.copy_source_flag {
        g.copied_value = g.copy_source_value;
    }
    g.flag_b = false;
    g.copy_source_flag = false;
    notify(1);
    g.flag_c = true;
    g.flag_d = false;
    g.float_1 = 0.0;
    g.float_2 = 0.0;
    g.float_3 = 0.0;
    g.float_4 = 0.0;
    g.float_5 = 0.0;
}

/// VA 0076fed0: フラグが 0 なら第 2 の値を、そうでなければ第 1 の値を返す。
pub fn pick_active_value(flag: u8, value_when_set: i32, value_when_clear: i32) -> i32 {
    if flag == 0 {
        return value_when_clear;
    }
    value_when_set
}

/// VA 0076ff40: 強制なら自身の保持値を、現在のスレッド対象と自身が一致すればスレッド側の値を、
/// それ以外はサブオブジェクトの値（無ければ 0）を返す。
pub fn pick_context_value(
    force: bool,
    own_value: usize,
    is_current_thread_self: bool,
    thread_value: usize,
    sub_value: Option<usize>,
) -> usize {
    if force {
        return own_value;
    }
    if is_current_thread_self {
        return thread_value;
    }
    sub_value.unwrap_or(0)
}

/// VA 00774810: リストを辿り、キーが一致した要素の値を書き換える。
/// 要素が無いノードに当たったらそこで終了する。
pub fn set_value_by_key(chain: &mut [Option<(i32, u8)>], key: i32, value: u8) {
    let mut i = 0;
    while i < chain.len() {
        match &mut chain[i] {
            None => return,
            Some((k, v)) => {
                if *k == key {
                    *v = value;
                    return;
                }
            }
        }
        i += 1;
    }
}

/// VA 0076f400: 内部処理の成否と状態値を受け、出力先があれば状態値を書き、
/// 失敗かつ状態値 5 なら 0 を返し、大域フラグが立っていれば結果を真に寄せる。
pub fn query_status_as_char(
    value: i32,
    second: usize,
    output: Option<&mut i32>,
    flags: u32,
    global_override_flag: u8,
    mut inner: impl FnMut(i32, usize, &mut i32, u32) -> bool,
) -> i8 {
    let mut status: i32 = 0;
    let mut result = inner(value, second, &mut status, flags);
    if let Some(out) = output {
        *out = status;
    }
    if !result && status == 5 {
        return 0;
    }
    if global_override_flag != 0 {
        result = true;
    }
    result as i8
}

/// VA 0076adc0: 要素があれば種別を引き、種別情報の第 1 フラグが立っていれば種別付き追加、
/// それ以外（情報なし含む）は通常追加を行う。
pub fn add_item_by_type(
    item: Option<(u8, usize)>,
    mut lookup_info_flags: impl FnMut(u8) -> Option<u32>,
    mut add_typed: impl FnMut(u8, usize),
    mut add_plain: impl FnMut(usize),
) {
    let (ty, token) = match item {
        None => return,
        Some(x) => x,
    };
    let info = lookup_info_flags(ty);
    if let Some(flags) = info {
        if flags & 1 != 0 {
            add_typed(ty, token);
            return;
        }
    }
    add_plain(token);
}

/// VA 00774a90: 保持者の開始要素と現在要素が異なれば、現在要素のリンク先を引き当て、
/// 対象があれば変換結果を返す。それ以外は 0（無し）。
/// 現在要素の取得は条件判定と本体で 2 回行われる。
pub fn current_linked_conversion(
    holder_present: bool,
    mut begin_item: impl FnMut() -> usize,
    mut current_item: impl FnMut() -> usize,
    item_link: impl Fn(usize) -> usize,
    mut lookup_linked: impl FnMut(usize) -> Option<usize>,
    mut convert: impl FnMut(usize) -> usize,
) -> usize {
    let mut result: usize = 0;
    if holder_present {
        if begin_item() != current_item() {
            let item = current_item();
            let looked = if item != 0 {
                lookup_linked(item_link(item))
            } else {
                None
            };
            let target = looked.unwrap_or(0);
            if target != 0 {
                result = convert(target);
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn curve_interpolates_and_clamps() {
        let mut c = CurveSamples { samples: [0.0; 100], time: 5.0, duration: 10.0 };
        c.samples[50] = 100.0;
        c.samples[51] = 200.0;
        c.samples[99] = 7.0;
        // scaled = (10-5)/10 * 100 = 50 -> index 50; remaining 5 -> (200-100)*0.5+100 = 150
        let v = evaluate_curve(&c, 100.0, |x| x.floor());
        assert_eq!(v, 150.0);
        c.time = 0.0;
        assert_eq!(evaluate_curve(&c, 100.0, |x| x.floor()), 7.0);
        c.time = 10.0;
        // scaled = 0 -> index 0; remaining 0 -> samples[0]
        assert_eq!(evaluate_curve(&c, 100.0, |x| x.floor()), 0.0);
    }

    #[test]
    fn inner_value_defaults() {
        assert_eq!(inner_value_or_minus_one(Some(3)), 3);
        assert_eq!(inner_value_or_minus_one(None), -1);
        assert_eq!(sub_value_or_null(Some(9)), 9);
        assert_eq!(sub_value_or_null(None), 0);
    }

    #[test]
    fn chain_contains_stops_at_zero() {
        assert!(chain_contains(Some(&[5, 0, 7]), 5));
        assert!(!chain_contains(Some(&[5, 0, 7]), 7));
        assert!(!chain_contains(None, 7));
    }

    #[test]
    fn payload_list_frees_in_order_then_clears() {
        let log = RefCell::new(Vec::new());
        let mut st = PayloadListState { payloads_in_chain_order: vec![11, 22], count: 2 };
        clear_payload_list(
            &mut st,
            |p| log.borrow_mut().push(p as i32),
            || log.borrow_mut().push(-1),
        );
        assert_eq!(*log.borrow(), vec![11, 22, -1]);
        assert_eq!(st.count, 0);
    }

    #[test]
    fn notify_process_value_calls_result_twice() {
        let calls = RefCell::new(0);
        let seen = RefCell::new(Vec::new());
        notify_process_value(
            1,
            true,
            || {
                *calls.borrow_mut() += 1;
                Some(42)
            },
            77,
            |v, cap, s, a, b| seen.borrow_mut().push((v, cap, s, a, b)),
        );
        assert_eq!(*calls.borrow(), 2);
        assert_eq!(*seen.borrow(), vec![(42, 0x7fff_ffff, 77, 1, 1)]);
    }

    #[test]
    fn write_items_order_and_count() {
        let parts = RefCell::new(Vec::new());
        let fin = RefCell::new((0, 0));
        write_items_and_table(
            &[Some((1, 100)), None, Some((2, 200))],
            Some(&[Some((3, 300)), None]),
            2,
            || 55,
            |p| parts.borrow_mut().push(p),
            |c, m| *fin.borrow_mut() = (c, m),
        );
        assert_eq!(
            *parts.borrow(),
            vec![
                WrittenPart::TypeByte(1),
                WrittenPart::Value(100),
                WrittenPart::TypeByte(2),
                WrittenPart::Value(200),
                WrittenPart::TypeByte(3),
                WrittenPart::Value(300),
            ]
        );
        assert_eq!(*fin.borrow(), (3, 55));
    }

    #[test]
    fn group_ensure_registers_once() {
        let mut slot = GroupSlot { group: None };
        let log = RefCell::new(Vec::new());
        ensure_group_and_apply(
            &mut slot,
            1,
            2,
            || 9,
            |g, s| log.borrow_mut().push(('r', g, s)),
            |g, a| log.borrow_mut().push(('a', g, a)),
        );
        ensure_group_and_apply(
            &mut slot,
            1,
            3,
            || 10,
            |g, s| log.borrow_mut().push(('r', g, s)),
            |g, a| log.borrow_mut().push(('a', g, a)),
        );
        assert_eq!(*log.borrow(), vec![('r', 9, 1), ('a', 9, 2), ('a', 9, 3)]);
    }

    #[test]
    fn mode_globals_reset_order() {
        let mut g = ModeGlobals { copy_source_flag: true, copy_source_value: 3.5, flag_b: true, float_1: 9.0, ..Default::default() };
        let seen = RefCell::new(0);
        reset_mode_globals(&mut g, |v| *seen.borrow_mut() = v);
        assert_eq!(g.copied_value, 3.5);
        assert!(!g.flag_b && !g.copy_source_flag && g.flag_c && !g.flag_d);
        assert_eq!(g.float_1, 0.0);
        assert_eq!(*seen.borrow(), 1);
    }

    #[test]
    fn set_value_by_key_stops_at_empty_node() {
        let mut chain = [Some((1, 10u8)), None, Some((2, 20))];
        set_value_by_key(&mut chain, 2, 99);
        assert_eq!(chain[2], Some((2, 20)));
        set_value_by_key(&mut chain, 1, 42);
        assert_eq!(chain[0], Some((1, 42)));
    }

    #[test]
    fn status_char_rules() {
        let mut out = 0;
        let r = query_status_as_char(1, 0, Some(&mut out), 0, 0, |_, _, s, _| {
            *s = 5;
            false
        });
        assert_eq!(r, 0);
        assert_eq!(out, 5);
        let r2 = query_status_as_char(1, 0, None, 0, 1, |_, _, _, _| false);
        assert_eq!(r2, 1);
    }

    #[test]
    fn add_item_routing() {
        let log = RefCell::new(Vec::new());
        add_item_by_type(
            Some((4, 12)),
            |_| Some(1),
            |t, tok| log.borrow_mut().push(('t', t, tok)),
            |tok| log.borrow_mut().push(('p', 0, tok)),
        );
        add_item_by_type(
            Some((4, 13)),
            |_| Some(0),
            |t, tok| log.borrow_mut().push(('t', t, tok)),
            |tok| log.borrow_mut().push(('p', 0, tok)),
        );
        add_item_by_type(None, |_| None, |_, _| {}, |_| {});
        assert_eq!(*log.borrow(), vec![('t', 4, 12), ('p', 0, 13)]);
    }

    #[test]
    fn linked_conversion_requires_difference() {
        let mut n = 0;
        let r = current_linked_conversion(
            true,
            || 1,
            || {
                n += 1;
                2
            },
            |_| 8,
            |_| Some(9),
            |t| t + 100,
        );
        assert_eq!(r, 109);
        assert_eq!(n, 2);
        let r2 = current_linked_conversion(true, || 3, || 3, |_| 8, |_| Some(9), |t| t);
        assert_eq!(r2, 0);
    }
}
