//! 小規模な述語・アクセサ・状態操作群。

/// VA 0062cce0 の対象: フィールド 8 を持つオブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ObjCcE0 {
    pub field8: i32,
}

/// VA 0062cce0: field8 が非 0 かを返す。
pub fn pred_cce0(p: &ObjCcE0) -> i32 {
    (p.field8 != 0) as i32
}

/// VA 00629c20: 2 項目の値を読み、入れ替えシームを (a の値, b の値) の順で呼ぶ。
pub fn swap_values<S: FnMut(i32, i32)>(a_value: i32, b_value: i32, swap: &mut S) {
    let r1 = b_value;
    let r2 = a_value;
    swap(r2, r1);
}

/// VA 00629c50: 値の大小比較 (-1 / 0 / 1 相当。0 は (a>b) の真偽を int 化したもの)。
pub fn compare_values(a_value: i32, b_value: i32) -> i32 {
    if a_value < b_value {
        return -1;
    }
    (a_value > b_value) as i32
}

/// VA 00629d20: 項目のフォーム種別が 0x28 なら 1。
pub fn pred_form_type(item_form_type: Option<u8>) -> i32 {
    match item_form_type {
        Some(t) if t == 0x28 => 1,
        _ => 0,
    }
}

/// VA 00629d40: オブジェクト配列 unk08[4] が 0x1a か 0x18 なら 1。
pub fn pred_unk08_4(object: Option<&[i32]>) -> i32 {
    if let Some(obj) = object {
        let value = obj[4];
        if value == 0x1a || value == 0x18 {
            return 1;
        }
    }
    0
}

/// VA 00629d60: 内包オブジェクトの種別が 0x1f / 0x29 / 0x32 なら 1。
pub fn pred_inner_type(inner_type: Option<i32>) -> i32 {
    if let Some(t) = inner_type {
        match t {
            0x1f | 0x29 | 0x32 => return 1,
            _ => {}
        }
    }
    0
}

/// VA 0062e2b0: メンバの解決値が value と一致すれば 1。
pub fn pred_member_value(member_value: Option<i32>, value: i32) -> i32 {
    match member_value {
        Some(v) if v == value => 1,
        _ => 0,
    }
}

/// VA 00621070 の状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StrOwner {
    pub text: String,
    pub f04: u16,
    pub f10: i32,
    pub f21: i8,
}

/// VA 00621070: 未確定状態でのみ長さを確定し、引数を f21 へ格納する。
pub fn str_owner_set(s: &mut StrOwner, arg: i8) {
    if s.f21 == 0 {
        if arg != 0 {
            s.f10 = if s.f04 == 0xffff {
                s.text.len() as i32
            } else {
                s.f04 as i32
            };
        }
        s.f21 = arg;
        return;
    }
    s.f21 = arg;
}

/// VA 0062a7d0: パス文字列の設定。None なら先頭を 0 にする（空化）。
pub fn set_path(path: &mut String, text: Option<&str>) {
    match text {
        Some(t) => {
            path.clear();
            path.push_str(t);
        }
        None => path.clear(),
    }
}

/// VA 0062a910 の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundedCounter {
    pub value: i32,
    pub maximum: i32,
}

/// VA 0062a910: 上限と（グローバルシームの）下限で挟む。minimum はグローバル値シーム。
pub fn bounded_counter_add(c: &mut BoundedCounter, delta: i32, minimum: i32) {
    let mut updated = c.value + delta;
    let limit = c.maximum;
    if updated > limit {
        updated = limit;
    }
    if updated - minimum <= 0 {
        updated = minimum;
    }
    if updated > limit {
        c.value = limit;
    } else {
        c.value = updated;
    }
}

/// VA 0062b090 のキュー状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextQueue {
    pub items: std::collections::VecDeque<String>,
    pub count: i32,
}

