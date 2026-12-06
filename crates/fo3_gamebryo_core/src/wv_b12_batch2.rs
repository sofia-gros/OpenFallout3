//! バッチ2: コピー構築、要素の追加・除去、分類、曲線構築など。

/// VA 0076abd0: 修正値配列のコピー構築。
/// 元が無ければ無し。元があれば大域件数分の配列を用意し（件数 0 なら無し）、
/// 各要素を複製するか無しのままにする。
pub fn copy_modifier_array(
    source: Option<&[Option<(u8, f32)>]>,
    global_count: i32,
) -> Option<Vec<Option<(u8, f32)>>> {
    match source {
        None => None,
        Some(src) => {
            if global_count == 0 {
                return Some(Vec::new());
            }
            let mut out: Vec<Option<(u8, f32)>> = Vec::new();
            let mut i = 0;
            while i < global_count {
                match src[i as usize] {
                    Some(m) => out.push(Some(m)),
                    None => out.push(None),
                }
                i += 1;
            }
            Some(out)
        }
    }
}

/// VA 00772b10: 結果オブジェクトの連鎖を辿って値を組み立て、対象へ送る。
/// 結果が無ければ何もしない。第 1 要素が無ければ 0 を送る。
/// 第 2 要素が無ければ値 0 を基にし、あれば +0x1c の値を読み、どちらも >>16 して送る。
pub fn forward_chained_value(
    mut get_result: impl FnMut() -> Option<usize>,
    first_of: impl Fn(usize) -> usize,
    second_of: impl Fn(usize) -> usize,
    value_at: impl Fn(usize) -> u32,
    mut send: impl FnMut(u32),
) {
    let result = match get_result() {
        None => return,
        Some(r) => r,
    };
    let first = first_of(result);
    if first != 0 {
        let second = second_of(first);
        let adjusted = if second != 0 { second } else { 0 };
        let value = if adjusted != 0 { value_at(adjusted) } else { adjusted as u32 };
        let arg = value >> 16;
        send(arg);
        return;
    }
    let arg = first as u32;
    send(arg);
}

/// VA 0076ae10: 要素を除去する。種別情報の第 1 フラグが立ちサブがあれば種別付き除去、
/// それ以外はリスト除去の後に要素を解放する。
pub fn remove_item_routed(
    item: Option<(u8, usize)>,
    sub_present: bool,
    mut lookup_info_flags: impl FnMut(u8) -> Option<u32>,
    mut remove_typed: impl FnMut(u8),
    mut remove_from_list: impl FnMut(usize),
    mut free_item: impl FnMut(usize),
) {
    let (ty, token) = match item {
        None => return,
        Some(x) => x,
    };
    let info = lookup_info_flags(ty);
    if let Some(flags) = info {
        if flags & 1 != 0 && sub_present {
            remove_typed(ty);
            return;
        }
    }
    remove_from_list(token);
    free_item(token);
}

/// VA 0076cf90: 対象とモノが揃えば、文脈 2 つとガードと位置を用意し、モノを片付けてから
/// 判定（モード 2）を行い、失敗ならもう一度片付ける。
pub fn reset_thing_with_context(
    actor_present: bool,
    thing_present: bool,
    mut make_context: impl FnMut(bool),
    mut make_guard: impl FnMut(),
    mut init_position: impl FnMut(),
    mut clear_thing: impl FnMut(),
    mut test: impl FnMut(i32) -> bool,
) {
    if !actor_present || !thing_present {
        return;
    }
    make_context(true); // プレイヤー文脈
    make_context(false); // 対象文脈
    make_guard();
    init_position();
    clear_thing();
    if !test(2) {
        clear_thing();
    }
}

/// VA 00767530: 別名使用なら別名側を調べ元とし、その追加リスト内に wanted と一致する
/// キーがあるか探す。値が無いノードで走査は止まる。
pub fn extra_list_contains(
    use_alias: bool,
    own_entries: Option<&[Option<usize>]>,
    alias_entries: Option<&[Option<usize>]>,
    wanted: usize,
) -> bool {
    let entries = if use_alias { alias_entries } else { own_entries };
    if let Some(nodes) = entries {
        let mut i = 0;
        while i < nodes.len() {
            match nodes[i] {
                None => break,
                Some(key) => {
                    if key == wanted {
                        return true;
                    }
                }
            }
            i += 1;
        }
    }
    false
}

/// VA 00772c40: 既定値 0xff。引数があればその第 4 値でサブ変換を行い結果へ書き戻す。
pub fn convert_or_default(parameter: Option<u32>, mut convert: impl FnMut(u32) -> u8) -> u8 {
    let mut result: u8 = 0xff;
    if let Some(value) = parameter {
        result = convert(value);
    }
    result
}

