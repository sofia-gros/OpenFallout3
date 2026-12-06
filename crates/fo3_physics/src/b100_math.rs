//! B100: 具体計算の数学関数群（四元数→行列、基底構築、スケール等）。
//! いずれも台帳トレースの代入順序そのままで書いた純粋計算である。

/// Vec4 相当。
pub type V4 = [f32; 4];

/// 外積（w は 0.0）。00938610 / 009378d0 の setCross 要素の再現。
pub fn set_cross(a: V4, b: V4) -> V4 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}

/// normalize3 の倍率要素: 長さ二乗が 0 でなければ 1/sqrt(l2)、そうでなければ 0。
pub fn normalize3_factor(v: V4) -> f32 {
    let l2 = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    if l2 != 0.0 {
        1.0 / l2.sqrt()
    } else {
        0.0
    }
}

/// normalize3: xyz に倍率を掛ける（w は不変。元実装の mul4 相当として w も含めない
/// 3要素正規化のトレースに従い xyz のみ対象）。
pub fn normalize3(v: &mut V4) {
    let f = normalize3_factor(*v);
    v[0] *= f;
    v[1] *= f;
    v[2] *= f;
}

/// 直交ベクトル生成（calculatePerpendicularVector 要素の再現）。
/// 最も小さい絶対値成分の軸を min とし、残り2軸で成分を入れ替えて符号反転する。
pub fn calculate_perpendicular_vector(vector_in: V4) -> V4 {
    let mut min = 0usize;
    let mut ok1 = 1usize;
    let mut ok2 = 2usize;
    let mut a0 = vector_in[0].abs();
    let a1 = vector_in[1].abs();
    let a2 = vector_in[2].abs();
    if a1 < a0 {
        ok1 = 0;
        min = 1;
        a0 = a1;
    }
    if a2 < a0 {
        ok2 = min;
        min = 2;
    }
    let _ = min;
    let mut out = [0.0f32; 4];
    out[ok1] = vector_in[ok2];
    out[ok2] = -vector_in[ok1];
    out
}

/// VA 00924b40: 四元数 q から回転行列（12要素、列優先）を作る。代入順はトレース通り。
pub fn quat_to_matrix(q: &[f32; 4]) -> [f32; 12] {
    let x2 = q[0] + q[0];
    let y2 = q[1] + q[1];
    let z2 = q[2] + q[2];
    let xx = q[0] * x2;
    let xy = q[0] * y2;
    let xz = q[0] * z2;
    let yy = q[1] * y2;
    let yz = q[1] * z2;
    let zz = q[2] * z2;
    let wx = q[3] * x2;
    let wy = q[3] * y2;
    let wz = q[3] * z2;
    let mut m = [0.0f32; 12];
    m[0] = 1.0 - (yy + zz);
    m[1] = xy + wz;
    m[2] = xz - wy;
    m[3] = 0.0;
    m[4] = xy - wz;
    m[5] = 1.0 - (xx + zz);
    m[6] = yz + wx;
    m[7] = 0.0;
    m[8] = xz + wy;
    m[9] = yz - wx;
    m[10] = 1.0 - (xx + yy);
    m[11] = 0.0;
    m
}

/// VA 00924ed0: 4x4 行列の各行を xyz＋0 で出力し、最後の要素を 1.0 にする。
/// row は 4行×4列（行内4要素目 [3] は使われない）。
pub fn matrix_rows_to_out(rows: &[[f32; 4]; 4]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for i in 0..4 {
        out[i * 4] = rows[i][0];
        out[i * 4 + 1] = rows[i][1];
        out[i * 4 + 2] = rows[i][2];
        out[i * 4 + 3] = 0.0;
    }
    out[15] = 1.0;
    out
}

/// VA 00924f40: 変換の各列を SetXYZ（xyz コピー＋w=0）で取り込み、列3の w を 1.0 にする。
pub fn matrix_from_transform_columns(cols: &[V4; 4]) -> [V4; 4] {
    let mut out = [[0.0f32; 4]; 4];
    for i in 0..4 {
        out[i] = [cols[i][0], cols[i][1], cols[i][2], 0.0];
    }
    out[3][3] = 1.0;
    out
}

/// VA 00924fa0: 16要素のいずれかが非有限（指数部全1）なら out=0 で即時返却、
/// そうでなければ out=1。戻り値は書き込んだ値。
pub fn matrix_all_finite_flag(m: &[f32; 16]) -> u8 {
    for i in 0..16 {
        let u = m[i].to_bits();
        if (u & 0x7f80_0000) == 0x7f80_0000 {
            return 0;
        }
    }
    1
}

/// VA 00930d80: スケール適用。対象が None でなく係数が 1.0 でない場合のみ、
/// オフセット 0x14..0x17 と 0x24..0x27 の要素へ係数を掛ける。
pub fn apply_scale(param_1: f32, param_2: Option<&mut [f32]>) {
    if let Some(p) = param_2 {
        if param_1 != 1.0 {
            p[0x14] *= param_1;
            p[0x15] *= param_1;
            p[0x16] *= param_1;
            p[0x17] *= param_1;
            let s = param_1;
            p[0x24] *= s;
            p[0x25] *= s;
            p[0x26] = s * p[0x26];
            p[0x27] = s * p[0x27];
        }
    }
}

/// 変換（列×4＋平行移動）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transform {
    /// 列0..2 と平行移動。
    pub cols: [V4; 4],
}

