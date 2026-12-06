//! B014 下書き: Havok 系のベクトル／SSE 相当の純計算群。
//!
//! いずれも台帳トレースの計算順序（条件評価・代入・演算順序）をそのまま写したもので、
//! 呼び出し先エンジンへの接続は含まない純関数として置く。

/// 4 成分ベクトル（元の 16 バイト整列ベクトルと同じ成分順）。
pub type Vec4 = [f32; 4];

/// シャッフル相当: 添字列で成分を並べ替える。
fn shuffle4(v: Vec4, idx: [usize; 4]) -> Vec4 {
    [v[idx[0]], v[idx[1]], v[idx[2]], v[idx[3]]]
}

/// 0xc9 パターン（[1, 2, 0, 3]）。
fn shuffle_c9(v: Vec4) -> Vec4 {
    shuffle4(v, [1, 2, 0, 3])
}

/// 0xd2 パターン（[2, 0, 1, 3]）。
fn shuffle_d2(v: Vec4) -> Vec4 {
    shuffle4(v, [2, 0, 1, 3])
}

/// 2 入力シャッフル: 前半 2 成分は a、後半 2 成分は b から取る。
fn shuffle2(a: Vec4, b: Vec4, lo: [usize; 2], hi: [usize; 2]) -> Vec4 {
    [a[lo[0]], a[lo[1]], b[hi[0]], b[hi[1]]]
}

fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
/// スカラー同士の演算相当: 第 0 成分だけ演算し、残りは a のまま。
fn sub_ss(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1], a[2], a[3]]
}
fn div_ss(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] / b[0], a[1], a[2], a[3]]
}

/// 入力ベクトルに直交する単位ベクトルを作る。
///
/// 絶対値が最小の成分軸を避けるよう添字を組み替え、残り 2 成分を入れ替えて
/// 符号を反転したものを正規化する。長さ 0 の場合は逆数係数を 0 にする。
pub fn perpendicular_vector(v: &[f32; 3]) -> Vec4 {
    let mut i0: usize = 0;
    let mut i1: usize = i0 + 1;
    let mut i2: usize = i0 + 2;
    let mut a = v[0].abs();
    let b = v[1].abs();
    let c = v[2].abs();
    if b < a {
        a = b;
        i1 = 0;
        i0 = i2 - 1;
    }
    if c < a {
        i2 = i0;
    }
    let zz = 0.0f32;
    let mut w: Vec4 = [zz, zz, zz, zz];
    w[2] = zz;
    w[1] = zz;
    w[0] = zz;
    w[i1] = v[i2];
    w[i2] = -v[i1];
    let sq = w[1] * w[1] + w[0] * w[0] + w[2] * w[2];
    let s = if sq != zz { 1.0f32 / sq.sqrt() } else { zz };
    w[0] *= s;
    w[1] *= s;
    w[2] *= s;
    [w[0], w[1], w[2], zz]
}

/// 中心点まわりの逆数近似（ニュートン補正 1 回）で 2 点をスケーリングする。
///
/// 戻り値: (中心×係数に符号マスクを適用したもの, 入力点×係数)。
/// 符号マスクは各成分の符号ビットを落とす絶対値マスク。
pub fn reciprocal_scale_pair(center: Vec4, point: Vec4) -> (Vec4, Vec4) {
    let d = sub4(point, center);
    let mut r = [1.0 / d[0], 1.0 / d[1], 1.0 / d[2], 1.0 / d[3]];
    let t = mul4(mul4(r, d), r);
    r = sub4(add4(r, r), t);
    let scaled_point = mul4(point, r);
    let mut out = mul4(center, r);
    for c in out.iter_mut() {
        *c = f32::from_bits(c.to_bits() & 0x7fff_ffff);
    }
    (out, scaled_point)
}

