//! 衝突振り分け表による間接呼び出し群。
//!
//! 2 つのオブジェクトの種別番号から表を引いて関数を呼ぶ振り分けと、
//! その振り分けを使ってリスト内を探す走査を記述する。表に無い場合は
//! 引数の順序を入れ替えて引き直すのが原典の手順である。

/// 条件関数。値、対象 1、その引数、対象 2、その引数を受けて真偽を返す。
pub type ConditionFn = fn(f32, u32, u32, u32, u32) -> bool;

/// 条件関数の振り分け。対象は種別番号で表す。
/// 表の添字は first * 6 + second。無ければ入れ替えて引き直し、
/// 入れ替えた順序で呼び出す（入れ替え側は無条件に呼ぶ）。
pub fn call_condition_function(
    table: &[Option<ConditionFn>],
    value: f32,
    first: u32,
    first_arg: u32,
    second: u32,
    second_arg: u32,
) -> bool {
    let first_index = (first * 6) as usize;
    let second_index = second as usize;
    let found = table[first_index + second_index];
    if let Some(f) = found {
        return f(value, first, first_arg, second, second_arg);
    }
    let swapped_index = (second * 6) as usize;
    let swapped_second = first as usize;
    let f = table[swapped_index + swapped_second]
        .expect("振り分け表の入れ替え側エントリが空");
    f(value, second, second_arg, first, first_arg)
}

/// ペア処理関数。値と 10 引数を受けて整数を返す。
pub type PairHandlerFn =
    fn(f32, u32, i32, u32, i32, i32, i32, i32, i32, i32) -> i32;

/// ペア処理の振り分け。表の添字は first_key * 6 + second_key
/// （キーを 3 倍して 2 倍する計算を経る）。無ければ入れ替えて引き直し、
/// 末尾 2 引数も入れ替えて呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn dispatch_pair_handler(
    table: &[Option<PairHandlerFn>],
    value: f32,
    first: u32,
    first_arg: i32,
    second: u32,
    second_arg: i32,
    arg6: i32,
    arg7: i32,
    arg8: i32,
    arg9: i32,
    arg10: i32,
    key_of: &dyn Fn(u32) -> i32,
) -> i32 {
    let mut first_key = key_of(first) * 3;
    first_key += first_key;
    let idx = (key_of(second) + first_key) as usize;
    if let Some(f) = table[idx] {
        return f(
            value, first, first_arg, second, second_arg, arg6, arg7, arg8, arg9, arg10,
        );
    }
    let mut s = key_of(second) * 3;
    s += s;
    let swapped_idx = (key_of(first) + s) as usize;
    let f = table[swapped_idx].expect("振り分け表の入れ替え側エントリが空");
    f(
        value, second, second_arg, first, first_arg, arg6, arg7, arg8, arg10, arg9,
    )
}

/// 仮想スロット番号で引く振り分け関数。
pub type VirtualDispatchFn = fn(f32, u32, i32, i32, i32, i32, i32);

/// オブジェクトの仮想スロット値で表を引き、その関数を呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn dispatch_by_virtual_index(
    table: &[VirtualDispatchFn],
    value: f32,
    object: u32,
    arg2: i32,
    arg3: i32,
    arg4: i32,
    arg5: i32,
    arg6: i32,
    virtual_index_of: &dyn Fn(u32) -> usize,
) {
    let f = table[virtual_index_of(object)];
    f(value, object, arg2, arg3, arg4, arg5, arg6);
}

/// 番号で引く振り分け関数（10 引数版）。
pub type EntryDispatchFn =
    fn(f32, u32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32);

/// オブジェクトの番号で表を引き、その関数を呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn dispatch_by_entry_index(
    table: &[EntryDispatchFn],
    value: f32,
    object: u32,
    args: [i32; 10],
    index_of: &dyn Fn(u32) -> usize,
) {
    let f = table[index_of(object)];
    f(
        value, object, args[0], args[1], args[2], args[3], args[4], args[5], args[6],
        args[7], args[8], args[9],
    );
}

/// 項目列を持つ所有者。見つけた位置を保持する。
#[derive(Clone, Debug, Default)]
pub struct ItemListOwner {
    /// 項目列（対象の種別番号）。
    pub items: Vec<u32>,
    /// 見つけた位置。
    pub found_index: usize,
}

/// 2 つの項目列の全ペアを条件関数で調べ、最初に一致した位置を記録する。
pub fn find_matching_item_pair(
    table: &[Option<ConditionFn>],
    value: f32,
    owner_a: &mut ItemListOwner,
    arg_a: u32,
    owner_b: &mut ItemListOwner,
    arg_b: u32,
) -> bool {
    for i in 0..owner_a.items.len() {
        let item = owner_a.items[i];
        for j in 0..owner_b.items.len() {
            let other = owner_b.items[j];
            if call_condition_function(table, value, item, arg_a, other, arg_b) {
                owner_a.found_index = i;
                owner_b.found_index = j;
                return true;
            }
        }
    }
    false
}

/// 項目列を持つ列挙対象。最後に一致した位置を保持する。
#[derive(Clone, Debug, Default)]
pub struct ItemSequence {
    /// 項目列。
    pub items: Vec<u32>,
    /// 最後に一致した位置。
    pub last_index: usize,
}

