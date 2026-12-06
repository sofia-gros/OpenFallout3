//! 小規模なアクセサ・比較・フィールド操作系の下書き。

/// 環状スロットの残量計算（ledger-G345:230）。
/// スロットは (先頭値, 値, 上限) の組で、値が -1 なら 0、
/// 値が上限以上なら 先頭 - 値 + 上限、そうでなければ 上限 - 値。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RingSlot {
    /// オフセット +4 の値。
    pub head: i32,
    /// オフセット +8 の値。
    pub value: i32,
    /// オフセット +12 の値。
    pub limit: i32,
}

/// 指定スロットの残量を返す。
pub fn ring_slot_remaining(slots: &[RingSlot], index: i32) -> i32 {
    let slot = &slots[index as usize];
    let value = slot.value;
    if value == -1 {
        0
    } else if (value as u32) >= (slot.limit as u32) {
        slot.head - value + slot.limit
    } else {
        slot.limit - value
    }
}

/// 浮動小数点の降順比較（ledger-G345:235）: 大きい方を先にするため
/// a>b で -1、a<b で 1、等しければ 0。
pub fn compare_float_descending(a: f32, b: f32) -> i32 {
    if a > b {
        -1
    } else if a < b {
        1
    } else {
        0
    }
}

/// 先頭要素だけの符号なし 16 ビット比較（ledger-G345:236）。
pub fn compare_first_u16(left: u16, right: u16) -> i32 {
    if left < right {
        -1
    } else if left > right {
        1
    } else {
        0
    }
}

/// C 文字列比較（ledger-G345:240）: どちらかが null なら
/// A が null のとき 1、B が null のとき -1、そうでなければ strcmp。
/// 文字列は NUL を含まないバイト列としてモデル化する。
pub fn compare_c_strings(a: Option<&[u8]>, b: Option<&[u8]>) -> i32 {
    let (a, b) = match (a, b) {
        (None, _) => return 1,
        (_, None) => return -1,
        (Some(a), Some(b)) => (a, b),
    };
    let n = a.len().min(b.len());
    for i in 0..n {
        if a[i] != b[i] {
            return a[i] as i32 - b[i] as i32;
        }
    }
    // 短い方は終端 NUL (0) として比較する
    let ca = if a.len() > n { a[n] as i32 } else { 0 };
    let cb = if b.len() > n { b[n] as i32 } else { 0 };
    ca - cb
}

/// HELD 行（ledger-G345:243）: 本体が自明（フィールドを 0 にして self を返す
/// だけの構築）のため下書きに含める。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZeroFieldObject {
    /// 唯一のフィールド。
    pub field_00: i32,
}

impl ZeroFieldObject {
    /// フィールドを 0 にして返す。
    pub fn construct(field_00: i32) -> Self {
        let _ = field_00;
        Self { field_00: 0 }
    }
}

/// 2 フィールドのリセット（ledger-G345:244）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TwoFieldReset {
    /// フィールド 44 相当。
    pub field_44: i32,
    /// フィールド 48 相当。
    pub field_48: i32,
}

impl TwoFieldReset {
    /// 両フィールドを 0 にして self を返す。
    pub fn reset_fields(&mut self) -> &mut Self {
        self.field_44 = 0;
        self.field_48 = 0;
        self
    }
}

/// エントリ配列の資源解放（ledger-G345:245）:
/// テーブルが存在すれば各エントリのポインタを解放シームへ渡し 0 にする。
pub fn free_entry_resources(
    table: &mut Option<Vec<usize>>,
    count: usize,
    mut deallocate: impl FnMut(usize),
) {
    if let Some(entries) = table.as_mut() {
        for i in 0..count {
            deallocate(entries[i]);
            entries[i] = 0;
        }
    }
}

/// バウンド再計算（ledger-G345:247）: フラグを 0 にし、点数が 1 以上なら
/// 点群からのバウンド計算シームを呼ぶ。
pub fn recompute_bound(
    flag: &mut u8,
    point_count: u16,
    points: &[f32],
    mut compute_from_points: impl FnMut(u16, &[f32]),
) {
    *flag = 0;
    if point_count > 0 {
        compute_from_points(point_count, points);
    }
}

/// 末尾呼び出しへの転送（ledger-G345:249）。
pub fn forward_to_tail(value: i32, mut tail: impl FnMut(i32)) {
    tail(value);
}