/// VA 0076af30: フラグで要素を探し、状態に応じて追加・除去・値更新を行う。
/// 無くて（値が非 0 か自身フラグが立つ）なら新規追加。
/// 有って（値が 0 かつ自身フラグが無い）なら除去、それ以外は値の書き換え。
pub fn upsert_flagged_value(
    self_flag: bool,
    flag: u8,
    value: f32,
    mut find: impl FnMut(u8) -> Option<usize>,
    mut set_node_value: impl FnMut(usize, f32),
    mut add_new: impl FnMut(u8, f32),
    mut remove_node: impl FnMut(usize),
) {
    let node = find(flag);
    match node {
        None => {
            if value != 0.0 || self_flag {
                add_new(flag, value);
            }
        }
        Some(n) => {
            if value == 0.0 && !self_flag {
                remove_node(n);
            } else {
                set_node_value(n, value);
            }
        }
    }
}

/// VA 00766a40 のボディ状態。
pub struct ScaledBodyState {
    pub child_present: bool,
    pub float_field: f32,
    pub flags: u32,
}

/// VA 00766a40: 位置の前処理を行い、保持者があればボディへ拡縮済み位置を渡し、
/// 子がいれば大域名を渡し、浮動小数フィールドを 0 にし、第 7 ビットを落として更新する。
/// 最後にサブの内部があれば位置をコピーする。
pub fn apply_scaled_position(
    pos: (f32, f32, f32),
    holder_present: bool,
    mut pre_process: impl FnMut((f32, f32, f32)),
    mut get_body: impl FnMut() -> Option<ScaledBodyState>,
    mut set_scaled: impl FnMut((f32, f32, f32)),
    mut call_child: impl FnMut(),
    mut finish_body: impl FnMut(&mut ScaledBodyState),
    sub_inner_position: Option<&mut (f32, f32, f32)>,
) {
    pre_process(pos);
    if holder_present {
        if let Some(mut body) = get_body() {
            const SCALE: f64 = 0.1428767293691635;
            let scaled = (
                (pos.0 as f64 * SCALE) as f32,
                (pos.1 as f64 * SCALE) as f32,
                (SCALE * pos.2 as f64) as f32,
            );
            set_scaled(scaled);
            if body.child_present {
                call_child();
            }
            body.float_field = 0.0;
            if (body.flags >> 7) & 1 != 0 {
                body.flags &= !0x80;
            }
            finish_body(&mut body);
        }
    }
    if let Some(inner_pos) = sub_inner_position {
        *inner_pos = pos;
    }
}

/// VA 00774710: マップを先頭から辿り、種別 0x3a かつ基底種別 0x17 の値を処理する。
/// 走査シームは現在位置を受け取り、（次位置, 現在値の種別と基底種別）を返す。
pub fn process_typed_map_values(
    mut first_pos: impl FnMut() -> Option<usize>,
    mut advance: impl FnMut(usize) -> (Option<usize>, Option<(u8, u8)>),
    mut process: impl FnMut(usize),
) {
    let mut pos = first_pos();
    while let Some(p) = pos {
        let (next, value) = advance(p);
        if let Some((ty, base_ty)) = value {
            if ty == 0x3a && base_ty == 0x17 {
                process(p);
            }
        }
        pos = next;
    }
}

/// VA 0076a910: キーで修正値を探す。ポインタ表があり索引が 0x49 未満なら表引き、
/// それ以外はリストを辿ってキーが一致する要素を探す（要素が無いノードで止まる）。
pub fn find_modifier_by_key(
    pointer_table: Option<&[Option<usize>]>,
    index_for_key: i32,
    chain: &[Option<(u8, usize)>],
    key: u8,
) -> Option<usize> {
    let mut modifier: Option<usize> = None;
    if pointer_table.is_some() && index_for_key < 0x49 {
        modifier = pointer_table.unwrap()[index_for_key as usize];
    } else {
        let mut i = 0;
        while i < chain.len() && chain[i].is_some() && modifier.is_none() {
            if let Some((k, token)) = chain[i] {
                if k == key {
                    modifier = Some(token);
                }
            }
            i += 1;
        }
    }
    modifier
}

