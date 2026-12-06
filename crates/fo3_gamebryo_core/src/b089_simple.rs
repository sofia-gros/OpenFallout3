//! 単純な定数返却・フィールド読み書きの下書き群。

/// 定数 28 を返す。
pub fn constant_return_28() -> i32 { 28 }
/// 定数 64 を返す。
pub fn constant_return_64() -> i32 { 64 }
/// 定数 0x20 を返す。
pub fn constant_return_32() -> i32 { 0x20 }

static SHARED_INT_CELL: i32 = 0;
/// 共有整数セルへの参照を返す。
pub fn shared_int_cell() -> &'static i32 { &SHARED_INT_CELL }

/// 2 つのポインタが等しいかを返す (引数順は第2引数と第1引数の比較)。
pub fn pointers_equal(first: *const u8, second: *const u8) -> bool { second == first }

/// オフセット 0xf8 へ単精度浮動小数を格納できるバイトブロック。
pub struct FloatStoreBlock { /// 生バイト列。
    pub bytes: [u8; 0x100] }
impl FloatStoreBlock {
    /// オフセット 0xf8 へ値をリトルエンディアンで格納する。
    pub fn set_float_at_f8(&mut self, value: f32) {
        self.bytes[0xf8..0xfc].copy_from_slice(&value.to_le_bytes());
    }
}

/// オフセット 0x116 へフラグバイトを格納できるバイトブロック。
pub struct FlagStoreBlock { /// 生バイト列。
    pub bytes: [u8; 0x120] }
impl FlagStoreBlock {
    /// 引数が 0 でなければ 0x38、そうでなければ 0 をオフセット 0x116 へ格納する。
    pub fn set_flag_from_bool(&mut self, param: i8) {
        self.bytes[0x116] = if param != 0 { 0x38 } else { 0 };
    }
}

/// 先頭フィールドを読み取る対象。
pub struct FirstIntField { /// 先頭の整数フィールド。
    pub value: i32 }
/// 先頭フィールドの値を返す。
pub fn read_first_int_field(target: &FirstIntField) -> i32 { target.value }

/// オフセット 0xe8 相当のフィールドを持つ対象。
pub struct OffsetE8Field { /// 整数フィールド。
    pub value: i32 }
/// そのフィールドの値を返す。
pub fn read_offset_e8_field(target: &OffsetE8Field) -> i32 { target.value }

/// バイトフィールドを持つ対象。
pub struct ByteFieldHolder { /// バイト値。
    pub value: u8 }
impl ByteFieldHolder {
    /// 出力先へ自分のバイトを書き込み、出力先ポインタをそのまま返す。
    pub fn copy_byte_out(&self, out: &mut u8) -> *mut u8 { *out = self.value; out as *mut u8 }
}

/// 12 個の単精度浮動小数パラメータを持つ対象。
pub struct TwelveFloatParams { /// パラメータ列 (格納順)。
    pub values: [f32; 12] }
impl TwelveFloatParams {
    /// 12 個の既定値を順に格納し、自分自身を返す。
    pub fn initialize_defaults(&mut self) -> &mut Self {
        self.values = [0.17, 0.0, 1.0, 0.6, 0.05, 1.4, 1.8, 0.1, 0.3, 0.3, 0.03, 0.1];
        self
    }
}

/// 範囲パラメータの既定値一式。
pub struct RangeParams {
    /// 最小値。
    pub minimum: f32,
    /// 最大値。
    pub maximum: f32,
    /// 有効フラグ。
    pub enabled: bool,
    /// 係数。
    pub factor: f32,
    /// スケール A。
    pub scale_a: f32,
    /// スケール B。
    pub scale_b: f32,
    /// 指数。
    pub exponent: f32,
}
impl RangeParams {
    /// 未使用引数を受け取り、既定値一式で構築する。
    pub fn new_with_defaults(_unused: i32) -> Self {
        Self { minimum: -1_000_000.0, maximum: 1_000_000.0, enabled: true, factor: 0.8, scale_a: 1.0, scale_b: 1.0, exponent: 2.0 }
    }
}

/// フラグバイトへ 1 を格納する。
pub fn set_flag_byte(flag: &mut u8) { *flag = 1; }

/// オフセット 0x28 相当の整数フィールドを持つ対象。
pub struct Offset28Field { /// 整数フィールド。
    pub value: i32 }
impl Offset28Field {
    /// 引数をフィールドへ格納する。
    pub fn set_value(&mut self, value: i32) { self.value = value; }
}

/// 接触法線設定シーム (スロット番号, 値) のスロット 0 番へ転送する。
pub fn set_contact_normal_slot0(value: i32, seam: &mut dyn FnMut(i32, i32)) { seam(0, value); }
/// 接触法線設定シームのスロット 2 番へ転送する。
pub fn set_contact_normal_slot2(value: i32, seam: &mut dyn FnMut(i32, i32)) { seam(2, value); }
/// 接触法線設定シームのスロット 1 番へ転送する。
pub fn set_contact_normal_slot1(value: i32, seam: &mut dyn FnMut(i32, i32)) { seam(1, value); }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn constants() { assert_eq!(constant_return_28(), 28); assert_eq!(constant_return_64(), 64); assert_eq!(constant_return_32(), 0x20); }
    #[test] fn pointer_equality() { let x = 5u8; assert!(pointers_equal(&x, &x)); assert!(!pointers_equal(&x, std::ptr::null())); }
    #[test] fn float_store() { let mut b = FloatStoreBlock { bytes: [0; 0x100] }; b.set_float_at_f8(1.5); assert_eq!(f32::from_le_bytes(b.bytes[0xf8..0xfc].try_into().unwrap()), 1.5); }
    #[test] fn flag_store() { let mut b = FlagStoreBlock { bytes: [0; 0x120] }; b.set_flag_from_bool(1); assert_eq!(b.bytes[0x116], 0x38); b.set_flag_from_bool(0); assert_eq!(b.bytes[0x116], 0); }
    #[test] fn defaults12() { let mut p = TwelveFloatParams { values: [0.0; 12] }; p.initialize_defaults(); assert_eq!(p.values, [0.17, 0.0, 1.0, 0.6, 0.05, 1.4, 1.8, 0.1, 0.3, 0.3, 0.03, 0.1]); }
    #[test] fn range_defaults() { let r = RangeParams::new_with_defaults(99); assert_eq!((r.minimum, r.maximum, r.enabled, r.factor, r.exponent), (-1_000_000.0, 1_000_000.0, true, 0.8, 2.0)); }
    #[test] fn contact_slots() { let mut seen = Vec::new(); { let mut s = |a: i32, b: i32| seen.push((a, b)); set_contact_normal_slot0(7, &mut s); set_contact_normal_slot2(8, &mut s); set_contact_normal_slot1(9, &mut s); } assert_eq!(seen, [(0, 7), (2, 8), (1, 9)]); }
}
