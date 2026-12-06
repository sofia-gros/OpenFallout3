//! B008 ドラフト: Havok 数学系 (浮動小数点変換・回転スナップ・
//! 変換合成・スウェプト変換・クラス列挙読み取り) の関数群。
//!
//! 浮動小数点変換 2 関数は原典のビット演算トレースを 1 行ずつ写す
//! (シフト量は原典の 5 ビットマスクに従う)。

/// float から int への変換 (変種 1)。原典トレースの代入列をそのまま
/// 写す: 指数を取り出し、仮数マスクと丸めビットを組み立て、符号と
/// 指数符号で補正してから左右シフトで整える。
pub fn float_to_int_variant_a(value: f32) -> i32 {
    let bits = value.to_bits();
    let mut signed = bits as i32;
    let mut frac_mask: i32 = 0xff80_0000u32 as i32;
    let mut exp = (bits & 0x7f80_0000) >> 0x17;
    exp = exp.wrapping_sub(0x7f);
    let mut lshift = (exp as i32) - 0x17;
    let mut rshift = 0x17 - (exp as i32);
    let sign_mask = (lshift - 1) >> 0x1f;
    lshift &= !sign_mask;
    rshift &= sign_mask;
    let mut nexp = signed & 0x7fff_ffff;
    nexp = (nexp - 1) >> 0x1f;
    signed &= !nexp;
    frac_mask >>= ((0x17 & sign_mask) - rshift) & 31;
    frac_mask |= !sign_mask;
    let sign = ((bits & 0x8000_0000) as i32) >> 0x1f;
    let exp_sign = (exp as i32) >> 0x1f;
    let not_exp_sign = !exp_sign;
    let half_bit = 0x80_0000i32 >> (exp & 31);
    let round_bit = !((!frac_mask & signed) - 1) & half_bit;
    let mantissa = (round_bit & sign) + (not_exp_sign & signed);
    let y = ((mantissa & 0x7f_ffff) | (((exp_sign & sign) | not_exp_sign) & 0x80_0000)) & frac_mask;
    let mut result = (y << 1) - 1;
    result |= sign;
    result -= y;
    result += 1;
    result >>= rshift & 31;
    result <<= lshift & 31;
    result
}

/// float から int への変換 (変種 2)。変種 1 と途中まで同じだが、
/// 仮数を暗黙の先頭ビット付きで組み立て直し、最後に指数符号で
/// ゼロ化してからシフトする点が原典トレース上の差異。
pub fn float_to_int_variant_b(value: f32) -> i32 {
    let bits = value.to_bits();
    let mut signed = bits as i32;
    let mut frac_mask: i32 = 0xff80_0000u32 as i32;
    let mut exp = (bits & 0x7f80_0000) >> 23;
    exp = exp.wrapping_sub(127);
    let mut lshift = (exp as i32) - 23;
    let mut rshift = 23 - (exp as i32);
    let sign_mask = (lshift - 1) >> 31;
    lshift &= !sign_mask;
    rshift &= sign_mask;
    let mut nexp = signed & 0x7fff_ffff;
    nexp = (nexp - 1) >> 31;
    signed &= !nexp;
    frac_mask >>= ((23 & sign_mask) - rshift) & 31;
    frac_mask |= !sign_mask;
    let sign = signed >> 31;
    signed &= 0x7f_ffff;
    signed |= 0x80_0000;
    signed &= frac_mask;
    let y = signed;
    signed = (signed << 1) - 1;
    signed |= sign;
    signed -= y;
    signed += 1;
    signed &= !((exp as i32) >> 31);
    signed >>= rshift & 31;
    signed <<= lshift & 31;
    signed
}

/// スナップショット (16 バイト整列の 4 成分) を対象へ適用する共通形。
/// 原典トレース: スナップショットを構築 (継ぎ目) してから適用関数
/// (継ぎ目) へ渡す。
pub fn rotation_spawn_snap(
    snapshot: [f32; 4],
    apply: impl FnOnce(&[f32; 4]),
) {
    apply(&snapshot);
}

/// 値と倍率からスナップショットを作る構築の継ぎ目付き形。
pub fn rotation_spawn_snap_from_value(
    value: i32,
    scale: f32,
    build: impl FnOnce(i32, f32) -> [f32; 4],
    apply: impl FnOnce(&[f32; 4]),
) {
    let snapshot = build(value, scale);
    apply(&snapshot);
}

