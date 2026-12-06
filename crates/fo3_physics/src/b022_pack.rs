//! 圧縮表現まわりの下書き（照会転送、方向ベクトルのパック、
//! クォータニオンの 14 ビットパックと 7/12 ビット展開）。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

/// 照会オブジェクトのモデル。
#[derive(Debug, Default)]
pub struct QueryObject;

/// 照会を転送する。
///
/// オブジェクトを用意し、その照会シームへ 5 引数をそのまま渡す。
pub fn forward_query(a1: i32, a2: i32, a3: i32, a4: f32, a5: i32, query: impl FnOnce(i32, i32, i32, f32, i32)) {
    let _object = QueryObject;
    query(a1, a2, a3, a4, a5);
}

/// 方向ベクトルを 32 ビットへパックする（部分着地）。
///
/// 符号ビット 4 つを上位へ置き、絶対値を取ったうえで xyz を
/// 正規化し、z の acos から緯度（0..511 系）、atan2 から経度を
/// 求めて方向番号を合成し、w から大きさ成分（sqrt(1-w) を
/// 1023 段階）を 18 ビット位置へ入れる。xyz が全て 0 の場合は
/// 符号ビットだけが残る。原典の SSE 逆平方根近似列は近似値の
/// 厳密再現が要るため、ここでは精密な sqrt で置き換えた部分
/// 着地とし、近似列そのものは後段フェーズの課題として残す。
pub fn pack_direction(rotation: &[f32; 4], packed: &mut u32) {
    let mut value = *rotation;
    *packed = 0;
    let sx = if value[0] < 0.0 { 1u32 } else { 0 };
    let sy = if value[1] < 0.0 { 1u32 } else { 0 };
    let sz = if value[2] < 0.0 { 1u32 } else { 0 };
    let sw = if value[3] < 0.0 { 1u32 } else { 0 };
    *packed = (sx | sy << 1 | sz << 2 | sw << 3) << 28;
    for c in value.iter_mut() {
        *c = c.abs();
    }
    let mut magnitude = value[3];
    if value[0] != 0.0 || value[1] != 0.0 || value[2] != 0.0 {
        let sum = value[0] * value[0] + value[1] * value[1] + value[2] * value[2];
        let inv = 1.0 / sum.sqrt();
        for c in value.iter_mut().take(3) {
            *c *= inv;
        }
        // w 成分も原典ではベクトル全体が正規化される。
        value[3] *= inv;
        let pi = 3.1415927410125732421875f32;
        let angle = value[2].clamp(-1.0, 1.0).acos();
        let latitude = (angle * 2.0 / pi * 511.0 + 0.5) as i32;
        let columns = latitude * 2;
        let longitude = (value[1].atan2(value[0]) * 2.0 / pi * columns as f32 + 0.5) as i32;
        let direction = longitude + latitude * latitude;
        magnitude = (1.0f32 - magnitude).sqrt();
        *packed |= (((magnitude * 1023.0 + 0.5) as u32) << 18) | (direction as u32);
    }
}

/// クォータニオンを 14 ビット精度で 3 つの i16 へパックする。
///
/// 倍率は sqrt(2)×16383。絶対値最大の成分を落とし、残り 3 成分を
/// （元の符号のまま）倍率でスケールして切り捨て、0x3fff を加える。
/// 出力の先頭 2 つには最大成分の番号が上位ビットへ分かれて入り、
/// 3 つ目には最大成分の符号が入る。
pub fn pack_quaternion_14(q: &[f32; 4], out: &mut [i16; 3]) {
    let scale = (2.0f64.sqrt() as f32) * 16383.0;
    let a = [q[0].abs(), q[1].abs(), q[2].abs(), q[3].abs()];
    let mut largest = 0usize;
    if a[1] > a[0] {
        largest = 1;
    }
    if a[2] > a[largest] {
        largest = 2;
    }
    if a[3] > a[largest] {
        largest = 3;
    }
    let l = largest;
    let mut i = if l == 0 { 1usize } else { 0usize };
    let mut v = [0i32; 3];
    v[0] = (q[i] * scale) as i32 + 0x3fff;
    i += 1;
    if i == l {
        i += 1;
    }
    v[1] = (q[i] * scale) as i32 + 0x3fff;
    i += 1;
    if i == l {
        i += 1;
    }
    v[2] = (q[i] * scale) as i32 + 0x3fff;
    out[0] = ((largest << 15) as i32 | v[0]) as i16;
    out[1] = (((largest >> 1) << 15) as i32 | v[1]) as i16;
    let sign = if q[l] < 0.0 { 1i32 } else { 0 };
    out[2] = ((sign << 15) | v[2]) as i16;
}

/// 7 ビットパックを展開する共通手順。
fn unpack_components(
    values: [i16; 3],
    missing: usize,
    bias: i16,
    scale: f32,
    negate_missing: bool,
    output: &mut [f32; 4],
) {
    *output = [0.0; 4];
    let mut index = if missing == 0 { 1usize } else { 0usize };
    output[index] = (values[0] - bias) as f32 * scale;
    index += 1;
    if index == missing {
        index += 1;
    }
    output[index] = (values[1] - bias) as f32 * scale;
    index += 1;
    if index == missing {
        index += 1;
    }
    output[index] = (values[2] - bias) as f32 * scale;
    let remainder = 1.0
        - output[0] * output[0]
        - output[1] * output[1]
        - output[2] * output[2]
        - output[3] * output[3];
    output[missing] = remainder.sqrt();
    if negate_missing {
        output[missing] = -output[missing];
    }
}

