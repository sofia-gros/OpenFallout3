//! 小さな単体関数群。
use crate::tile_state::FloatTile;

/// 添字が上限未満なら表の要素を返す。
pub fn table_lookup<T: Copy>(table: &[T], limit: usize, index: usize) -> Option<T> {
    if index < limit {
        table.get(index).copied()
    } else {
        None
    }
}

/// 文字列の添字アクセス。
pub fn string_char_at(bytes: &[u8], index: usize) -> u8 {
    bytes[index]
}

/// 文字列の部分文字列（開始位置と長さ）。
pub fn string_sub(bytes: &[u8], offset: usize, count: usize) -> Vec<u8> {
    bytes[offset..offset + count].to_vec()
}

/// タイルの float trait（0x1005）を int 化して返す。
pub fn tile_float_as_int(tile: &FloatTile) -> i32 {
    tile.get_float(0x1005) as i32
}

/// 項目数 trait の値: 1.0 以下なら 1、それより大きければ整数化、タイルが無ければ 0。
pub fn count_or_one(tile: Option<&FloatTile>) -> u32 {
    match tile {
        Some(t) => {
            let value = t.get_float(0x100a);
            if value <= 1.0 {
                1
            } else {
                value as u32
            }
        }
        None => 0,
    }
}

/// 値で検索して見つかれば変換シームの結果を、無ければ元の値を返す。
pub fn find_or_value(value: i32, find: impl Fn(i32) -> Option<i32>, convert: impl Fn(i32) -> i32) -> i32 {
    match find(value) {
        Some(found) => convert(found),
        None => value,
    }
}

/// キー一致の項目を連結リスト相当の列から探す。
pub fn search_by_key<'a, T>(items: &'a [T], key: i32, key_of: impl Fn(&T) -> i32) -> Option<&'a T> {
    items.iter().find(|item| key_of(item) == key)
}

/// 経過時間: 開始が正で終了が正なら差、終了が無ければ現在時刻との差、開始が無ければ 0。
pub fn timer_elapsed(start: u32, end: u32, now: u32) -> u32 {
    if start > 0 {
        if end > 0 {
            end - start
        } else {
            now - start
        }
    } else {
        0
    }
}

/// 29 件の表を走査し、((要素 >> 2) & 0x3f) + 0x3e9 が目標と一致する添字を返す（無ければ 29）。
pub fn table_search_29(entries: &[u32; 29], target: u32) -> usize {
    let mut index = 0;
    while index < 29 {
        if ((entries[index] >> 2) & 0x3f) + 0x3e9 == target {
            break;
        }
        index += 1;
    }
    index
}

/// モード別フラグ取得: 0/1 は各フラグの有無、2 は第3フィールド、それ以外は 0。
pub fn mode_flag(mode: i32, flag0: bool, flag1: bool, field2: i32) -> i32 {
    match mode {
        0 => flag0 as i32,
        1 => flag1 as i32,
        2 => field2,
        _ => 0,
    }
}

/// 状態があればフラグ bit 0x100 を落とし、モード取得シームの結果を返す。
pub fn clear_flag_and_get_mode(state: Option<&mut u32>, get_mode: impl Fn() -> u8) -> u8 {
    if let Some(s) = state {
        *s &= !0x100;
    }
    get_mode()
}

/// 状態があればフラグ bit 0x800 を立てる。
pub fn set_flag_bit(state: Option<&mut u32>) {
    if let Some(s) = state {
        *s |= 0x800;
    }
}

/// 状態があればフラグ bit 0x200000 を立て、リセットシームを呼ぶ。
pub fn set_big_flag_and_reset(state: Option<&mut u32>, reset: impl FnOnce()) {
    if let Some(s) = state {
        *s |= 0x200000;
    }
    reset();
}

/// コード 0xf / 0x10 は 0、それ以外は委譲シームの結果。
pub fn dispatch_code(code: i32, delegate: impl Fn(i32) -> i32) -> i32 {
    if code == 0xf || code == 0x10 {
        0
    } else {
        delegate(code)
    }
}

/// 引数オブジェクトのテーブル経由呼び出し（シーム）。
pub fn invoke_arg(object_id: u32, global_value: u32, invoke: impl Fn(u32, i32, i32, u32) -> i32) -> i32 {
    invoke(object_id, 0, 0, global_value)
}

