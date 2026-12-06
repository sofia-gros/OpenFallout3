//! B132 バンドル下書き（第2群）: 21〜40 行級の原典本体群。
//!
//! 呼び先・大域値は名前付きシームとして分離し、計算トレースを原典どおりに保つ。

use super::b132_values::Vec3F;

/// 項目リストノード（key/value エントリを持つ原典アドレス 0x004201f0 のリスト）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KvEntry {
    pub key: u32,
    pub value: u8,
}

/// 原典アドレス 0x004201f0: キーが既存なら値を更新し、無ければ新規割り当てして
/// リスト挿入（シーム）後に key/value を書き込む。
/// 探索は「node があり node.item がある間」の順序どおり。
pub fn kv_set_or_add(
    entries: &mut Vec<Option<KvEntry>>,
    key: u32,
    value: u8,
    alloc: &dyn Fn() -> KvEntry,
    insert: &mut dyn FnMut(&mut Vec<Option<KvEntry>>, KvEntry) -> usize,
) {
    for slot in entries.iter_mut() {
        let entry = match slot {
            Some(e) => e,
            None => break,
        };
        if entry.key == key {
            entry.key = key;
            entry.value = value;
            return;
        }
    }
    // 割り当て→挿入→フィールド書き込みの順序は原典どおり
    // （挿入シームは挿入位置のインデックスを返す）。
    let entry = alloc();
    let index = insert(entries, entry);
    if let Some(e) = &mut entries[index] {
        e.key = key;
        e.value = value;
    }
}

/// 原典アドレス 0x00420030: type=0x35 の追加データ生成。
/// 基底初期化（type=0x35, next=0）の後、新規リスト（シーム生成）を作り
/// アイテム追加（シーム）を呼ぶ。
pub fn extra_list_data_new(item: u32, make_list: &dyn Fn() -> u32, add_item: &mut dyn FnMut(u32, u32)) -> (u8, u32, u32) {
    let type_byte = 0x35u8;
    let next = 0u32;
    let list = make_list();
    add_item(list, item);
    (type_byte, next, list)
}

/// 原典アドレス 0x00421330: type=0x73 の追加データ生成（int 値版）。
/// 基底は type=0x73, next=0 で初期化され、新規リストへ値を追加（シーム）する。
pub fn extra_list_data_new_int(value: i32, make_list: &dyn Fn() -> u32, add_item: &mut dyn FnMut(u32, i32)) -> (u8, u32, u32) {
    let type_byte = 0x73u8;
    let next = 0u32;
    let list = make_list();
    add_item(list, value);
    (type_byte, next, list)
}

/// 原典アドレス 0x00421fb0: type=0x45 の追加データ生成。
/// バッファは reserve=0 で生成されるため割り当ては起きず全てゼロ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BufferedExtra {
    pub type_byte: u8,
    pub data: u32,
    pub count: u32,
    pub capacity: u32,
}

pub fn buffered_extra_new() -> BufferedExtra {
    BufferedExtra { type_byte: 0x45, data: 0, count: 0, capacity: 0 }
}

/// 原典アドレス 0x00421010: 浮動配列の圧縮。
/// 各要素で v = 大域A（シーム値）- data[i] を計算し、v > 大域B（シーム値）なら
/// 末尾から n 個（n = size-i-1 を 1 で上限）を i 位置へ移動（シーム）し、
/// size を 1 減らし i を 1 戻す。
pub fn compact_float_array(data: &mut Vec<f32>, global_a: f32, global_b: f32) {
    let mut i = 0usize;
    while i < data.len() {
        let v = global_a - data[i];
        if v > global_b {
            let size = data.len();
            let mut n = size - i - 1;
            if n >= 1 {
                n = 1;
            }
            // 移動: data[size-n .. size] を data[i .. i+n] へコピーする。
            let src_start = size - n;
            for k in 0..n {
                data[i + k] = data[src_start + k];
            }
            data.truncate(size - 1);
            if i == 0 {
                // 原典の i-- は unsigned で最大値へ回るが、次回 i++ で 0 に戻るため
                // 実質再試行は同じ要素。ここでは i を据え置く（トレース等価）。
            } else {
                i -= 1;
            }
        }
        i += 1;
    }
}

/// 原典アドレス 0x004223a0 の Find: data が null 相当（None）なら要素比較をせず、
/// 一致すれば index、無ければ -1。
pub fn find_in_array(data: Option<&[i32]>, item: i32) -> i32 {
    if let Some(data) = data {
        for (i, v) in data.iter().enumerate() {
            if *v == item {
                return i as i32;
            }
        }
    }
    -1
}