/// 7 ビットパック（3 バイト）を展開する。
///
/// 各バイトの下位 7 ビットが値、欠け成分は p[1] の最上位ビットと
/// p[0] の上位ビットから復元する。倍率は 1/(sqrt(2)×63)、
/// 偏りは 63。欠け成分は残りの二乗和から復元し、p[2] の最上位
/// ビットで符号を付ける。
pub fn unpack_quaternion_7(p: &[u8], output: &mut [f32; 4]) {
    let scale = 1.0f32 / ((2.0f64.sqrt() as f32) * 63.0);
    let values = [
        (p[0] & 0x7f) as i16,
        (p[1] & 0x7f) as i16,
        (p[2] & 0x7f) as i16,
    ];
    let missing = ((((p[1] & 0x80) as u32) | ((p[0] >> 1) as u32)) >> 6) as usize;
    unpack_components(values, missing, 63, scale, p[2] & 0x80 != 0, output);
}

/// 12 ビットパック（5 バイト）を展開する。
///
/// 値の切り出しは nibble 単位（a は p[1] 下位と p[0]、b は p[2] と
/// p[1] 上位、c は p[4] 下位と p[3]）。欠け成分は p[4] の上位
/// nibble の下位 2 ビット。倍率は 1/(sqrt(2)×2047)、偏りは
/// 2047。符号は p[4] の bit6。
pub fn unpack_quaternion_12(p: &[u8], output: &mut [f32; 4]) {
    let scale = 1.0f32 / ((2.0f64.sqrt() as f32) * 2047.0);
    let values = [
        ((((p[1] & 0x0f) as u16) << 8) | p[0] as u16) as i16,
        (((p[2] as u16) << 4) | (((p[1] & 0xf0) >> 4) as u16)) as i16,
        ((((p[4] & 0x0f) as u16) << 8) | p[3] as u16) as i16,
    ];
    let missing = ((p[4] >> 4) & 3) as usize;
    unpack_components(values, missing, 2047, scale, p[4] & 64 != 0, output);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack14_identity_quaternion() {
        // q = (0,0,0,1): 最大成分は添字 3。残りは全て 0 → 0x3fff。
        let mut out = [0i16; 3];
        pack_quaternion_14(&[0.0, 0.0, 0.0, 1.0], &mut out);
        assert_eq!(out[0] as u16, (3 << 15) | 0x3fff);
        assert_eq!(out[1] as u16, (1 << 15) | 0x3fff);
        assert_eq!(out[2] as u16, 0x3fff);
    }

    #[test]
    fn pack14_largest_first_component() {
        // q = (1,0,0,0): 最大成分 0、残りは添字 1,2,3 の 0 → 0x3fff。
        let mut out = [0i16; 3];
        pack_quaternion_14(&[1.0, 0.0, 0.0, 0.0], &mut out);
        assert_eq!(out[0] as u16, 0x3fff);
        assert_eq!(out[1] as u16, 0x3fff);
        assert_eq!(out[2] as u16, 0x3fff);
    }

    #[test]
    fn unpack7_zero_packet() {
        // 全バイト 0: 値は 0、欠け成分は 0、残り成分は (0-63)*scale。
        let mut out = [0.0f32; 4];
        unpack_quaternion_7(&[0, 0, 0], &mut out);
        let scale = 1.0f32 / ((2.0f64.sqrt() as f32) * 63.0);
        assert!((out[1] - (-63.0 * scale)).abs() < 1e-7);
        // 欠け成分は sqrt(1 - 3*(63*scale)^2) = sqrt(1 - 3*0.5) が負 → NaN。
        assert!(out[0].is_nan());
    }

    #[test]
    fn unpack7_balanced_packet() {
        // 値 63（偏り中心）を 3 成分、欠け成分 3、符号なし。
        // p[0]=63, p[1]=63 | (missing 3 の下位ビット配置), p[2]=63。
        // missing = ((p[1]&0x80) | (p[0]>>1)) >> 6 = ((0) | 31) >> 6 = 0 になる
        // ため、ここでは p[0] の上位を使う形にする: p[0]=0xff&0x7f=127 は
        // 値も変わるので、代わりに missing=0 のケースで検証する。
        let mut out = [0.0f32; 4];
        unpack_quaternion_7(&[63, 63, 63], &mut out);
        // missing=0、他成分は (63-63)*scale = 0、欠け成分は sqrt(1) = 1。
        assert_eq!(out, [1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn unpack12_balanced_packet() {
        // 値 2047 を詰める: a: p0=0xff, p1 低=0x7; b: p2=0x7f, p1 高=0xf;
        // c: p3=0xff, p4 低=0x7。missing=0、符号ビットなし。
        let p = [0xffu8, 0xf7, 0x7f, 0xff, 0x07];
        let mut out = [0.0f32; 4];
        unpack_quaternion_12(&p, &mut out);
        assert_eq!(out, [1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn pack_direction_zero_xyz_keeps_signs() {
        let mut packed = 0u32;
        pack_direction(&[0.0, 0.0, 0.0, -0.5], &mut packed);
        // 符号は w だけ → (8) << 28。
        assert_eq!(packed, 8 << 28);
    }
}