/// VA 00774660: 参照の分類。基底のフォームがリストに含まれれば 0、
/// 第 1 群の検査がどれか立てば 1、第 2 群が立てば 2、最終検査で 3 か 4。
pub fn classify_reference(
    base_form: Option<usize>,
    list: &[usize],
    mut check_a: impl FnMut() -> bool,
    mut base_check_b: impl FnMut() -> bool,
    mut check_c: impl FnMut() -> bool,
    mut base_check_d: impl FnMut() -> i32,
    mut value_of: impl FnMut(i32) -> f32,
    mut base_check_e: impl FnMut(f32) -> bool,
) -> i32 {
    if let Some(f) = base_form {
        if list.contains(&f) {
            return 0;
        }
    }
    if check_a() || base_check_b() {
        return 1;
    }
    if check_c() || base_check_d() == 5 {
        return 2;
    }
    if base_check_e(value_of(0x28)) {
        3
    } else {
        4
    }
}

/// VA 007705b0: 先頭ノードから辿り、フォームが対象と一致しフラグが 1 の要素を探す。
/// 要素が無いノードで打ち切る。
pub fn find_item_by_form(
    chain: &[Option<(usize, i32, usize)>],
    target_form: usize,
) -> Option<usize> {
    let mut i = 0;
    while i < chain.len() {
        match chain[i] {
            None => break,
            Some((form, flag, token)) => {
                if form == target_form && flag == 1 {
                    return Some(token);
                }
            }
        }
        i += 1;
    }
    None
}

/// VA 00775c00: キーが無ければ false。既にあれば false。
/// 無ければ先頭へ挿入し、フラグが立てば通知して true。
pub fn insert_key_if_absent(
    chain_keys: &[usize],
    key: usize,
    flag: bool,
    mut insert_front: impl FnMut(usize),
    mut notify: impl FnMut(i32),
) -> bool {
    if key == 0 {
        return false;
    }
    let mut i = 0;
    while i < chain_keys.len() && chain_keys[i] != 0 {
        if chain_keys[i] == key {
            return false;
        }
        i += 1;
    }
    insert_front(key);
    if flag {
        notify(1);
    }
    true
}

/// VA 00779310: リスト内のキーが一致する要素を全て除去する。
/// 除去のたびに先頭から辿り直す。要要素が無いノードで打ち切る。
/// chain はノード順の (キー, トークン) 列。除去は remove/free の各シームにも通知される。
pub fn remove_all_with_key(
    chain: &mut Vec<(usize, usize)>,
    list_present: bool,
    key: usize,
    mut remove_item: impl FnMut(usize),
    mut free_item: impl FnMut(usize),
) {
    if !list_present {
        return;
    }
    if key == 0 {
        return;
    }
    let mut i = 0;
    while i < chain.len() {
        let (k, token) = chain[i];
        if k == key {
            remove_item(token);
            free_item(token);
            chain.remove(i);
            i = 0;
        } else {
            i += 1;
        }
    }
}

/// VA 0076b4e0: フェード曲線を構築する。50 組の対向サンプルを二次式で増やし、
/// 全 100 サンプルを開始・終了値で補間する。機能フラグが無ければ false を返し状態を書かない。
pub struct FadeCurveState {
    pub values: [f32; 100],
    pub start: f32,
    pub end_value: f32,
    pub duration: f32,
    pub duration2: f32,
}