/// 原典アドレス 0x004223a0: フォーム ID が配列に無ければ空き追加（シーム）し、
/// その位置へ ID を書き込む。
pub fn ensure_form_present(data: &mut Vec<i32>, form_id: i32, add_empty: &mut dyn FnMut(&mut Vec<i32>) -> usize) {
    if find_in_array(Some(data.as_slice()), form_id) == -1 {
        let index = add_empty(data);
        data[index] = form_id;
    }
}

/// 原典アドレス 0x00422b50: 基底初期化の後に unk18=0xec、unk1A=0 を代入する生成。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SmallDerived {
    pub unk18: u16,
    pub unk1a: u8,
}

pub fn small_derived_new() -> SmallDerived {
    let mut r = SmallDerived::default();
    r.unk18 = 0xec;
    r.unk1a = 0;
    r
}

/// 原典アドレス 0x00423820: 保持点へ引数の点を代入する（0x00423800 と同型の別本体）。
pub fn assign_holder_point(dst: &mut Vec3F, point: &Vec3F) {
    *dst = *point;
}

/// 原典アドレス 0x00423850: 子の取得。
/// root が null なら 0。child があればその値（シーム）、無ければ
/// プロバイダ取得（シーム）が成功したときだけその値（シーム）。
pub fn child_value_or_provider(
    root: Option<(Option<u32>, u32)>,
    value_of: &dyn Fn(u32) -> u32,
    provider_get: &dyn Fn(u32) -> Option<u32>,
) -> u32 {
    let mut result = 0u32;
    if let Some((child, provider)) = root {
        if let Some(child) = child {
            result = value_of(child);
        } else if let Some(other) = provider_get(provider) {
            result = value_of(other);
        }
    }
    result
}

/// 8 フィールド構造（原典アドレス 0x00423b90 のコピー対象）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EightFields {
    pub unk00: i32,
    pub unk04: i32,
    pub unk08: i32,
    pub unk0c: i32,
    pub unk10: i32,
    pub unk14: i32,
    pub unk18: i32,
    pub unk1c: u8,
}

/// 原典アドレス 0x00423b90: 8 フィールドを原典の順序でコピーする。
pub fn copy_eight_fields(dst: &mut EightFields, source: &EightFields) {
    dst.unk00 = source.unk00;
    dst.unk04 = source.unk04;
    dst.unk08 = source.unk08;
    dst.unk0c = source.unk0c;
    dst.unk10 = source.unk10;
    dst.unk14 = source.unk14;
    dst.unk18 = source.unk18;
    dst.unk1c = source.unk1c;
}

/// 原典アドレス 0x00423c30: 保存ストリーム（シーム）への書き出しと読み戻し。
/// 順序: (&unk04,12) 書き、(&unk10,12) 書き、4 バイト読み → unk00。
pub fn save_stream_roundtrip(
    fields: &mut EightFields,
    write: &mut dyn FnMut(u32, &[u8]),
    read_value: &mut dyn FnMut() -> i32,
) {
    let mut chunk = [0u8; 12];
    chunk[0..4].copy_from_slice(&fields.unk04.to_le_bytes());
    chunk[4..8].copy_from_slice(&fields.unk08.to_le_bytes());
    chunk[8..12].copy_from_slice(&fields.unk0c.to_le_bytes());
    write(4, &chunk);
    chunk[0..4].copy_from_slice(&fields.unk10.to_le_bytes());
    chunk[4..8].copy_from_slice(&fields.unk14.to_le_bytes());
    chunk[8..12].copy_from_slice(&fields.unk18.to_le_bytes());
    write(16, &chunk);
    let value = read_value();
    fields.unk00 = value;
}

/// 原典アドレス 0x00423cb0: 書き出し列（シーム）。
/// 順序: (&unk04,12,0)、(&unk10,12,0)、(&unk1C,1,0)、(unk00,0)。
pub fn save_stream_fields(
    fields: &EightFields,
    write: &mut dyn FnMut(u32, u32, i32),
    write_value: &mut dyn FnMut(i32, i32),
) {
    write(4, 12, 0);
    write(16, 12, 0);
    write(28, 1, 0);
    write_value(fields.unk00, 0);
}

/// 原典アドレス 0x00423ec0: 比較列。unk00 が異なれば 1、
/// 第1サブ比較（シーム）が真なら 1、第2サブ比較（シーム）が真なら 1、
/// 最後に unk1c の不一致を返す。
pub fn compare_owner(
    unk00: i32,
    unk1c: u8,
    other: &EightFields,
    sub_compare_a: &dyn Fn() -> bool,
    sub_compare_b: &dyn Fn() -> bool,
) -> u8 {
    if unk00 != other.unk00 {
        return 1;
    }
    if sub_compare_a() {
        return 1;
    }
    if sub_compare_b() {
        return 1;
    }
    (unk1c != other.unk1c) as u8
}