/// 4x3 行列と変換の合成。原典トレース: 変換から一時行列を作り
/// (継ぎ目)、一時行列と引数行列の積を自身へ書く (継ぎ目)。
pub fn matrix43_compose_from_transform<Build, Multiply>(
    build_temp: Build,
    multiply: Multiply,
) where
    Build: FnOnce() -> [f32; 12],
    Multiply: FnOnce(&[f32; 12]),
{
    let temp = build_temp();
    multiply(&temp);
}

/// 4x4 行列の合成。原典トレース: 右辺から一時行列を作り (継ぎ目)、
/// 左辺と一時行列の積を自身へ書く (継ぎ目)。
pub fn matrix44_compose<Build, Multiply>(build_temp: Build, multiply: Multiply)
where
    Build: FnOnce() -> [f32; 16],
    Multiply: FnOnce(&[f32; 16]),
{
    let temp = build_temp();
    multiply(&temp);
}

/// スウェプト変換ユーティリティの値書き込み。原典トレース: int 配列
/// として見た対象の要素 19 と 23 へ、float として 2 値を書く。
pub fn swept_transform_store_values(target: &mut [i32], value1: f32, value2: f32) {
    target[19] = value1.to_bits() as i32;
    target[23] = value2.to_bits() as i32;
}

/// スウェプト変換ユーティリティの転送。原典トレース: 引数に 48 を
/// 加えた値と元の 2 引数を被呼び出し (継ぎ目) へ渡し、その戻り値を
/// そのまま返す。
pub fn swept_transform_forward<Call>(value: u32, argument: u32, call: Call) -> i32
where
    Call: FnOnce(i32, i32, i32) -> i32,
{
    call((argument + 48) as i32, value as i32, argument as i32)
}

/// サイズ別の符号付き値読み取り。原典トレース: 現在サイズ (継ぎ目) が
/// 1 なら符号付き 8 ビット、2 なら符号付き 16 ビット、4 なら符号付き
/// 32 ビットとして読み、それ以外は 0 を返す。
pub fn read_signed_value_by_size(data: &[u8], size: impl Fn() -> u32) -> i32 {
    let mut result = 0i32;
    if size() == 1 {
        result = data[0] as i8 as i32;
    } else if size() == 2 {
        result = i16::from_le_bytes([data[0], data[1]]) as i32;
    } else if size() == 4 {
        result = i32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    }
    result
}

/// 一時オブジェクト経由の呼び出し。原典トレース: 引数 0 で一時
/// オブジェクトを作り (継ぎ目)、それを対象関数 (継ぎ目) へ渡す。
pub fn class_enum_apply_with_temp<Build, Apply>(build: Build, apply: Apply)
where
    Build: FnOnce(i32) -> usize,
    Apply: FnOnce(usize),
{
    let temp = build(0);
    apply(temp);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_to_int_known_values() {
        // 独立リテラル: 整数値の float はその整数へ変換される。
        for (input, expected) in [(0.0f32, 0i32), (1.0, 1), (-3.0, -3), (100.0, 100), (-100.0, -100)] {
            assert_eq!(float_to_int_variant_a(input), expected, "a {input}");
            assert_eq!(float_to_int_variant_b(input), expected, "b {input}");
        }
    }

    #[test]
    fn swept_store_offsets() {
        // 独立リテラル: 要素 19 と 23 へビットパターンが入る。
        let mut target = [0i32; 24];
        swept_transform_store_values(&mut target, 1.0, -2.0);
        assert_eq!(target[19], 0x3f80_0000);
        assert_eq!(target[23], 0xc000_0000u32 as i32);
    }

    #[test]
    fn read_signed_by_size() {
        // 独立リテラル: 0xff は -1 (8 ビット)、0x00 0x80 は -32768。
        assert_eq!(read_signed_value_by_size(&[0xff], || 1), -1);
        assert_eq!(read_signed_value_by_size(&[0x00, 0x80], || 2), -32768);
        assert_eq!(read_signed_value_by_size(&[1, 0, 0, 0], || 4), 1);
        assert_eq!(read_signed_value_by_size(&[1], || 8), 0);
    }

    #[test]
    fn swept_forward_adds_48() {
        // 独立リテラル: 第 1 引数は argument + 48。
        let result = swept_transform_forward(5, 2, |a, b, c| {
            assert_eq!((a, b, c), (50, 5, 2));
            77
        });
        assert_eq!(result, 77);
    }
}
