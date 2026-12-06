//! 数値計算系の下書き（多項式近似・行列・クォータニオン・量子化）。

/// 2 引数アークタンジェントの多項式近似（ledger-G345:227）。
/// `half_pi_const` は原典の読み取り専用定数スロットの値（名前つきシーム）。
/// 両方 0 のとき 0、比が 0 の分岐、係数列、象限補正の順序まで再現する。
pub fn atan2_approx(y: f32, x: f32, half_pi_const: f32) -> f32 {
    if x == 0.0 && y == 0.0 {
        return 0.0;
    }
    let mut k = 0.0f32;
    let f_ratio: f32;
    if y.abs() > x.abs() {
        f_ratio = x / y;
        if f_ratio > 0.0 {
            k = half_pi_const;
        } else if f_ratio < 0.0 {
            k = -half_pi_const;
        } else {
            return if y > 0.0 { half_pi_const } else { -half_pi_const };
        }
    } else {
        f_ratio = y / x;
        if f_ratio == 0.0 {
            return if x > 0.0 { 0.0 } else { 3.1415927 };
        }
    }
    let s = f_ratio * f_ratio;
    let mut r = 0.0208351f32 * s;
    r -= 0.085133f32;
    r *= s;
    r += 0.180141f32;
    r *= s;
    r -= 0.3302995f32;
    r *= s;
    r += 0.999866f32;
    r *= f_ratio;
    if k != 0.0 {
        r = k - r;
    }
    if y < 0.0 && x < 0.0 {
        r -= 3.1415927f32;
    }
    if y > 0.0 && x < 0.0 {
        r += 3.1415927f32;
    }
    r
}

/// 9 要素すべてにスケールを掛けて出力する（ledger-G345:233）。
pub fn scale_nine(input: &[f32; 9], scale: f32, out: &mut [f32; 9]) {
    for i in 0..9 {
        out[i] = input[i] * scale;
    }
}

/// 軸角ベクトルからクォータニオン (w, x, y, z) を作る（ledger-G345:255）。
/// `epsilon` と sin/cos は名前つきシーム。
pub fn quat_from_axis_angle_vec(
    v: [f32; 3],
    epsilon: f32,
    sin_cos: impl Fn(f32) -> (f32, f32),
) -> [f32; 4] {
    let magnitude = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    let angle_difference = magnitude;
    let (f_sin, f_cos) = sin_cos(angle_difference);
    let f_scale_abs = f_sin.abs();
    let f_scale = if f_scale_abs < epsilon {
        1.0
    } else {
        f_sin / angle_difference
    };
    [f_cos, v[0] * f_scale, v[1] * f_scale, v[2] * f_scale]
}

/// テクスチャ変換パラメータ（ledger-G345:254）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TexXform {
    /// 回転角。
    pub rotation: f32,
    /// 変換方式（0, 1, 2 で分岐、その他は行列を変更しない）。
    pub transform_method: i32,
    /// スケール係数 (x, y)。
    pub scale_factors: [f32; 2],
    /// 平行移動 (x, y)。
    pub translate: [f32; 2],
    /// 中心 (x, y)。
    pub center: [f32; 2],
    /// 変換行列（列優先 3 列 × 3 行）。
    pub matrix_cols: [[f32; 3]; 3],
    /// 変換が有効か。
    pub transform_enabled: bool,
}

impl TexXform {
    /// 方式ごとの列計算を行い、最後に有効フラグを下ろす。
    /// sin/cos は名前つきシーム。
    pub fn update_matrix(&mut self, sin_cos: impl Fn(f32) -> (f32, f32)) {
        let (f_sin, f_cos) = sin_cos(self.rotation);
        let (sx, sy) = (self.scale_factors[0], self.scale_factors[1]);
        let (tx, ty) = (self.translate[0], self.translate[1]);
        let (cx, cy) = (self.center[0], self.center[1]);
        match self.transform_method {
            0 => {
                self.matrix_cols[0] = [f_cos * sx, f_sin * sx, 0.0];
                self.matrix_cols[1] = [-f_sin * sy, f_cos * sy, 0.0];
                self.matrix_cols[2] = [
                    (f_cos * (tx - cx) + (-f_sin) * (ty - cy)) + cx,
                    f_sin * (tx - cx) + f_cos * (ty - cy) + cy,
                    1.0,
                ];
            }
            1 => {
                self.matrix_cols[0] = [f_cos * sx, -f_sin * sy, 0.0];
                self.matrix_cols[1] = [f_sin * sx, f_cos * sy, 0.0];
                self.matrix_cols[2] = [
                    (f_sin * (ty - cy) + f_cos * (-cx - tx)) * sx + cx,
                    (f_cos * (ty - cy) - f_sin * (-cx - tx)) * sy + cy,
                    1.0,
                ];
            }
            2 => {
                self.matrix_cols[0] = [f_cos * sx, -f_sin * sx, 0.0];
                self.matrix_cols[1] = [-f_sin * sy, -f_cos * sy, 0.0];
                self.matrix_cols[2] = [
                    f_sin * (1.0 - (ty + cy)) + f_cos * (tx - cx) + cx,
                    f_sin * (cx - tx) + f_cos * (1.0 - (ty + cy)) + cy,
                    1.0,
                ];
            }
            _ => {}
        }
        self.transform_enabled = false;
    }
}