pub fn build_fade_curve(
    state: &mut FadeCurveState,
    start: f32,
    end: f32,
    duration: f32,
    feature_present: bool,
) -> bool {
    let mut value: f32 = 0.0;
    let mut step2: f32 = 0.02;
    let step_increase: f32 = 0.04;
    let mut i = 0;
    while i < 50 {
        state.values[i] = value / 99.0;
        state.values[99 - i] = (99.0 - value) / 99.0;
        value += step2;
        step2 += step_increase;
        i += 1;
    }
    let mut j = 0;
    while j < 100 {
        let t = state.values[j];
        state.values[j] = (t - 0.0) / (1.0 - 0.0) * (end - start) + start;
        j += 1;
    }
    if !feature_present {
        return false;
    }
    state.start = start;
    state.end_value = end;
    state.duration = duration;
    state.duration2 = duration;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn copy_array_paths() {
        assert_eq!(copy_modifier_array(None, 3), None);
        let src = [Some((1u8, 2.0f32)), None, Some((3, 4.0))];
        assert_eq!(
            copy_modifier_array(Some(&src), 3),
            Some(vec![Some((1, 2.0)), None, Some((3, 4.0))])
        );
        assert_eq!(copy_modifier_array(Some(&src), 0), Some(vec![]));
    }

    #[test]
    fn chained_value_shifts() {
        let sent = RefCell::new(Vec::new());
        forward_chained_value(|| Some(10), |_| 20, |_| 30, |_| 0x1234_5678, |v| sent.borrow_mut().push(v));
        assert_eq!(*sent.borrow(), vec![0x1234]);
        forward_chained_value(|| Some(10), |_| 0, |_| 0, |_| 0, |v| sent.borrow_mut().push(v));
        assert_eq!(*sent.borrow(), vec![0x1234, 0]);
        forward_chained_value(|| None, |_| 0, |_| 0, |_| 0, |v| sent.borrow_mut().push(v));
        assert_eq!(sent.borrow().len(), 2);
    }

    #[test]
    fn remove_routing() {
        let log = RefCell::new(Vec::new());
        remove_item_routed(Some((2, 5)), true, |_| Some(1),
            |t| log.borrow_mut().push(('t', t as usize)),
            |tok| log.borrow_mut().push(('l', tok)),
            |tok| log.borrow_mut().push(('f', tok)));
        assert_eq!(*log.borrow(), vec![('t', 2)]);
        remove_item_routed(Some((2, 5)), true, |_| Some(0),
            |t| log.borrow_mut().push(('t', t as usize)),
            |tok| log.borrow_mut().push(('l', tok)),
            |tok| log.borrow_mut().push(('f', tok)));
        assert_eq!(*log.borrow(), vec![('t', 2), ('l', 5), ('f', 5)]);
    }

    #[test]
    fn membership_alias() {
        assert!(extra_list_contains(true, None, Some(&[Some(3), Some(9)]), 9));
        assert!(!extra_list_contains(true, Some(&[Some(9)]), Some(&[None, Some(9)]), 9));
        assert!(!extra_list_contains(false, None, Some(&[Some(9)]), 9));
    }

    #[test]
    fn convert_default() {
        assert_eq!(convert_or_default(None, |v| v as u8), 0xff);
        assert_eq!(convert_or_default(Some(0x1234), |v| (v >> 8) as u8), 0x12);
    }

    #[test]
    fn classify_paths() {
        let base = classify_reference(Some(7), &[7], || false, || false, || false, || 0, |_| 0.0, |_| false);
        assert_eq!(base, 0);
        let one = classify_reference(None, &[], || false, || true, || false, || 0, |_| 0.0, |_| false);
        assert_eq!(one, 1);
        let two = classify_reference(None, &[], || false, || false, || false, || 5, |_| 0.0, |_| false);
        assert_eq!(two, 2);
        let four = classify_reference(None, &[], || false, || false, || false, || 0, |_| 1.5, |_| false);
        assert_eq!(four, 4);
    }

    #[test]
    fn find_item_and_insert_key() {
        let chain = [Some((5usize, 0i32, 50usize)), Some((5, 1, 51))];
        assert_eq!(find_item_by_form(&chain, 5), Some(51));
        assert_eq!(find_item_by_form(&chain, 6), None);
        let log = RefCell::new(Vec::new());
        assert!(insert_key_if_absent(&[3, 0, 4], 4, true, |k| log.borrow_mut().push(k as i32), |n| log.borrow_mut().push(n)));
        assert_eq!(*log.borrow(), vec![4, 1]);
        assert!(!insert_key_if_absent(&[3, 4], 4, false, |_| {}, |_| {}));
        assert!(!insert_key_if_absent(&[3], 0, false, |_| {}, |_| {}));
    }

    #[test]
    fn remove_all_restarts() {
        let mut chain = vec![(1usize, 10usize), (2, 20), (1, 30)];
        let log = RefCell::new(Vec::new());
        remove_all_with_key(&mut chain, true, 1,
            |t| log.borrow_mut().push(('r', t)),
            |t| log.borrow_mut().push(('f', t)));
        assert_eq!(chain, vec![(2, 20)]);
        assert_eq!(*log.borrow(), vec![('r', 10), ('f', 10), ('r', 30), ('f', 30)]);
    }

    #[test]
    fn fade_curve_values() {
        let mut st = FadeCurveState { values: [0.0; 100], start: 0.0, end_value: 0.0, duration: 0.0, duration2: 0.0 };
        assert!(build_fade_curve(&mut st, 10.0, 20.0, 3.0, true));
        assert_eq!(st.values[0], 10.0);
        assert_eq!(st.values[99], 20.0);
        assert_eq!(st.duration, 3.0);
        let mut st2 = FadeCurveState { values: [0.0; 100], start: 1.0, end_value: 2.0, duration: 5.0, duration2: 6.0 };
        assert!(!build_fade_curve(&mut st2, 10.0, 20.0, 3.0, false));
        assert_eq!(st2.start, 1.0);
    }
}