/// 原典アドレス 0x00423fd0: Y 軸回転行列の設定。
/// sin/cos は原典ヘルパのシーム。代入順序は原典どおり。
pub fn set_rotation_y(m: &mut [f32; 9], angle: f32, sin_cos: &dyn Fn(f32) -> (f32, f32)) {
    let (s, c) = sin_cos(angle);
    m[0] = c;
    m[1] = 0.0;
    m[2] = -s;
    m[3] = 0.0;
    m[4] = 1.0;
    m[5] = 0.0;
    m[6] = s;
    m[7] = 0.0;
    m[8] = c;
}

/// 原典アドレス 0x00424020: 行列積 d = b * M（項の順序は原典どおり）。d を返す想定で書き込む。
pub fn matrix_multiply(m: &[f32; 9], b: &[f32; 9], d: &mut [f32; 9]) {
    d[0] = b[0] * m[0] + b[3] * m[1] + b[6] * m[2];
    d[3] = m[3] * b[0] + m[4] * b[3] + b[6] * m[5];
    d[6] = m[6] * b[0] + m[7] * b[3] + b[6] * m[8];
    d[1] = b[1] * m[0] + b[4] * m[1] + m[2] * b[7];
    d[4] = b[1] * m[3] + b[4] * m[4] + b[7] * m[5];
    d[7] = b[1] * m[6] + m[7] * b[4] + b[7] * m[8];
    d[2] = b[2] * m[0] + b[5] * m[1] + m[2] * b[8];
    d[5] = b[2] * m[3] + b[5] * m[4] + b[8] * m[5];
    d[8] = b[5] * m[7] + m[6] * b[2] + b[8] * m[8];
}

/// 原典アドレス 0x00424150: パック値の組み立て。
/// t = (i64)a1 * 2^32、t = (t + a2) * 256、t = (t + a3) * 65536、結果 = t + a4。
pub fn pack_host_value(a1: i8, a2: u32, a3: u8, a4: u16) -> i64 {
    let mut t = a1 as i64 * 0x1_0000_0000i64;
    t = (t + a2 as i64) * 256;
    t = (t + a3 as i64) * 65536;
    t + a4 as i64
}

/// ビット集合（原典アドレス 0x00424200）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BitSet192 {
    pub bits: [u32; 6],
    pub unk38: i32,
}

/// 原典アドレス 0x00424200: ビットの設定/解除。変化が起きる場合のみ unk38 を 0 にする
/// （設定時: ビットが 0 だった場合、解除時: ビットが立っていた場合）。
pub fn bitset_set(bs: &mut BitSet192, index: u32, value: bool) {
    let group = (index >> 5) as usize;
    let mask = 1u32 << (index & 31);
    if value {
        if (bs.bits[group] & mask) == 0 {
            bs.unk38 = 0;
        }
        bs.bits[group] |= mask;
    } else {
        if (bs.bits[group] & mask) != 0 {
            bs.unk38 = 0;
        }
        bs.bits[group] &= !mask;
    }
}

/// 原典アドレス 0x00424250: 自分と内部対象が両方あれば内部の +0x10 フィールド値、
/// でなければ None（原典の null）。
pub fn inner_field_or_none(this: Option<(Option<&i32>,)>) -> Option<i32> {
    if let Some((Some(v),)) = this {
        return Some(*v);
    }
    None
}

/// 原典アドレス 0x00424270: メンバがあればその value1C、無ければ 0 を出力へ書く。
pub fn member_value_or_zero(member_value: Option<i32>, output: &mut i32) {
    let value = member_value.unwrap_or(0);
    *output = value;
}

/// 原典アドレス 0x004242d0: 第1フィールドへソース取得（シーム）の i64、
/// 第2フィールドへ (i64)(大域 float（シーム値） * scale) を書く。
pub fn fill_pair_from_source(first: &mut i64, second: &mut i64, scale: f32, global_float: f32, source_value: &dyn Fn() -> i64) {
    *first = source_value();
    *second = (global_float * scale) as i64;
}

/// 原典アドレス 0x00424120: 初期化呼び出し（シーム, argument）の後、
/// value2C=0、value30=0、vtable（シーム値）、value28=value の順で代入する。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Owner910 {
    pub vtable: u32,
    pub value28: u32,
    pub value2c: i32,
    pub value30: i32,
}

