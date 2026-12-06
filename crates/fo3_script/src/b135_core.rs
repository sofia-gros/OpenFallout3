//! B135: 純粋計算・述語・小物アクセサ群（台帳トレースの代入順そのまま）。
//! 同定できないグローバル読みは名前付きシーム引数として分離している。

/// 00541960: フラグ写像。0x10 を最優先し、次に 0x200、次に 0x400 を見る。
pub fn map_flags_540(flags: u32) -> u32 {
    let mut result = 0u32;
    if flags & 0x10 != 0 {
        result = 0x10;
    } else if flags & 0x200 != 0 {
        result = 0x2000000;
    } else if flags & 0x400 != 0 {
        result = 0x4000000;
    }
    result
}

/// 0054b730: (((a + d*8) << 4) + b) * 256 + c（u32 ラップ演算）。
pub fn pack_54b730(a: u32, b: u32, c: u32, d: u8) -> u32 {
    (((a.wrapping_add((d as u32) * 8) << 4).wrapping_add(b)) * 256).wrapping_add(c)
}

/// 0054b820: 下位16bitが 0xff なら false。それ以外は下位8bitが 0x11..=0x16 か。
pub fn is_in_range_54b820(a: u32) -> bool {
    if (a as u16) == 0xff {
        return false;
    }
    let c = a & 0xff;
    let in_range = (0x11..=0x16).contains(&c);
    in_range
}

/// 0054b840: 型が 0x5c..=0x60 のいずれかなら true。
pub fn type_in_54b840(form_type: u32) -> bool {
    matches!(form_type, 0x5c | 0x5d | 0x5e | 0x5f | 0x60)
}

/// 0054b850: type に 0xffffff72 を加えた（ラップ）値が 10 以下なら true。
pub fn type_in_54b850(form_type: u32) -> bool {
    let t = form_type.wrapping_add(0xffffff72);
    t <= 10
}

/// 0054b860: 列挙された型集合に含まれるなら true。
pub fn type_in_54b860(form_type: u32) -> bool {
    matches!(
        form_type,
        0x14 | 0x15 | 0x16 | 0x1d | 0x1e | 0x1f | 0x23 | 0x24 | 0x25 | 0x29 | 0x2a | 0x2b | 0x2f
            | 0x30 | 0x31 | 0x35 | 0x36 | 0x37 | 0x3b | 0x3c | 0x3d | 0x41 | 0x42 | 0x43 | 0x47
            | 0x48 | 0x49 | 0x4d | 0x4e | 0x4f | 0x53 | 0x54 | 0x55 | 0x59 | 0x5a | 0x5b | 0x64
            | 0x65 | 0x66 | 0x6a | 0x6b | 0x6c | 0x70 | 0x71 | 0x72 | 0x76 | 0x77 | 0x78 | 0x7c
            | 0x7d | 0x7e | 0x82 | 0x83 | 0x84 | 0x88 | 0x89 | 0x8a
    )
}

/// 0054bd70: 型が 0、1、0x8b のいずれかなら true。
pub fn type_in_54bd70(form_type: u8) -> bool {
    matches!(form_type, 0 | 1 | 0x8b)
}

/// 0054bdf0: 型が 0xaa、または 0xb2 より大きく 0xb6 以下なら true。
pub fn type_in_54bdf0(form_type: u32) -> bool {
    if form_type == 0xaa || (form_type > 0xb2 && form_type <= 0xb6) {
        return true;
    }
    false
}

/// 0054bf00 用テーブル行シーム: action 値だけを切り出した形。
/// 0054bf00: group の下位8bitが 255 なら false、74..=79 なら true、
/// それ以外はテーブル action が 5..=9 なら true。
pub fn type_in_54bf00(group: u16, action_table: &[u8]) -> bool {
    let t = group as u8;
    if t == 255 {
        return false;
    }
    if matches!(t, 74 | 75 | 76 | 77 | 78 | 79) {
        return true;
    }
    let action = action_table[t as usize];
    matches!(action, 5 | 6 | 7 | 8 | 9)
}

