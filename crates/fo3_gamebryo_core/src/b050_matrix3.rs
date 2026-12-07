//! 3x3 行列の基本計算群（バッチ点変換・逆余弦・軸角抽出・行列積）。
//!
//! 対称行列の三重対角化と固有値反復は別モジュールに置く。

/// 3成分の点。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MatrixPoint {
    /// X 成分
    pub x: f32,
    /// Y 成分
    pub y: f32,
    /// Z 成分
    pub z: f32,
}

/// 行優先の 3x3 行列。要素は `entries[行][列]`。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Matrix3Entries {
    /// 行列要素
    pub entries: [[f32; 3]; 3],
}

impl Matrix3Entries {
    /// 9 要素を行優先で作る。
    pub fn from_rows(rows: [[f32; 3]; 3]) -> Self {
        Self { entries: rows }
    }
    /// 単位行列。
    pub fn identity() -> Self {
        Self { entries: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] }
    }
    /// 通常の行列積。`product[row][col] = self[row][0]*other[0][col] + self[row][1]*other[1][col] + self[row][2]*other[2][col]` の順で計算する。
    pub fn multiply(&self, other: &Self) -> Self {
        let mut product = Self::default();
        for col in 0..3 {
            for row in 0..3 {
                product.entries[row][col] = self.entries[row][0] * other.entries[0][col]
                    + self.entries[row][1] * other.entries[1][col]
                    + self.entries[row][2] * other.entries[2][col];
            }
        }
        product
    }
    /// 左側を転置してから掛ける積。
    /// 各要素は `product[a][b] = self[0][a]*other[0][b] + self[1][a]*other[1][b] + self[2][a]*other[2][b]`。
    pub fn multiply_transposed_left(&self, other: &Self) -> Self {
        let mut product = Self::default();
        for a in 0..3 {
            for b in 0..3 {
                product.entries[a][b] = self.entries[0][a] * other.entries[0][b]
                    + self.entries[1][a] * other.entries[1][b]
                    + self.entries[2][a] * other.entries[2][b];
            }
        }
        product
    }
}

/// 行列と平行移動で点列を一括変換する。要素ごとの式と評価順は台帳トレースの通り。
pub fn transform_points_batch(
    matrix: &[f32; 9],
    translation: &[f32; 3],
    source: &[MatrixPoint],
    destination: &mut [MatrixPoint],
) {
    for i in 0..source.len() {
        destination[i].x = matrix[0] * source[i].x + translation[0] + matrix[1] * source[i].y + source[i].z * matrix[2];
        destination[i].y = matrix[3] * source[i].x + translation[1] + matrix[4] * source[i].y + matrix[5] * source[i].z;
        destination[i].z = matrix[6] * source[i].x + translation[2] + source[i].y * matrix[7] + matrix[8] * source[i].z;
    }
}

/// 範囲外を端値へ寄せる逆余弦。-1 以下では円周率、1 以上では 0 を返す。
pub fn acos_clamped(value: f32) -> f32 {
    if -1.0 < value {
        if value < 1.0 {
            value.acos()
        } else {
            0.0
        }
    } else {
        std::f32::consts::PI
    }
}

/// 範囲外を ±1.5707964 へ寄せる逆正弦。
pub fn asin_clamped_half_pi(value: f32) -> f32 {
    if -1.0 < value {
        if value < 1.0 {
            value.asin()
        } else {
            1.5707964
        }
    } else {
        -1.5707964
    }
}

