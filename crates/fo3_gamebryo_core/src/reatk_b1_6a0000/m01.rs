//! 第一群その1: 小規模な値計算・コピー・サイズ計算。
//! 未同定の呼び先・大域値は seam（引数・クロージャ）として受け取る。

/// 0x006a3750: リスナー基底テーブル3種を差し替え、flags&1 なら解放して自身を返す。
pub fn reset_listener_tables(id: u32, flags: u32, mut event: impl FnMut(&str)) -> u32 {
    event("table:activation");
    event("table:entity");
    event("table:collision");
    if flags & 1 != 0 {
        event("free");
    }
    id
}

/// 0x006be820: フィールド位置（0x104）を添えて呼び先へ転送し、戻り値をそのまま返す。
pub fn forward_with_field(a: i32, b: i32, mut callee: impl FnMut(i32, i32, i32) -> i32) -> i32 {
    callee(0x104, a, b)
}

/// 0x006a1080 のコピー対象フィールド群。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CopySource {
    pub value04: f32,
    pub value08: i32,
    pub value0c: i32,
    pub value10: u8,
    pub value11: u8,
    pub value12: u8,
    pub value13: u8,
    pub value14: u8,
    pub value1c: f32,
    pub value20: f32,
    pub value24: i32,
    pub value28: i32,
    pub value2c: i32,
    pub value3c: i32,
    pub value18: i32,
    pub value44: i32,
}

/// 0x006a1080: 原典の代入順（04,08,0c,10..14,1c,20,24,28,2c,3c,18,44）でフィールドをコピーする。
pub fn copy_fields(src: &CopySource) -> CopySource {
    let mut out = CopySource::default();
    out.value04 = src.value04;
    out.value08 = src.value08;
    out.value0c = src.value0c;
    out.value10 = src.value10;
    out.value11 = src.value11;
    out.value12 = src.value12;
    out.value13 = src.value13;
    out.value14 = src.value14;
    out.value1c = src.value1c;
    out.value20 = src.value20;
    out.value24 = src.value24;
    out.value28 = src.value28;
    out.value2c = src.value2c;
    out.value3c = src.value3c;
    out.value18 = src.value18;
    out.value44 = src.value44;
    out
}

/// 0x006a8da0: (u16)(基本サイズ+8)。version<100 で +4、さらに +8、kind==2 で +4。
pub fn record_size(base: impl Fn(u32) -> u32, version: u8, kind: i32) -> u32 {
    let mut result = (base(0).wrapping_add(8) as u16) as u32;
    if version < 100 {
        result += 4;
    }
    result += 8;
    if kind == 2 {
        result += 4;
    }
    result
}

/// 0x006b3a00: (u16)(基本サイズ+12)。version>=0x48 で +4、>=0x64 で +4。
pub fn form_size(base: impl Fn(i32) -> u16, version: u8) -> i32 {
    let size = base(0).wrapping_add(12);
    let mut result = size as i32;
    if version >= 0x48 {
        result += 4;
    }
    if version >= 0x64 {
        result += 4;
    }
    result
}

/// 0x006b25f0: 基本サイズ + 文字列長 + 5（すべて u16 ラップ演算）。
pub fn string_record_size(base: u16, text: &str) -> u16 {
    base.wrapping_add(text.len() as u16).wrapping_add(5)
}

/// 0x006bd5c0: レコードの2成分が両方0でなければ書き出して true。
pub fn copy_record_pair(record: Option<(i32, i32)>) -> Option<(i32, i32)> {
    let (first, second) = record?;
    if first == 0 && second == 0 {
        return None;
    }
    Some((first, second))
}