/// 0054bf30: 下位16bit化した index が 255 なら false、それ以外はテーブル type==9 か。
pub fn table_type_is9_54bf30(index: u32, type_table: &[u8]) -> bool {
    if (index as u16) == 255 {
        return false;
    }
    type_table[(index as u8) as usize] == 9
}

/// 0054bf50: 下位16bit化した index が 255 なら false、それ以外はテーブル kind==6 か。
pub fn table_kind_is6_54bf50(index: u32, kind_table: &[u8]) -> bool {
    if (index as u16) == 255 {
        return false;
    }
    kind_table[(index as u8) as usize] == 6
}

/// 00546be0 の比較対象ペア。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Prke546 {
    pub a: i32,
    pub b: i32,
}

/// 00546be0: b 降順を優先し、同点なら a 昇順で比較する。
/// 最後の分岐は `lhs.a > rhs.a` の真偽を int 化したもの（同値なら 0）。
pub fn compare_prke(lhs: Prke546, rhs: Prke546) -> i32 {
    if lhs.b > rhs.b {
        return -1;
    }
    if lhs.b < rhs.b {
        return 1;
    }
    if lhs.a < rhs.a {
        return -1;
    }
    (lhs.a > rhs.a) as i32
}

/// 005550e0: 負の値を 0 に丸める。
pub fn clamp_nonneg(value: i32) -> i32 {
    let mut value = value;
    if value < 0 {
        value = 0;
    }
    value
}

/// 0055f070: value が正なら value、そうでなければ既定値（シーム）。
pub fn positive_or_default(value: f32, default: f32) -> f32 {
    if value > 0.0 {
        value
    } else {
        default
    }
}

/// 0055f0a0: 値が正ならその値、そうでなければ既定値（シーム）。0055f070 と同形。
pub fn positive_or_default_a4(value: f32, default: f32) -> f32 {
    if value > 0.0 {
        value
    } else {
        default
    }
}

/// 0054a990: set なら 0x80000 ビットを立て、そうでなければ落とす。
pub fn apply_flag_54a990(unk08: u32, set: bool) -> u32 {
    let mut flags = unk08;
    if set {
        flags |= 0x80000;
    } else {
        flags &= !0x80000;
    }
    flags
}

/// 005524f0: (value >> 1) を反転した下位1bit。
pub fn bit_not_shift1(value: u8) -> u8 {
    let mut value = value;
    value >>= 1;
    value = !value;
    value &= 1;
    value
}

/// 00552500: (value >> 2) を反転した下位1bit。
pub fn bit_not_shift2(value: u8) -> u8 {
    let mut value = value;
    value >>= 2;
    value = !value;
    value &= 1;
    value
}

/// 0055f400: column<=7 なら (row, column) スロットを返す。
pub fn slot_55f400(row: u32, column: u32) -> Option<(u32, u32)> {
    if column <= 7 {
        return Some((row, column));
    }
    None
}

/// 0055f430: column<=2 なら (row, column) スロットを返す。
pub fn slot_55f430(row: u32, column: u32) -> Option<(u32, u32)> {
    if column <= 2 {
        return Some((row, column));
    }
    None
}

/// 0055f460: column<=7 なら (row, column) スロットを返す。
pub fn slot_55f460(row: u32, column: u32) -> Option<(u32, u32)> {
    if column <= 7 {
        return Some((row, column));
    }
    None
}

/// 00542a00: index<=14 なら entries[index]、そうでなければ 0（null 相当）。
pub fn entry_at_542a00(entries: &[usize; 15], index: u32) -> usize {
    let mut result = 0usize;
    if index <= 14 {
        result = entries[index as usize];
    }
    result
}