/// Transform を16要素配列へ平坦化する（列×4）。
pub fn transform_to_m16(t: &Transform) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for i in 0..4 {
        out[i * 4..i * 4 + 4].copy_from_slice(&t.cols[i]);
    }
    out
}

/// VA 00930820: ヒンジデータの基底構築。
/// 戻り値は (transformA, transformB)。
pub fn hinge_basis(pivot_a: V4, pivot_b: V4, axis_a: V4, axis_b: V4) -> (Transform, Transform) {
    let mut ta = Transform::default();
    let mut tb = Transform::default();
    ta.cols[3] = pivot_a;
    tb.cols[3] = pivot_b;
    // A 側基底
    ta.cols[0] = axis_a;
    normalize3(&mut ta.cols[0]);
    let perp = calculate_perpendicular_vector(ta.cols[0]);
    ta.cols[1] = perp;
    normalize3(&mut ta.cols[1]);
    ta.cols[2] = set_cross(ta.cols[0], ta.cols[1]);
    // B 側基底
    tb.cols[0] = axis_b;
    normalize3(&mut tb.cols[0]);
    let perp_b = calculate_perpendicular_vector(tb.cols[0]);
    tb.cols[1] = perp_b;
    normalize3(&mut tb.cols[1]);
    tb.cols[2] = set_cross(tb.cols[0], tb.cols[1]);
    (ta, tb)
}

/// VA 0092afc0: 制限ヒンジデータの基底構築（直交軸が引数で与えられる版）。
pub fn limited_hinge_basis(
    pivot_a: V4,
    pivot_b: V4,
    axis_a: V4,
    axis_b: V4,
    axis_a_perp: V4,
    axis_b_perp: V4,
) -> (Transform, Transform) {
    let mut ta = Transform::default();
    let mut tb = Transform::default();
    ta.cols[0] = axis_a;
    normalize3(&mut ta.cols[0]);
    ta.cols[1] = axis_a_perp;
    normalize3(&mut ta.cols[1]);
    ta.cols[2] = set_cross(ta.cols[0], ta.cols[1]);
    ta.cols[3] = pivot_a;
    tb.cols[0] = axis_b;
    normalize3(&mut tb.cols[0]);
    tb.cols[1] = axis_b_perp;
    normalize3(&mut tb.cols[1]);
    tb.cols[2] = set_cross(tb.cols[0], tb.cols[1]);
    tb.cols[3] = pivot_b;
    (ta, tb)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quat_identity_gives_identity_matrix() {
        let m = quat_to_matrix(&[0.0, 0.0, 0.0, 1.0]);
        assert_eq!(
            m,
            [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]
        );
    }

    #[test]
    fn quat_z90() {
        // z軸90度回転: q = (0,0,sin45,cos45)
        let s = std::f32::consts::FRAC_1_SQRT_2;
        let m = quat_to_matrix(&[0.0, 0.0, s, s]);
        assert!((m[0] - 0.0).abs() < 1e-6);
        assert!((m[1] - 1.0).abs() < 1e-6);
        assert!((m[4] + 1.0).abs() < 1e-6);
        assert!((m[5] - 0.0).abs() < 1e-6);
        assert!((m[10] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn rows_to_out_sets_last() {
        let rows = [[1.0, 2.0, 3.0, 9.0]; 4];
        let out = matrix_rows_to_out(&rows);
        assert_eq!(out[0], 1.0);
        assert_eq!(out[3], 0.0);
        assert_eq!(out[15], 1.0);
    }

    #[test]
    fn finite_flag() {
        let mut m = [1.0f32; 16];
        assert_eq!(matrix_all_finite_flag(&m), 1);
        m[5] = f32::INFINITY;
        assert_eq!(matrix_all_finite_flag(&m), 0);
        m[5] = f32::NAN;
        assert_eq!(matrix_all_finite_flag(&m), 0);
    }

    #[test]
    fn scale_only_target_offsets() {
        let mut p = vec![1.0f32; 0x28];
        apply_scale(2.0, Some(&mut p));
        assert_eq!(p[0x14], 2.0);
        assert_eq!(p[0x27], 2.0);
        assert_eq!(p[0x00], 1.0);
        apply_scale(1.0, Some(&mut p));
        assert_eq!(p[0x14], 2.0);
        apply_scale(3.0, None);
    }

    #[test]
    fn cross_and_perp() {
        assert_eq!(
            set_cross([1.0, 0.0, 0.0, 5.0], [0.0, 1.0, 0.0, 6.0]),
            [0.0, 0.0, 1.0, 0.0]
        );
        // x軸が最小でない場合: v=(1,0,0) → a0=1,a1=0 → ok1=0,min=1,a0=0; a2=0 は a0 未満でない
        let perp = calculate_perpendicular_vector([1.0, 0.0, 0.0, 0.0]);
        assert_eq!(perp, [0.0, 0.0, -1.0, 0.0]);
    }

    #[test]
    fn hinge_basis_orthonormal_for_unit_axis() {
        let (ta, _tb) = hinge_basis(
            [1.0, 2.0, 3.0, 0.0],
            [0.0; 4],
            [0.0, 0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0, 0.0],
        );
        assert_eq!(ta.cols[3], [1.0, 2.0, 3.0, 0.0]);
        assert_eq!(ta.cols[0], [0.0, 0.0, 1.0, 0.0]);
        // 基底の直交性: col2 = col0 × col1
        assert_eq!(ta.cols[2], set_cross(ta.cols[0], ta.cols[1]));
    }
}