/// エントリのオブジェクトへメソッド番号 0x3c 相当を呼ぶ（シーム）。
pub fn invoke_entry(object_id: u32, global_value: u32, invoke: impl Fn(u32, i32, i32, u32)) {
    invoke(object_id, 0, 0, global_value);
}

/// 個数 * 12 バイトの割り当てシーム。
pub fn alloc_twelve_each(count: u32, alloc: impl Fn(u32) -> u32) -> u32 {
    alloc(count * 12)
}

/// 遅延生成シングルトン: 無ければ生成シームで作って保持し、返す。
pub fn singleton_get(slot: &mut Option<u32>, create: impl Fn() -> u32) -> u32 {
    if slot.is_none() {
        *slot = Some(create());
    }
    slot.unwrap()
}

/// スロットが全て埋まっているか（16 件版）。
pub fn slots_all_present(slots: &[bool]) -> bool {
    slots.iter().all(|s| *s)
}

/// スロットが全て埋まっているか（8 件版、添字を書き戻す）。
pub fn slots_all_present_indexed(slots: &[bool], index: &mut usize) -> bool {
    *index = 0;
    while *index < 8 {
        if !slots[*index] {
            return false;
        }
        *index += 1;
    }
    true
}

/// 選択 trait の float 値が 2.0 と等しいか（タイルが無ければ偽）。
pub fn tile_selected_is_two(tile: Option<&FloatTile>, selected_trait: i32) -> bool {
    tile.is_some() && tile.unwrap().get_float(selected_trait) == 2.0
}

/// ノードがあればその値を返す。
pub fn node_value<T: Copy>(node: Option<&T>) -> Option<T> {
    node.copied()
}

/// 対象があり、その述語シームが真なら 1、でなければ 0。
pub fn target_flag(target: Option<&FloatTile>, predicate: impl Fn(&FloatTile) -> bool) -> i32 {
    match target {
        Some(t) if predicate(t) => 1,
        _ => 0,
    }
}

/// 3 つの条件シームが全て真なら 1（短絡評価）。
pub fn triple_condition(a: impl Fn() -> bool, b: impl Fn() -> bool, c: impl Fn() -> bool) -> i32 {
    if a() && b() && c() {
        1
    } else {
        0
    }
}

/// 子タイルの名前 trait を unsigned 化して返す（子が無ければ 0）。
pub fn child_trait_as_uint(child: Option<&FloatTile>, trait_id: i32) -> u32 {
    match child {
        Some(t) => t.get_float(trait_id) as u32,
        None => 0,
    }
}

/// オブジェクトがあれば破棄シーム（引数 1）を呼ぶ。
pub fn destroy_object_if_present(object: Option<u32>, destroy: impl Fn(u32, i32)) {
    if let Some(o) = object {
        destroy(o, 1);
    }
}

/// 固定コードで呼び出しシームを呼ぶ（0x23 版）。
pub fn call_with_fixed_code(call: impl FnOnce(i32)) {
    call(0x23);
}

/// イベント 6 / 10 のときだけ 2 つの通知シームを順に呼び、常に偽を返す。
pub fn event_notify(event: i32, first: impl FnOnce(i32), second: impl FnOnce(i32, i32)) -> bool {
    if event == 6 || event == 10 {
        first(3);
        second(12, 0);
    }
    false
}

/// タイルの bool trait が真なら処理シームを呼ぶ。
pub fn if_tile_trait(tile: &FloatTile, trait_id: i32, action: impl FnOnce()) {
    if tile.get_bool(trait_id) {
        action();
    }
}

/// 文字列スロットの追加: 空き番号シームが返す位置へ文字列設定シームで書き、番号を返す。
pub fn append_string_slot(next_index: impl Fn() -> usize, set_string: impl FnOnce(usize)) -> usize {
    let index = next_index();
    set_string(index);
    index
}

/// 項目があるときだけ 3 呼び出しを行い、その後必ず trait 書き込みと状態 2 を適用する処理。
pub fn guarded_item_update(
    item_present: bool,
    append: impl FnOnce(),
    update: impl FnOnce(),
    after: impl FnOnce(),
    tile: &mut FloatTile,
    state: &mut i32,
) {
    if item_present {
        append();
        update();
        after();
    }
    tile.set_float(0x1772, 1.0, true);
    *state = 2;
}