/// 容量の切り上げ段階（ledger-G345:306）。
pub fn round_up_capacity(value: u32) -> u32 {
    if value < 32 {
        return 32;
    }
    if value < 64 {
        return 64;
    }
    if value < 128 {
        return 128;
    }
    if value < 255 {
        return 255;
    }
    if value < 512 {
        return 512;
    }
    if value < 1024 {
        return 1024;
    }
    value + 1
}

/// 16 ビット圧縮値の展開（ledger-G345:307）:
/// `out[i] = compressed[i] / 32767.0 * half_range + base` を要素数分繰り返す。
/// `_unused` は原典でも未使用の引数。
pub fn decompress_values(
    compressed: &[i16],
    _unused: u32,
    base: f32,
    half_range: f32,
    values: &mut [f32],
    count: usize,
) {
    for i in 0..count {
        values[i] = (compressed[i] as f64 / 32767.0 * half_range as f64 + base as f64) as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atan2_zero_and_axes() {
        let h = std::f32::consts::FRAC_PI_2;
        assert_eq!(atan2_approx(0.0, 0.0, h), 0.0);
        assert_eq!(atan2_approx(0.0, 5.0, h), 0.0);
        assert_eq!(atan2_approx(0.0, -5.0, h), 3.1415927f32);
        assert_eq!(atan2_approx(5.0, 0.0, h), h);
        assert_eq!(atan2_approx(-5.0, 0.0, h), -h);
    }

    #[test]
    fn atan2_diagonal_approx() {
        let h = std::f32::consts::FRAC_PI_2;
        let r = atan2_approx(1.0, 1.0, h);
        assert!((r - 0.7853982).abs() < 0.001, "r={r}");
        let r2 = atan2_approx(-1.0, -1.0, h);
        assert!((r2 - (-2.3561945)).abs() < 0.001, "r2={r2}");
    }

    #[test]
    fn scale_nine_literal() {
        let mut out = [0.0; 9];
        scale_nine(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0], 0.5, &mut out);
        assert_eq!(out, [0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5, 4.0, 4.5]);
    }

    #[test]
    fn quat_zero_vector() {
        let q = quat_from_axis_angle_vec([0.0, 0.0, 0.0], 1e-6, |a| a.sin_cos());
        assert_eq!(q, [1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn tex_xform_method0_identity_rotation() {
        let mut t = TexXform {
            rotation: 0.0, transform_method: 0, scale_factors: [2.0, 3.0],
            translate: [5.0, 7.0], center: [1.0, 1.0],
            matrix_cols: [[0.0; 3]; 3], transform_enabled: true,
        };
        t.update_matrix(|a| a.sin_cos());
        assert_eq!(t.matrix_cols[0], [2.0, 0.0, 0.0]);
        assert_eq!(t.matrix_cols[1], [0.0, 3.0, 0.0]);
        assert_eq!(t.matrix_cols[2], [5.0, 7.0, 1.0]);
        assert!(!t.transform_enabled);
    }

    #[test]
    fn capacity_steps() {
        assert_eq!(round_up_capacity(0), 32);
        assert_eq!(round_up_capacity(32), 64);
        assert_eq!(round_up_capacity(100), 128);
        assert_eq!(round_up_capacity(200), 255);
        assert_eq!(round_up_capacity(255), 512);
        assert_eq!(round_up_capacity(600), 1024);
        assert_eq!(round_up_capacity(1024), 1025);
        assert_eq!(round_up_capacity(5000), 5001);
    }

    #[test]
    fn decompress_literal() {
        let mut out = [0.0f32; 3];
        decompress_values(&[0, 32767, -32767], 0, 10.0, 5.0, &mut out, 3);
        assert_eq!(out, [10.0, 15.0, 5.0]);
    }
}