/// 回転行列から軸と角を取り出す。戻り値は (角, 軸X, 軸Y, 軸Z)。
/// 軸候補の長さが 1e-6 より大きい場合は正規化して終わり、小さい場合は
/// 角が 1.0 より大きいときに限り対角要素からの軸候補と符号反転の試行を行う。
pub fn get_axis_angle(m: &Matrix3Entries) -> (f32, f32, f32, f32) {
    let e = &m.entries;
    let trace = e[0][0] + e[1][1] + e[2][2];
    let c = (trace - 1.0) * 0.5;
    let angle = acos_clamped(c);
    let mut ax = e[1][2] - e[2][1];
    let mut ay = e[2][0] - e[0][2];
    let mut az = e[0][1] - e[1][0];
    let len = (ax * ax + ay * ay + az * az).sqrt();
    if len > 1e-6 {
        let inv = 1.0 / len;
        ax *= inv;
        ay *= inv;
        az *= inv;
        return (angle, ax, ay, az);
    }
    if angle > 1.0 {
        ax = ((e[0][0] + 1.0) * 0.5).sqrt();
        ay = ((e[1][1] + 1.0) * 0.5).sqrt();
        az = ((e[2][2] + 1.0) * 0.5).sqrt();
        // 符号の試行: そのまま、Z 反転、Y 反転の順に残差の二乗和が 1e-6 未満になるか調べる。
        for attempt in 0..3 {
            if attempt == 1 {
                az = -az;
            } else if attempt == 2 {
                ay = -ay;
            }
            let t1 = (ax * e[0][0] + e[0][1] * ay) + e[0][2] * az - ax;
            let t2 = (e[1][0] * ax + e[1][1] * ay) + e[1][2] * az - ay;
            let t3 = (e[2][0] * ax + e[2][1] * ay) + e[2][2] * az - az;
            let s = t1 * t1 + t2 * t2 + t3 * t3;
            if s < 1e-6 {
                return (angle, ax, ay, az);
            }
        }
        (angle, ax, ay, az)
    } else {
        (angle, 1.0, 0.0, 0.0)
    }
}

/// 絶対値が閾値以下の要素を 0 にする。閾値は外部グローバル由来のため名前つきシームとして引数で受ける。
pub fn zero_small_values_with_threshold(m: &mut Matrix3Entries, threshold: f64) {
    for row in m.entries.iter_mut() {
        for value in row.iter_mut() {
            let mag = (*value as f64).abs() as f32;
            if (mag as f64) <= threshold && *value != 0.0 {
                *value = 0.0;
            }
        }
    }
}

/// 多項式近似による二引数の逆正接。引数順は (y, x)。
/// 係数・象限補正・早期リターンの順序まで正典の近似式をそのまま再現する。
/// 半円周率の値は正典ファイル内に定義された 1.5707964 を使う。
fn polynomial_atan2(y: f32, x: f32) -> f32 {
    const HALF_PI: f32 = 1.5707964;
    const PI: f32 = 3.1415927;
    if x == 0.0 && y == 0.0 {
        return 0.0;
    }
    let mut k = 0.0f32;
    let ratio;
    if y.abs() > x.abs() {
        ratio = x / y;
        if ratio > 0.0 {
            k = HALF_PI;
        } else if ratio < 0.0 {
            k = -HALF_PI;
        } else {
            return if y > 0.0 { HALF_PI } else { -HALF_PI };
        }
    } else {
        ratio = y / x;
        if ratio == 0.0 {
            return if x > 0.0 { 0.0 } else { PI };
        }
    }
    let s = ratio * ratio;
    let mut r = 0.0208351 * s;
    r -= 0.085133;
    r *= s;
    r += 0.180141;
    r *= s;
    r -= 0.3302995;
    r *= s;
    r += 0.999866;
    r *= ratio;
    if k != 0.0 {
        r = k - r;
    }
    if y < 0.0 && x < 0.0 {
        r -= 3.1415927;
    }
    if y > 0.0 && x < 0.0 {
        r += 3.1415927;
    }
    r
}

