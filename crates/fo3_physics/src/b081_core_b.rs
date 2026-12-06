//! 単体オブジェクト基本計算の後半（初期化レコード、バイトスケール、四元値）。

/// メンバ初期化リストだけで状態が決まるレコード。
///
/// フィールドは原典の初期化順・値どおり:
/// 先頭=2, 0x90=0xb, 0x92=1, 0x94=0, 0x96=0, 0xa0=0xa, 0xa2=1,
/// 0xa8=0xd, 0xac=7, 0xb0=7, 0xb4=9。本体は空。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InitializerRecord {
    /// オフセット 0x00。
    pub f00: u32,
    /// オフセット 0x90。
    pub f90: u32,
    /// オフセット 0x92。
    pub f92: u32,
    /// オフセット 0x94。
    pub f94: u32,
    /// オフセット 0x96。
    pub f96: u32,
    /// オフセット 0xa0。
    pub fa0: u32,
    /// オフセット 0xa2。
    pub fa2: u32,
    /// オフセット 0xa8。
    pub fa8: u32,
    /// オフセット 0xac。
    pub fac: u32,
    /// オフセット 0xb0。
    pub fb0: u32,
    /// オフセット 0xb4。
    pub fb4: u32,
}

impl Default for InitializerRecord {
    fn default() -> Self {
        Self {
            f00: 2,
            f90: 0xb,
            f92: 1,
            f94: 0,
            f96: 0,
            fa0: 0xa,
            fa2: 1,
            fa8: 0xd,
            fac: 7,
            fb0: 7,
            fb4: 9,
        }
    }
}

/// バイトスケールの出力先。
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct ByteScale {
    /// スケール値。
    pub scale: f32,
    /// 逆数。
    pub inverse: f32,
}

/// ビット数からバイトスケールを計算する（部分着地）。
///
/// 中核計算: bytes = bits / 8（整数除算）、
/// v = ((bytes - 中心値) / 除数) を f32 化、scale = v、inverse = 1.0 / v。
/// 中心値と除数は原典では大域定数で値が未確定のため引数シームとする。
pub fn compute_byte_scale(bits: i32, center: f64, divisor: f64, out: &mut ByteScale) {
    let bytes = bits / 8;
    let v = ((bytes as f64 - center) / divisor) as f32;
    out.scale = v;
    out.inverse = 1.0f32 / v;
}

/// 四元値（4 つの f32）の保持者。
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct QuadHolder {
    /// 保持する四元値。
    pub value: [f32; 4],
}

impl QuadHolder {
    /// 保持する四元値をそのまま返す。
    pub fn get_value(&self) -> [f32; 4] {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializer_record_values() {
        let r = InitializerRecord::default();
        assert_eq!(
            (r.f00, r.f90, r.f92, r.f94, r.f96, r.fa0, r.fa2, r.fa8, r.fac, r.fb0, r.fb4),
            (2, 0xb, 1, 0, 0, 0xa, 1, 0xd, 7, 7, 9)
        );
    }

    #[test]
    fn byte_scale_math() {
        let mut out = ByteScale::default();
        compute_byte_scale(80, 2.0, 4.0, &mut out);
        assert_eq!(out.scale, 2.0);
        assert_eq!(out.inverse, 0.5);
        compute_byte_scale(7, 0.0, 1.0, &mut out);
        assert_eq!(out.scale, 0.0);
    }

    #[test]
    fn quad_get_value() {
        let h = QuadHolder { value: [1.0, 2.0, 3.0, 4.0] };
        assert_eq!(h.get_value(), [1.0, 2.0, 3.0, 4.0]);
    }
}