/// VA 0062b090: 先頭を取り出し、ノード破棄シーム（0062afd0 相当）を呼ぶ。
pub fn queue_pop<D: FnMut(String)>(q: &mut TextQueue, destroy_node: &mut D) -> String {
    let value = q.items.pop_front().unwrap_or_default();
    let result = value.clone();
    destroy_node(value);
    q.count -= 1;
    result
}

/// VA 0062afd0: ノードの文字列を破棄シームで壊し、ノード自体を解放シームで消す。
pub fn destroy_text_node<D: FnMut(String), F: FnMut()>(text: String, destroy_text: &mut D, free_node: &mut F) {
    destroy_text(text);
    free_node();
}

/// VA 0062b120: リスト全ノードを順に破棄する（各反復で head/tail/last を零化する構造）。
pub fn list_clear_120<D: FnMut(String)>(items: Vec<String>, destroy_text: &mut D) -> (bool, bool, bool) {
    // 戻り値は (head, tail, last) が零化されたか。反復が 1 回でも回れば全て零化される。
    let mut zeroed = false;
    for text in items {
        destroy_text(text);
        zeroed = true;
    }
    (zeroed, zeroed, zeroed)
}

/// VA 0062b030: 履歴への追加シーム呼び出し。
pub fn history_add<A: FnMut(&str)>(text: &str, add: &mut A) {
    add(text);
}

/// VA 0062d6a0: 項目があれば破棄シームと解放シームを順に呼ぶ。
pub fn release_item<D: FnMut(usize), F: FnMut(usize)>(item: Option<usize>, destroy: &mut D, free: &mut F) {
    if let Some(p) = item {
        destroy(p);
        free(p);
    }
}

/// VA 0062e1d0: グローバルポインタを零化してから解放シームを呼び、再度零化する。
pub fn free_global_pointer<F: FnMut(usize)>(slot: &mut Option<usize>, free: &mut F) {
    if let Some(pointer) = *slot {
        *slot = None;
        free(pointer);
        *slot = None;
    }
}

/// VA 0062e190: 添字 1..=18 の範囲内なら配列へ書く。
pub fn qb_set(arr: &mut [i32], a: i32, b: i32) {
    if a >= 1 && a <= 18 {
        arr[a as usize] = b;
    }
}

/// VA 006315c0: index-1 が 28 以下なら values[index] へ書く。
pub fn values_set(values: &mut [u32], index: u32, value: u32) {
    if index.wrapping_sub(1) <= 28 {
        values[index as usize] = value;
    }
}

/// VA 00631df0: 17 スロット全てが埋まっていれば true。
pub fn slots_all_filled_17(slots: &[bool]) -> bool {
    for i in 0..17 {
        if !slots[i] {
            return false;
        }
    }
    true
}

/// VA 00636b80: 16 スロット走査。index へ走査位置を返す。
pub fn slots_scan_16(slots: &[bool], index: &mut i32) -> bool {
    *index = 0;
    while *index < 16 {
        if !slots[*index as usize] {
            return false;
        }
        *index += 1;
    }
    true
}

/// VA 0063f560: 8 スロット走査。index へ走査位置を返す。
pub fn slots_scan_8(values: &[bool], index: &mut i32) -> bool {
    *index = 0;
    while *index < 8 {
        if !values[*index as usize] {
            return false;
        }
        *index += 1;
    }
    true
}

/// VA 0063d080: 4 値全てが真なら true。
pub fn values_all_4(values: &[bool]) -> bool {
    for i in 0..4 {
        if !values[i] {
            return false;
        }
    }
    true
}

/// VA 00635630: 7 項目全てが存在すれば true。
pub fn items_all_7(items: &[bool]) -> bool {
    for i in 0..7 {
        if !items[i] {
            return false;
        }
    }
    true
}

/// VA 00636bb0: enabled が非 0 かつ flags の bit0 が立っていれば true。
pub fn state_enabled(enabled: i32, flags: u32) -> bool {
    enabled != 0 && (flags & 1) != 0
}

/// VA 00634e30 の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tile634 {
    pub m28: i32,
    pub m2c: i32,
}