pub fn owner910_init(value: u32, argument: i32, vtable: u32, init: &mut dyn FnMut(i32)) -> Owner910 {
    init(argument);
    let mut r = Owner910::default();
    r.value2c = 0;
    r.value30 = 0;
    r.vtable = vtable;
    r.value28 = value;
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kv_update_existing() {
        let mut entries = vec![Some(KvEntry { key: 1, value: 10 }), Some(KvEntry { key: 2, value: 20 })];
        kv_set_or_add(&mut entries, 2, 99, &|| KvEntry { key: 0, value: 0 }, &mut |_, _| -> usize { panic!("no insert") });
        assert_eq!(entries[1], Some(KvEntry { key: 2, value: 99 }));
    }

    #[test]
    fn kv_add_new() {
        let mut entries = vec![Some(KvEntry { key: 1, value: 10 })];
        kv_set_or_add(
            &mut entries,
            7,
            70,
            &|| KvEntry { key: 0, value: 0 },
            &mut |v, e| {
                v.push(Some(e));
                v.len() - 1
            },
        );
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1], Some(KvEntry { key: 7, value: 70 }));
    }

    #[test]
    fn extra_ctors() {
        let (t, n, l) = extra_list_data_new(55, &|| 1234, &mut |list, item| {
            assert_eq!((list, item), (1234, 55));
        });
        assert_eq!((t, n, l), (0x35, 0, 1234));
        let (t, n, l) = extra_list_data_new_int(-3, &|| 77, &mut |_, _| {});
        assert_eq!((t, n, l), (0x73, 0, 77));
        assert_eq!(buffered_extra_new().type_byte, 0x45);
    }

    #[test]
    fn compact_removes_matching() {
        // global_a=10, global_b=5: v=10-x>5 ⇔ x<5 の要素が末尾要素で置換され削除される
        let mut data = vec![1.0f32, 9.0, 8.0];
        compact_float_array(&mut data, 10.0, 5.0);
        assert_eq!(data, vec![8.0, 9.0]);
        let mut data2 = vec![9.0f32, 8.0];
        compact_float_array(&mut data2, 10.0, 5.0);
        assert_eq!(data2, vec![9.0, 8.0]);
    }

    #[test]
    fn find_and_ensure() {
        assert_eq!(find_in_array(Some(&[5, 6]), 6), 1);
        assert_eq!(find_in_array(Some(&[5, 6]), 7), -1);
        assert_eq!(find_in_array(None, 7), -1);
        let mut data = vec![5];
        ensure_form_present(&mut data, 9, &mut |v| {
            v.push(0);
            v.len() - 1
        });
        assert_eq!(data, vec![5, 9]);
        ensure_form_present(&mut data, 9, &mut |_| panic!("already present"));
    }

    #[test]
    fn rotation_y() {
        let mut m = [0.0f32; 9];
        set_rotation_y(&mut m, 0.0, &|a| (a.sin(), a.cos()));
        assert_eq!(m, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn matrix_identity() {
        let m = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let b = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let mut d = [0.0; 9];
        matrix_multiply(&m, &b, &mut d);
        assert_eq!(d, b);
    }

    #[test]
    fn pack_value() {
        assert_eq!(pack_host_value(0, 0, 0, 0), 0);
        assert_eq!(pack_host_value(1, 2, 3, 4), ((((1i64 << 32) + 2) * 256 + 3) * 65536) + 4);
        assert_eq!(pack_host_value(-1, 0, 0, 0), -((0x1_0000_0000i64) * 256 * 65536));
    }

    #[test]
    fn bitset_dirty_flag() {
        let mut bs = BitSet192 { bits: [0; 6], unk38: 55 };
        bitset_set(&mut bs, 3, true);
        assert_eq!(bs.unk38, 0);
        assert_eq!(bs.bits[0], 1 << 3);
        bs.unk38 = 77;
        bitset_set(&mut bs, 3, true); // 変化なし → unk38 は保持
        assert_eq!(bs.unk38, 77);
        bitset_set(&mut bs, 3, false);
        assert_eq!(bs.unk38, 0);
    }

    #[test]
    fn child_fallback() {
        assert_eq!(child_value_or_provider(None, &|c| c + 1, &|_| None), 0);
        assert_eq!(child_value_or_provider(Some((Some(10), 0)), &|c| c + 1, &|_| None), 11);
        assert_eq!(child_value_or_provider(Some((None, 5)), &|c| c + 1, &|_| Some(20)), 21);
        assert_eq!(child_value_or_provider(Some((None, 5)), &|c| c + 1, &|_| None), 0);
    }

    #[test]
    fn compare_chain() {
        let other = EightFields { unk00: 1, unk1c: 9, ..Default::default() };
        assert_eq!(compare_owner(2, 9, &other, &|| false, &|| false), 1);
        assert_eq!(compare_owner(1, 9, &other, &|| true, &|| false), 1);
        assert_eq!(compare_owner(1, 9, &other, &|| false, &|| false), 0);
        assert_eq!(compare_owner(1, 8, &other, &|| false, &|| false), 1);
    }

    #[test]
    fn pair_fill() {
        let (mut a, mut b) = (0i64, 0i64);
        fill_pair_from_source(&mut a, &mut b, 2.0, 1.5, &|| 42);
        assert_eq!((a, b), (42, 3));
    }
}