/// 単一バッファの解放（ledger-G345:252, FWD-CALL1）。
pub fn free_single_buffer(buffer: usize, mut free: impl FnMut(usize)) {
    free(buffer);
}

/// サブオブジェクト比較シームを持つ等値判定（ledger-G345:253）。
/// 3 つのスカラがすべて等しく、44 が等しく、2 つのサブ比較がどちらも
/// 「差異なし」を返せば 0、そうでなければ 1。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EqualityObject {
    /// スカラ 08。
    pub v08: i32,
    /// スカラ 00。
    pub v00: i32,
    /// スカラ 04。
    pub v04: i32,
    /// スカラ 44。
    pub v44: i32,
    /// サブオブジェクト 0C の識別子。
    pub sub_0c: i32,
    /// サブオブジェクト 14 の識別子。
    pub sub_14: i32,
}

impl EqualityObject {
    /// `differs(a, b)` がサブオブジェクトの差異判定シーム。
    pub fn compare(&self, other: &Self, mut differs: impl FnMut(i32, i32) -> bool) -> i32 {
        if self.v08 == other.v08 && self.v00 == other.v00 && self.v04 == other.v04 {
            if !differs(self.sub_0c, other.sub_0c) && self.v44 == other.v44 {
                if !differs(self.sub_14, other.sub_14) {
                    return 0;
                }
            }
        }
        1
    }
}

/// ポインタフィールドの解放とゼロ化（ledger-G345:268）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AliasFieldSet {
    /// オフセット 0x50 のポインタ。
    pub ptr_50: usize,
    /// オフセット 0x54。
    pub v54: i32,
    /// オフセット 0x58。
    pub v58: i32,
    /// オフセット 0x5c。
    pub v5c: i32,
}

impl AliasFieldSet {
    /// ポインタを解放し、0x5c, 0x58, 0x54, 0x50 の順に 0 を書く。
    pub fn clear(&mut self, mut free_alias: impl FnMut(usize)) {
        free_alias(self.ptr_50);
        self.v5c = 0;
        self.v58 = 0;
        self.v54 = 0;
        self.ptr_50 = 0;
    }
}

/// 2 値の設定（ledger-G345:269）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ValuePair {
    /// 1 つ目の値。
    pub first: i32,
    /// 2 つ目の値。
    pub second: i32,
}

impl ValuePair {
    /// 順に代入する。
    pub fn set_values(&mut self, first: i32, second: i32) {
        self.first = first;
        self.second = second;
    }
}

/// 解放して差し替えるポインタフィールド群（ledger-G345:273–276）。
/// 各関数は対象フィールドだけを解放シームへ渡してから新値を格納する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReplaceableFields {
    /// 標準フィールド。
    pub main_field: usize,
    /// オフセット 0x54。
    pub field_54: usize,
    /// オフセット 0x5c。
    pub field_5c: usize,
    /// オフセット 0x64。
    pub field_64: usize,
}

impl ReplaceableFields {
    /// メインフィールドを解放して差し替える（273）。
    pub fn set_field(&mut self, new: usize, mut free_alias: impl FnMut(usize)) {
        free_alias(self.main_field);
        self.main_field = new;
    }
    /// 0x54 を解放（別シーム）して差し替える（274）。
    pub fn set_field_54(&mut self, new: usize, mut free: impl FnMut(usize)) {
        free(self.field_54);
        self.field_54 = new;
    }
    /// 0x5c を解放して差し替える（275）。
    pub fn set_field_5c(&mut self, new: usize, mut free_alias: impl FnMut(usize)) {
        free_alias(self.field_5c);
        self.field_5c = new;
    }
    /// 0x64 を解放して差し替える（276）。
    pub fn set_field_64(&mut self, new: usize, mut free_alias: impl FnMut(usize)) {
        free_alias(self.field_64);
        self.field_64 = new;
    }
}

/// グローバルデータの有無からアドレス値を返す（ledger-G345:278）。
/// 存在すれば `global_address`、なければ 0。
pub fn global_data_ptr(present: bool, global_address: usize) -> i32 {
    if present {
        global_address as i32
    } else {
        0
    }
}