/// VA 00634e30: ID 0xb/0xc で対応フィールドへ書く。
pub fn tile634_set(t: &mut Tile634, id: i32, value: i32) {
    match id {
        0xb => t.m28 = value,
        0xc => t.m2c = value,
        _ => {}
    }
}

/// VA 0063bf90: index が 1 のときだけ書く。
pub fn small_value_set(unk28: &mut i32, index: i32, value: i32) {
    if index == 1 {
        *unk28 = value;
    }
}

/// VA 006398c0: 管理オブジェクトがあればそのフラグへ書く。
pub fn set_manager_flag(flag_slot: Option<&mut u8>, value: u8) {
    if let Some(f) = flag_slot {
        *f = value;
    }
}

/// VA 00631e90: 判定シームが偽なら 00631e10 相当シームを呼ぶ。
pub fn call_if_not<C: FnMut() -> bool, A: FnMut()>(check: &mut C, action: &mut A) {
    if !check() {
        action();
    }
}

/// VA 006347f0: 表示ならメニュー再描画シームを呼びフラグを 0、非表示ならフラグを 1。
pub fn barter_visibility<R: FnMut()>(show: u8, menu_present: bool, flag: &mut u8, refresh: &mut R) {
    if show != 0 {
        if menu_present {
            refresh();
        }
        *flag = 0;
    } else {
        *flag = 1;
    }
}

/// VA 00634820: フラグが 1 のときだけメニュー再描画シームを呼びフラグを 0 にする。
pub fn barter_refresh_if_flagged<R: FnMut()>(menu_present: bool, flag: &mut u8, refresh: &mut R) {
    if *flag == 1 {
        if menu_present {
            refresh();
        }
        *flag = 0;
    }
}

/// VA 00635170: メッセージ 32 で処理シームを呼び true。
pub fn small_message<A: FnMut()>(message: u32, action: &mut A) -> bool {
    if message == 32 {
        action();
        return true;
    }
    false
}

/// VA 006351c0: ID 0x1f で処理シーム、0x20 で副シームの後で処理シームを呼ぶ。
pub fn menu_message<A: FnMut(), B: FnMut()>(id: i32, action: &mut A, sub: &mut B) {
    if id == 0x1f {
        action();
    } else if id == 0x20 {
        sub();
        action();
    }
}

/// VA 0063a640: 種別 0x20 で処理シームを呼び true。
pub fn kind_gate<A: FnMut()>(kind: i32, action: &mut A) -> bool {
    let mut ok = false;
    if kind == 0x20 {
        action();
        ok = true;
    }
    ok
}

/// VA 00639960: キー 0xb かつ状態条件を満たせばクリックシームを呼び handled。
pub fn menu_key_click<C: FnMut(i32, i32)>(key: i32, state: i32, m24: i32, click: &mut C) -> bool {
    let mut handled = false;
    if key == 0xb && state != 4 && state != 3 && m24 == 1 {
        click(10, 0);
        handled = true;
    }
    handled
}

/// VA 0063c270: a が -1..=4 なら false。それ以外でメニュー開存シームが真なら閉じて true。
pub fn credits_key<C: FnMut(i32) -> bool, A: FnMut()>(a: i32, menu_open: &mut C, close: &mut A) -> bool {
    match a {
        -1 | 0 | 1 | 2 | 3 | 4 => return false,
        _ => {}
    }
    if menu_open(0x417) {
        close();
        return true;
    }
    false
}

/// VA 0063d3d0 の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TimerToggle {
    pub active: bool,
    pub state: i32,
    pub saved: i32,
}

/// VA 0063d3d0: 有効化/無効化でタイマーシームと状態を切り替える。
pub fn timer_toggle<TS: FnMut(), TA: FnMut()>(t: &mut TimerToggle, enabled: bool, stop: &mut TS, start: &mut TA) {
    if t.active && !enabled {
        stop();
        t.active = false;
        t.state = t.saved;
        return;
    }
    if !t.active && enabled {
        start();
        t.active = true;
        t.saved = t.state;
        t.state = 2;
    }
}