/// 00541960 の対象とは別: 0054a930。type04==0x2a なら flags34&1、そうでなければ -1。
pub fn flag_or_minus1_54a930(type04: u32, flags34: u32) -> i32 {
    if type04 == 0x2a {
        return (flags34 & 1) as i32;
    }
    -1
}

/// 0054a880: type==0x2b のとき、flags の bit4 と bit0 が両方 0 なら false。それ以外 true。
pub fn check_54a880(form_type: u32, flags: u32) -> bool {
    if form_type == 0x2b {
        if ((flags >> 4) as u8) & 1 == 0 && (flags as u8) & 1 == 0 {
            return false;
        }
    }
    true
}

/// 0054a500: next も item も無ければ 1、あれば 0。
pub fn node_empty_54a500(has_next: bool, has_item: bool) -> i32 {
    if has_next || has_item {
        return 0;
    }
    1
}

/// 0054ba30: index<count かつ data があれば data[index].f00 = value。
pub fn set_indexed_f00(data: Option<&mut [[f32; 1]]>, count: u32, index: u32, value: f32) {
    if index < count {
        if let Some(d) = data {
            d[index as usize][0] = value;
        }
    }
}

/// 0054ba50: index<count かつ entries があれば entries[index].value = value。
pub fn set_indexed_value(entries: Option<&mut [i32]>, count: u32, index: u32, value: i32) {
    if index < count {
        if let Some(e) = entries {
            e[index as usize] = value;
        }
    }
}

/// 0054ba70: index<=count かつ entries があれば flag と value を書く（境界は <= が原典）。
pub fn set_indexed_flag_value(
    entries: Option<&mut [(u8, i32)]>,
    count: u32,
    index: u32,
    flag: u8,
    value: i32,
) {
    if index <= count {
        if let Some(e) = entries {
            e[index as usize].0 = flag;
            e[index as usize].1 = value;
        }
    }
}

/// 0054baa0: index<count かつ entries があれば (value*250.0) を u8 化して書く。
pub fn set_indexed_byte(entries: Option<&mut [u8]>, count: u32, index: u32, value: f32) {
    if index < count {
        if let Some(e) = entries {
            e[index as usize] = (value * 250.0) as u8;
        }
    }
}

/// 0054bb10: values が無ければ false、index>=count なら false、書けたら true。
pub fn set_value_54bb10(values: Option<&mut [f32]>, count: u32, index: u32, value: f32) -> bool {
    let values = match values {
        None => return false,
        Some(v) => v,
    };
    if index >= count {
        return false;
    }
    values[index as usize] = value;
    true
}

/// 00544690: 連結リストを辿り data == *value のノードがあれば 1、無ければ 0。
/// モデル: nodes は (data, next の添字。無ければ -1)、start は先頭ノードの添字（無ければ -1）。
pub fn list_contains_544690(nodes: &[(usize, i32)], start: i32, value: usize) -> i32 {
    let mut node = start;
    while node >= 0 {
        let (data, next) = nodes[node as usize];
        if data == value {
            break;
        }
        node = next;
    }
    (node >= 0) as i32
}

/// 0055c790: バイト列 +0x17 の u32 の bit30 が立ち、かつ unk5c==0 なら bit30 を落とす。
pub fn clear_flag_bit30_55c790(object: &mut [u8], unk5c: usize) {
    let flags_ptr = 0x17usize;
    let mut flags = u32::from_le_bytes(object[flags_ptr..flags_ptr + 4].try_into().unwrap());
    if ((flags >> 30) as u8) & 1 == 1 && unk5c == 0 {
        flags &= !0x40000000u32;
        object[flags_ptr..flags_ptr + 4].copy_from_slice(&flags.to_le_bytes());
    }
}

/// 005514b0: バッファ +0x17 の u32 を読む。
pub fn read_u32_at_17_5514b0(buffer: &[u8]) -> u32 {
    u32::from_le_bytes(buffer[0x17..0x17 + 4].try_into().unwrap())
}