/// リンク ID 集合のリセット（ledger-G345:281）:
/// 件数を 0 にし、容量 0 で再確保シームを呼ぶ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LinkIdSetState {
    /// 件数。
    pub count: u32,
    /// 容量。
    pub capacity: u32,
}

impl LinkIdSetState {
    /// トレース順にリセットする。
    pub fn reset(&mut self, mut realloc: impl FnMut(&mut LinkIdSetState, u32)) {
        self.count = 0;
        realloc(self, 0);
    }
}

/// 6 フィールド初期化（ledger-G345:282）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SixFieldInit {
    /// vtable トークン。
    pub vtable_token: usize,
    /// 短整数 1。
    pub s1: i16,
    /// 短整数 2。
    pub s2: i16,
    /// 整数 1。
    pub i1: i32,
    /// 整数 2。
    pub i2: i32,
    /// 整数 3。
    pub i3: i32,
}

impl SixFieldInit {
    /// vtable トークン（シーム）を置き、残りをすべて 0 にする。
    pub fn new(vtable_token: usize) -> Self {
        Self { vtable_token, s1: 0, s2: 0, i1: 0, i2: 0, i3: 0 }
    }
}

/// HELD 行（ledger-G345:285, ACC-LOADRET）: 本体が自明（オフセット 0x50 の
/// u16 を返すだけの getter）のため下書きに含める。
pub fn read_u16_at_50(bytes: &[u8]) -> u16 {
    u16::from_le_bytes([bytes[0x50], bytes[0x51]])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_remaining() {
        let slots = [RingSlot { head: 100, value: -1, limit: 40 }];
        assert_eq!(ring_slot_remaining(&slots, 0), 0);
        let slots = [RingSlot { head: 100, value: 10, limit: 40 }];
        assert_eq!(ring_slot_remaining(&slots, 0), 30);
        let slots = [RingSlot { head: 100, value: 50, limit: 40 }];
        assert_eq!(ring_slot_remaining(&slots, 0), 90);
    }

    #[test]
    fn compares() {
        assert_eq!(compare_float_descending(2.0, 1.0), -1);
        assert_eq!(compare_float_descending(1.0, 2.0), 1);
        assert_eq!(compare_float_descending(1.0, 1.0), 0);
        assert_eq!(compare_first_u16(3, 9), -1);
        assert_eq!(compare_first_u16(9, 3), 1);
        assert_eq!(compare_first_u16(9, 9), 0);
    }

    #[test]
    fn c_strings() {
        assert_eq!(compare_c_strings(None, Some(b"a")), 1);
        assert_eq!(compare_c_strings(Some(b"a"), None), -1);
        assert_eq!(compare_c_strings(Some(b"abc"), Some(b"abd")), -1);
        assert_eq!(compare_c_strings(Some(b"ab"), Some(b"abc")), -99);
        assert_eq!(compare_c_strings(Some(b"same"), Some(b"same")), 0);
    }

    #[test]
    fn held_rows_trivial() {
        assert_eq!(ZeroFieldObject::construct(99).field_00, 0);
        let mut buf = [0u8; 0x60];
        buf[0x50] = 0x34;
        buf[0x51] = 0x12;
        assert_eq!(read_u16_at_50(&buf), 0x1234);
    }

    #[test]
    fn equality_object_cases() {
        let a = EqualityObject { v08: 1, v00: 2, v04: 3, v44: 4, sub_0c: 5, sub_14: 6 };
        assert_eq!(a.compare(&a, |_, _| false), 0);
        let b = EqualityObject { v44: 9, ..a };
        assert_eq!(a.compare(&b, |_, _| false), 1);
        assert_eq!(a.compare(&a, |_, _| true), 1);
    }

    #[test]
    fn static_tables_literal() {
        let (t32, t8, flag) = crate::b091_small2::init_static_tables();
        assert_eq!(t32, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]);
        assert_eq!(t8, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]);
        assert_eq!(flag, 1);
    }

    #[test]
    fn global_ptr_and_reset() {
        assert_eq!(global_data_ptr(false, 0x1000), 0);
        assert_eq!(global_data_ptr(true, 0x1000), 0x1000);
        let mut s = LinkIdSetState { count: 5, capacity: 8 };
        s.reset(|st, cap| st.capacity = cap);
        assert_eq!((s.count, s.capacity), (0, 0));
    }
}