/// 点と原点の差に対する法線の内積（成分積を所定順序で合算）を返す。
///
/// 法線は出力バッファへそのままコピーされる。
pub fn plane_signed_distance(point: Vec4, origin: Vec4, normal: Vec4, normal_out: &mut Vec4) -> f32 {
    let delta = sub4(point, origin);
    *normal_out = normal;
    let product = mul4(normal, delta);
    let mut y = shuffle4(product, [1, 1, 1, 1]);
    let mut z = shuffle4(product, [2, 2, 2, 2]);
    y = [y[0] + product[0], y[1], y[2], y[3]];
    z = [z[0] + y[0], z[1], z[2], z[3]];
    z[0]
}

/// 2 本のベクトルの指定成分を 1.0 にしたうえで、負成分マスクを
/// 2 バイトの符号コードへ詰める。
pub fn encode_sign_masks(first_in: Vec4, second_in: Vec4, idx_first: usize, idx_second: usize) -> [u8; 2] {
    let mut first = first_in;
    let mut second = second_in;
    first[idx_first] = 1.0;
    second[idx_second] = 1.0;
    let mut mask_first: u32 = 0;
    let mut mask_second: u32 = 0;
    for i in 0..4 {
        if first[i] < 0.0 {
            mask_first |= 1 << i;
        }
        if second[i] < 0.0 {
            mask_second |= 1 << i;
        }
    }
    let out0 = (((mask_first | 0xf8) << 4) | idx_first as u32) as u8;
    let out1 = (((( !mask_second) & 7) << 4) + idx_second as u32) as u8;
    [out0, out1]
}