/// 各項目を仮想振り分け（真偽を返す版）で調べ、最初に真になった位置を記録する。
pub fn find_item_by_virtual_dispatch(
    sequence: &mut ItemSequence,
    value: f32,
    args: [u32; 5],
    dispatch: &mut dyn FnMut(f32, u32, [u32; 5]) -> bool,
) -> bool {
    for i in 0..sequence.items.len() {
        let item = sequence.items[i];
        if dispatch(value, item, args) {
            sequence.last_index = i;
            return true;
        }
    }
    false
}

/// 項目保持者。
#[derive(Clone, Debug, Default)]
pub struct ItemHolder {
    /// 項目列。
    pub items: Vec<u32>,
    /// 見つけた位置。
    pub found_index: usize,
}

/// 各項目をペア処理振り分けで調べ、非 0 が返った位置を記録する。
#[allow(clippy::too_many_arguments)]
pub fn find_item_by_predicate(
    holder: &mut ItemHolder,
    value: f32,
    args: [i32; 8],
    handler: &mut dyn FnMut(f32, u32, [i32; 8]) -> i32,
) -> bool {
    for i in 0..holder.items.len() {
        let item = holder.items[i];
        if handler(value, item, args) != 0 {
            holder.found_index = i;
            return true;
        }
    }
    false
}

/// ペア探査用の項目列。
#[derive(Clone, Debug, Default)]
pub struct PairList {
    /// 項目列。
    pub items: Vec<u32>,
    /// 結果の位置。
    pub result_index: usize,
}

/// 2 つの項目列の全ペアを探査関数で調べ、最初に真になった位置を記録する。
#[allow(clippy::too_many_arguments)]
pub fn find_matching_pair(
    value: f32,
    list_a: &mut PairList,
    arg_a: i32,
    list_b: &mut PairList,
    rest: [i32; 6],
    probe: &mut dyn FnMut(f32, u32, i32, u32, [i32; 6]) -> bool,
) -> bool {
    for i in 0..list_a.items.len() {
        let a = list_a.items[i];
        for j in 0..list_b.items.len() {
            let b = list_b.items[j];
            if probe(value, a, arg_a, b, rest) {
                list_a.result_index = i;
                list_b.result_index = j;
                return true;
            }
        }
    }
    false
}

/// 生成済みオブジェクトの置き場。
#[derive(Default)]
pub struct SpawnedObjectSlot {
    /// オブジェクトが存在するか。
    pub present: bool,
}

/// 生成済みオブジェクトを片付ける。存在すれば資源解放シームと
/// 解放シームを呼び、置き場を空にする。
pub fn clear_spawned_object(
    slot: &mut SpawnedObjectSlot,
    release_seam: &mut dyn FnMut(),
    free_seam: &mut dyn FnMut(),
) {
    if slot.present {
        release_seam();
        free_seam();
        slot.present = false;
    }
}

/// アクティブ項目を持つレコード。
#[derive(Clone, Debug, Default)]
pub struct ActiveRecord {
    /// アクティブ項目の番号（項目表への添字）。
    pub active: Option<usize>,
    /// レコード自体の識別子。
    pub record_id: u32,
}

/// 項目。
#[derive(Clone, Copy, Debug)]
pub struct ActiveItem {
    /// 項目番号（フラグビット位置に使う）。
    pub index: u32,
    /// 有効かどうか。
    pub enabled: u8,
}

/// アクティブ項目の無効化に使うシーム群。
pub trait DeactivateSeams {
    /// 項目を引く。見つかれば項目表の添字を返す。
    fn lookup(&mut self, record: &ActiveRecord, item: usize) -> Option<usize>;
    /// 通知する。
    fn notify(&mut self, item_index: u32, flag: i32);
    /// レコードをリフレッシュする。
    fn refresh(&mut self, record: &ActiveRecord);
    /// リストからキーを取り除く。
    fn list_remove(&mut self, key: u32);
    /// 項目を解放する（サイズ指定）。
    fn free_item(&mut self, item: usize, size: u32);
}

/// アクティブ項目を無効化する。
/// アクティブ項目がある場合は通知・無効化・リスト除去・フラグ消去・解放を行い、
/// 無い場合は引き当てが成功したときだけリスト除去とフラグ消去を行う。
pub fn deactivate_active_item(
    record: &mut ActiveRecord,
    items: &mut [ActiveItem],
    flags: &mut [u32],
    seams: &mut dyn DeactivateSeams,
) {
    if let Some(item_pos) = record.active {
        let mut lookup = item_pos;
        let _ = seams.lookup(record, lookup);
        let item_index = items[item_pos].index;
        seams.notify(item_index, 0);
        items[item_pos].enabled = 0;
        seams.refresh(record);
        lookup = usize::MAX;
        let _ = lookup;
        seams.list_remove(record.record_id);
        record.active = None;
        let word = (item_index >> 5) as usize;
        let mask = 1u32 << (item_index & 31);
        flags[word] &= !mask;
        seams.free_item(item_pos, 0x74);
    } else if let Some(found) = seams.lookup(record, usize::MAX) {
        seams.refresh(record);
        seams.list_remove(record.record_id);
        record.active = None;
        let index = items[found].index;
        let word = (index >> 5) as usize;
        let mask = 1u32 << (index & 31);
        flags[word] &= !mask;
    }
}