/// C の `%g` 変換。有効数字6桁で丸め、丸め後の10進指数が -4 未満または
/// 6 以上の場合は指数表記、それ以外は固定小数点表記にし、いずれも
/// 末尾の 0 と小数点を落とす。
fn format_g(value: f32) -> String {
    fn strip_trailing_zeros(text: &str) -> String {
        if text.contains('.') {
            text.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            text.to_string()
        }
    }
    let v = value as f64;
    if v.is_nan() {
        return "nan".to_string();
    }
    if v.is_infinite() {
        return if v > 0.0 { "inf".to_string() } else { "-inf".to_string() };
    }
    if v == 0.0 {
        return if v.is_sign_negative() { "-0".to_string() } else { "0".to_string() };
    }
    let scientific = format!("{:.5e}", v);
    let e_pos = scientific.find('e').expect("scientific notation contains e");
    let exponent: i32 = scientific[e_pos + 1..].parse().expect("exponent parses");
    if exponent < -4 || exponent >= 6 {
        let mantissa = strip_trailing_zeros(&scientific[..e_pos]);
        let sign = if exponent < 0 { "-" } else { "+" };
        format!("{}e{}{:02}", mantissa, sign, exponent.abs())
    } else {
        let precision = (5 - exponent) as usize;
        strip_trailing_zeros(&format!("{:.*}", precision, v))
    }
}

/// 行列を名前つき文字列へ整形する。書式は `%s = ((%g,%g,%g),(%g,%g,%g),(%g,%g,%g))` 相当。
/// 各要素は C の %g 変換（有効数字6桁）で整形する。
pub fn matrix_to_string(name: &str, m: &Matrix3Entries) -> String {
    fn g(v: f32) -> String {
        format_g(v)
    }
    let e = &m.entries;
    format!(
        "{} = (({},{},{}),({},{},{}),({},{},{}))",
        name,
        g(e[0][0]), g(e[0][1]), g(e[0][2]),
        g(e[1][0]), g(e[1][1]), g(e[1][2]),
        g(e[2][0]), g(e[2][1]), g(e[2][2])
    )
}

/// オイラー角への分解。戻り値は (成功か, X角, Y角, Z角)。
/// Y 角が ±1.5707964 の端に達した場合は失敗を返し、Z 角を 0 に固定する。
pub fn decompose_to_euler_angles(m: &Matrix3Entries) -> (bool, f32, f32, f32) {
    let e = &m.entries;
    let y_angle = -asin_clamped_half_pi(e[0][2]);
    if y_angle < 1.5707964 {
        if y_angle > -1.5707964 {
            let x_angle = -polynomial_atan2(-e[1][2], e[2][2]);
            let z_angle = -polynomial_atan2(-e[0][1], e[0][0]);
            (true, x_angle, y_angle, z_angle)
        } else {
            let rm_y = polynomial_atan2(e[1][0], e[1][1]);
            let z_angle = 0.0f32;
            let x_angle = rm_y - z_angle;
            (false, x_angle, y_angle, z_angle)
        }
    } else {
        let rp_y = polynomial_atan2(e[1][0], e[1][1]);
        let z_angle = 0.0f32;
        let x_angle = z_angle - rp_y;
        (false, x_angle, y_angle, z_angle)
    }
}

/// X・Y・Z の順に各軸回転を作り、X * (Y * Z) の順で合成する（角度引数の順は X, Y, Z）。
pub fn make_euler_xyz(x_angle: f32, y_angle: f32, z_angle: f32) -> Matrix3Entries {
    let (s, c) = x_angle.sin_cos();
    let x = Matrix3Entries::from_rows([[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]]);
    let (s, c) = y_angle.sin_cos();
    let y = Matrix3Entries::from_rows([[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]]);
    let (s, c) = z_angle.sin_cos();
    let z = Matrix3Entries::from_rows([[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]]);
    x.multiply(&y.multiply(&z))
}