/// 四角形（2 三角形候補）に対する重心座標系の交点計算。
///
/// `x`, `ew`, `p2`, `n` は表引き済みの 4 行ベクトル、`normal` は面法線。
/// 戻り値 0 = 交点あり（out[0]=第 1 点、out[1]=第 1 点−補間点、out[2]=法線）、
/// 1 = 交点なし。
#[allow(clippy::too_many_arguments)]
pub fn quad_barycentric_intersect(
    x: Vec4,
    ew: Vec4,
    p2: Vec4,
    n: Vec4,
    normal: Vec4,
    out: &mut [Vec4; 3],
) -> i32 {
    let v3 = n;
    let den_t = ew;
    let p0 = x;
    let u = p2;
    let r = sub4(den_t, p0);
    let v0 = sub4(v3, u);
    let b = sub4(p0, u);
    let v_big = sub4(den_t, v3);
    let j = shuffle_c9(v0);
    let xd2 = shuffle_d2(v0);
    let i1 = shuffle_d2(r);
    let uc9 = shuffle_c9(r);
    let c = sub4(mul4(xd2, uc9), mul4(j, i1));
    let p3 = shuffle_c9(c);
    let cd2 = shuffle_d2(c);
    let ev = sub4(mul4(cd2, uc9), mul4(p3, i1));
    let e = sub4(mul4(cd2, j), mul4(p3, xd2));
    out[2] = normal;
    let dw = mul4(b, ev);
    let tq = mul4(e, b);
    let d = mul4(e, v_big);
    let ewdw_hi = shuffle2(tq, dw, [2, 3], [2, 3]);
    let ewdw_lo = shuffle2(tq, dw, [0, 1], [0, 1]);
    let dv = mul4(ev, v_big);
    let p_obj = shuffle2(d, dv, [0, 1], [0, 1]);
    let lo = shuffle2(ewdw_lo, p_obj, [0, 2], [0, 2]);
    let odd = shuffle2(ewdw_lo, p_obj, [1, 3], [1, 3]);
    let evdv_hi = shuffle2(d, dv, [2, 3], [2, 3]);
    let lo_pair = add4(odd, lo);
    let hi_pair = shuffle2(ewdw_hi, evdv_hi, [0, 2], [0, 2]);
    let f = add4(hi_pair, lo_pair);
    let mut neg_mask: u32 = 0;
    for i in 0..4 {
        if f[i] < 0.0 {
            neg_mask |= 1 << i;
        }
    }
    if neg_mask == 3 || neg_mask == 0xC {
        let a0 = x;
        let f2 = shuffle4(f, [2, 2, 2, 2]);
        let v2 = sub_ss(f, f2);
        let a_big = div_ss(f, v2);
        let i_broadcast = shuffle4(a_big, [0, 0, 0, 0]);
        let ones: Vec4 = [1.0, 1.0, 1.0, 1.0];
        let f1 = sub4(ones, i_broadcast);
        let a1 = ew;
        let p1 = add4(mul4(f1, a0), mul4(a1, i_broadcast));
        let oneminus_t = shuffle4(f, [1, 1, 1, 1]);
        let f3 = shuffle4(f, [3, 3, 3, 3]);
        out[0] = p1;
        let cnt = sub_ss(oneminus_t, f3);
        let uq = div_ss(oneminus_t, cnt);
        let evdv_lo = p2;
        let xc9 = shuffle4(uq, [0, 0, 0, 0]);
        let oneminus_u = sub4(ones, xc9);
        let t2 = mul4(oneminus_u, evdv_lo);
        let a3 = n;
        let v1 = add4(t2, mul4(a3, xc9));
        out[1] = sub4(p1, v1);
        return 0;
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perpendicular_of_x_axis() {
        let w = perpendicular_vector(&[1.0, 0.0, 0.0]);
        assert_eq!(w, [0.0, 0.0, -1.0, 0.0]);
    }

    #[test]
    fn perpendicular_of_z_axis() {
        let w = perpendicular_vector(&[0.0, 0.0, 1.0]);
        assert_eq!(w, [0.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn perpendicular_normalizes() {
        let w = perpendicular_vector(&[2.0, 1.0, 1.0]);
        let inv = 1.0f32 / 5.0f32.sqrt();
        assert!((w[0] - inv).abs() < 1e-6);
        assert!((w[2] - (-2.0 * inv)).abs() < 1e-6);
        assert_eq!(w[1], 0.0);
    }

    #[test]
    fn plane_distance_sums_in_order() {
        let mut out = [0.0; 4];
        let d = plane_signed_distance([4.0, 5.0, 6.0, 0.0], [1.0, 1.0, 1.0, 0.0], [1.0, 2.0, 3.0, 0.0], &mut out);
        // delta=(3,4,5); product=(3,8,15); ((15)+(8+3)) = 26
        assert_eq!(d, 26.0);
        assert_eq!(out, [1.0, 2.0, 3.0, 0.0]);
    }

    #[test]
    fn sign_mask_encoding() {
        // first: idx0 を 1 にした後 (-1→1, -2, 3, -4) → 負マスク = 0b1010
        // second: idx1 を 1 にした後 (5, -1→1, -6, 7) → 負マスク = 0b0100
        let out = encode_sign_masks([-1.0, -2.0, 3.0, -4.0], [5.0, -1.0, -6.0, 7.0], 0, 1);
        assert_eq!(out[0], (((0b1010u32 | 0xf8) << 4) | 0) as u8);
        assert_eq!(out[1], ((((!0b0100u32) & 7) << 4) + 1) as u8);
    }

    #[test]
    fn reciprocal_pair_scales() {
        let (out, scaled) = reciprocal_scale_pair([1.0, 1.0, 1.0, 1.0], [3.0, 5.0, 9.0, 17.0]);
        // d=(2,4,8,16), r は 1/d のニュートン補正 = ほぼ (0.5,0.25,0.125,0.0625)
        assert!((scaled[0] - 1.5).abs() < 1e-5);
        assert!((scaled[1] - 1.25).abs() < 1e-5);
        assert!((out[0] - 0.5).abs() < 1e-5);
    }
}

/// 3 成分同士の内積。
fn dot3f(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 角度算出: スケールベクトルとの内積 2 つ (b 側, a 側) を取り、
/// atan2(b側, a側) を返す。
pub fn angle_from_scaled_dots(a: [f32; 3], b: [f32; 3], scale: [f32; 3]) -> f32 {
    let f_b = dot3f(b, scale);
    let f_a = dot3f(a, scale);
    f_b.atan2(f_a)
}