/// 第2角で X 回転、第3角で Y 回転、第1角で Z 回転を作り、Z * (X * Y) の順で合成する。
pub fn make_euler_zxy(angle1: f32, angle2: f32, angle3: f32) -> Matrix3Entries {
    let (s, c) = angle2.sin_cos();
    let x = Matrix3Entries::from_rows([[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]]);
    let (s, c) = angle3.sin_cos();
    let y = Matrix3Entries::from_rows([[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]]);
    let (s, c) = angle1.sin_cos();
    let z = Matrix3Entries::from_rows([[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]]);
    z.multiply(&x.multiply(&y))
}

/// 引数順 (Z角, Y角, X角) で各軸回転を作り、Z * (Y * X) の順で合成する。
pub fn make_euler_zyx(z_angle: f32, y_angle: f32, x_angle: f32) -> Matrix3Entries {
    let (s, c) = x_angle.sin_cos();
    let x = Matrix3Entries::from_rows([[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]]);
    let (s, c) = y_angle.sin_cos();
    let y = Matrix3Entries::from_rows([[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]]);
    let (s, c) = z_angle.sin_cos();
    let z = Matrix3Entries::from_rows([[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]]);
    z.multiply(&y.multiply(&x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_transform_identity_plus_translation() {
        let src = [MatrixPoint { x: 1.0, y: 2.0, z: 3.0 }];
        let mut dst = [MatrixPoint::default()];
        transform_points_batch(&[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], &[10.0, 20.0, 30.0], &src, &mut dst);
        assert_eq!(dst[0], MatrixPoint { x: 11.0, y: 22.0, z: 33.0 });
    }

    #[test]
    fn acos_clamped_ends() {
        assert_eq!(acos_clamped(1.0), 0.0);
        assert_eq!(acos_clamped(2.0), 0.0);
        assert!((acos_clamped(-1.0) - std::f32::consts::PI).abs() < 1e-6);
        assert!((acos_clamped(0.0) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }

    #[test]
    fn axis_angle_identity() {
        let (angle, ax, ay, az) = get_axis_angle(&Matrix3Entries::identity());
        assert_eq!(angle, 0.0);
        assert_eq!((ax, ay, az), (1.0, 0.0, 0.0));
    }

    #[test]
    fn transposed_left_multiply_identity() {
        let a = Matrix3Entries::from_rows([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]]);
        assert_eq!(a.multiply_transposed_left(&Matrix3Entries::identity()).entries[0][1], 4.0);
    }

    #[test]
    fn euler_identity_and_decompose() {
        let m = make_euler_zyx(0.0, 0.0, 0.0);
        assert_eq!(m, Matrix3Entries::identity());
        let (ok, x, y, z) = decompose_to_euler_angles(&m);
        assert!(ok);
        assert_eq!((x, y, z), (0.0, 0.0, 0.0));
    }

    #[test]
    fn to_string_percent_g_examples() {
        let m = Matrix3Entries::from_rows([[1234567.0, 0.00001, 0.0001], [0.5, -0.0, 100000.0], [999999.0, 1.5, -2.25]]);
        assert_eq!(
            matrix_to_string("M", &m),
            "M = ((1.23457e+06,1e-05,0.0001),(0.5,-0,100000),(999999,1.5,-2.25))"
        );
    }

    #[test]
    fn polynomial_atan2_special_cases() {
        assert_eq!(polynomial_atan2(0.0, 0.0), 0.0);
        assert_eq!(polynomial_atan2(1.0, 0.0), 1.5707964);
        assert_eq!(polynomial_atan2(-1.0, 0.0), -1.5707964);
        assert_eq!(polynomial_atan2(0.0, 1.0), 0.0);
        assert_eq!(polynomial_atan2(0.0, -1.0), 3.1415927);
        // 近似式の象限補正: 第3象限は -π 側へ寄る。
        let third = polynomial_atan2(-1.0, -1.0);
        assert!(third < -2.3 && third > -3.1415927, "third quadrant: {third}");
    }

    #[test]
    fn to_string_format() {
        assert_eq!(matrix_to_string("M", &Matrix3Entries::identity()), "M = ((1,0,0),(0,1,0),(0,0,1))");
    }
}
