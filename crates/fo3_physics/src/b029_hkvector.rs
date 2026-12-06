//! 4 成分ベクトルとキャラクタコントローラ周辺の計算モデル（下書き）。
//!
//! 有限チェック・行列変換・ベクトル減算・地形レイキャスト走査を
//! 台帳トレースの計算順序そのままにモデル化する。
//! 形状やレイキャストは名前つきシームとして渡す。

/// 浮動小数列の有限チェック: 指定個数の各要素について指数ビットが
/// 0x7f800000 と一致したら（無限大/NaN）false を書き、そうでなければ
/// 最後まで走査して true を書く。
pub fn check_floats_finite(values: &[f32], count: usize) -> bool {
    for i in 0..count {
        let v = values[i];
        let bits = v.to_bits() as i32;
        if (bits & 0x7f80_0000) == 0x7f80_0000 {
            return false;
        }
    }
    true
}

/// 3 成分版の有限チェック（ラッパ）。
pub fn check_vector3_finite(values: &[f32; 3]) -> bool {
    check_floats_finite(values, 3)
}

/// 行変換: 結果 = vy*行1 + vx*行0 + vz*行2（加算順はトレースどおり）。
pub fn transform_vector_by_rows(rows: &[[f32; 4]; 3], v: [f32; 4]) -> [f32; 4] {
    let mut r = [0.0f32; 4];
    for i in 0..4 {
        r[i] = v[1] * rows[1][i];
        r[i] += v[0] * rows[0][i];
        r[i] += v[2] * rows[2][i];
    }
    r
}

/// 行列（float 列）によるベクトル変換: y 成分×第 2 行、x 成分×第 1 行を
/// 加え、最後に z 成分×第 3 行を加える。
pub fn transform_vector_by_matrix_floats(matrix: &[f32; 12], v: [f32; 4]) -> [f32; 4] {
    let mut result = [0.0f32; 4];
    for i in 0..4 {
        result[i] = v[1] * matrix[4 + i] + v[0] * matrix[i];
        result[i] += v[2] * matrix[8 + i];
    }
    result
}

/// シャッフル（4 成分の並べ替え）: 添字列で成分を選ぶ。
fn shuffle4(v: [f32; 4], idx: [usize; 4]) -> [f32; 4] {
    [v[idx[0]], v[idx[1]], v[idx[2]], v[idx[3]]]
}

/// 逆行列変換: ベクトルから平行移動列を引き、行列の転置相当の
/// シャッフル合成で回転を適用する。
/// 列 c0, c1, c2 と平行移動列 c3 を持つ行列に対する計算。
pub fn transform_point_by_inverse_matrix(
    c0: [f32; 4],
    c1: [f32; 4],
    c2: [f32; 4],
    c3: [f32; 4],
    vector: [f32; 4],
) -> [f32; 4] {
    let mut delta = [0.0f32; 4];
    for i in 0..4 {
        delta[i] = vector[i] - c3[i];
    }
    let (mut a0, mut a1, a2_init) = (c0, c1, c2);
    // unpacklo / unpackhi 相当
    let tmp0 = [a0[0], a1[0], a0[1], a1[1]];
    let tmp1 = [a0[2], a1[2], a0[3], a1[3]];
    a0 = [tmp0[0], tmp0[1], a2_init[0], a2_init[1]]; // movelh(tmp0, c2)
    let movehl = [tmp0[2], tmp0[3], a0[2], a0[3]]; // movehl(a0, tmp0)
    // shuffle 0xd4: 前半は movehl から、後半は c2 から選ぶ
    a1 = [movehl[0], movehl[1], a2_init[1], a2_init[3]];
    // shuffle 0xe4: 前半は tmp1 から、後半は c2 から選ぶ
    let a2 = [tmp1[0], tmp1[1], a2_init[2], a2_init[3]];
    let x = shuffle4(delta, [0, 0, 0, 0]);
    let y = shuffle4(delta, [1, 1, 1, 1]);
    let z = shuffle4(delta, [2, 2, 2, 2]);
    let mut out = [0.0f32; 4];
    for i in 0..4 {
        out[i] = y[i] * a1[i] + x[i] * a0[i] + a2[i] * z[i];
    }
    out
}

/// ベクトル減算: 基準ベクトル（シームで選択）から変換結果を引き、
/// 4 成分すべてを返す。元ベクトル源が存在する場合は取得シームを
/// 前後に呼ぶ。
pub fn subtract_vectors(
    base_matrix_rows: &[[f32; 4]; 3],
    local_vector: [f32; 4],
    default_vector: [f32; 4],
    source_vector: Option<[f32; 4]>,
    acquire_seam: &dyn Fn(),
) -> [f32; 4] {
    let transformed = transform_vector_by_rows(base_matrix_rows, local_vector);
    let mut vec = default_vector;
    if let Some(src) = source_vector {
        acquire_seam();
        vec = src;
        acquire_seam();
    }
    let mut out = [0.0f32; 4];
    for i in 0..4 {
        out[i] = vec[i] - transformed[i];
    }
    out
}

/// レイキャスト対象から除外する形状フラグ（下位 7 ビット）。
pub const SKIP_FLAG_TYPES: [u32; 15] = [4, 5, 6, 7, 8, 10, 11, 12, 16, 17, 22, 23, 24, 29, 30];
/// レイキャスト対象とする形状種別。
pub const CAST_SHAPE_TYPES: [u32; 3] = [9, 7, 11];

/// レイキャスト 1 回分の入力モデル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CastSweep {
    /// 開始点 z の累積オフセット。
    pub from_z_offset: f32,
    /// 終了点 z の累積オフセット。
    pub to_z_offset: f32,
    /// ヒット割合（1.0 未満でヒット）。
    pub fraction: f32,
    /// 面添字。
    pub face_index: i32,
    /// 形状キー先頭。
    pub shape_key0: u32,
    /// フラグ 40。
    pub flag40: u32,
}

/// 地面チェック走査の中核: 形状列を走査し、除外フラグ・種別フィルタを
/// 通った形状について、前方向へ最大 3 回（毎回 z へ進み量を加える）
/// レイキャストシームを試し、ヒットが無ければ逆方向へ最大 3 回試す。
/// いずれかで割合 1.0 未満なら true。
/// 部分着地: 変換シーム（開始/終了点の構築）は呼び出し側の前処理とし、
/// 本関数は走査と試行の順序を担う。
pub fn ground_check_sweep(
    shapes: &[(u32, u32)], // (フラグ, 形状種別)
    advance: f32,
    raycast: &mut dyn FnMut(&mut CastSweep, bool) -> f32,
) -> bool {
    for &(flags, shape_type) in shapes {
        if SKIP_FLAG_TYPES.contains(&(flags & 0x7f)) {
            continue;
        }
        if !CAST_SHAPE_TYPES.contains(&shape_type) {
            continue;
        }
        let mut hit = false;
        let mut sweep = CastSweep::default();
        let mut j = 0u32;
        loop {
            sweep.fraction = 1.0;
            sweep.from_z_offset += advance;
            sweep.to_z_offset += advance;
            sweep.face_index = -1;
            sweep.shape_key0 = u32::MAX;
            sweep.flag40 = 0;
            sweep.fraction = raycast(&mut sweep, false);
            if sweep.fraction < 1.0 {
                hit = true;
                break;
            }
            j += 1;
            if j >= 3 {
                break;
            }
        }
        if !hit {
            for _ in 0..3 {
                sweep.fraction = 1.0;
                sweep.from_z_offset += advance;
                sweep.to_z_offset += advance;
                sweep.face_index = -1;
                sweep.shape_key0 = u32::MAX;
                sweep.flag40 = 0;
                sweep.fraction = raycast(&mut sweep, true);
                if sweep.fraction < 1.0 {
                    return true;
                }
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finite_check_detects_inf_and_nan() {
        assert!(check_floats_finite(&[1.0, -2.0, 3.0], 3));
        assert!(!check_floats_finite(&[1.0, f32::INFINITY], 2));
        assert!(!check_floats_finite(&[f32::NAN], 1));
        assert!(check_vector3_finite(&[0.0, 1.0, 2.0]));
        assert!(!check_vector3_finite(&[0.0, f32::NEG_INFINITY, 2.0]));
    }

    #[test]
    fn transform_by_rows_identity_and_scale() {
        let ident = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
        assert_eq!(transform_vector_by_rows(&ident, [1.0, 2.0, 3.0, 9.0]), [1.0, 2.0, 3.0, 0.0]);
        let scaled = [[2.0, 0.0, 0.0, 0.0], [0.0, 3.0, 0.0, 0.0], [0.0, 0.0, 4.0, 0.0]];
        assert_eq!(transform_vector_by_rows(&scaled, [1.0, 1.0, 1.0, 0.0]), [2.0, 3.0, 4.0, 0.0]);
    }

    #[test]
    fn transform_by_matrix_floats_matches_rows() {
        let m: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        assert_eq!(transform_vector_by_matrix_floats(&m, [5.0, 6.0, 7.0, 1.0]), [5.0, 6.0, 7.0, 0.0]);
    }

    #[test]
    fn inverse_matrix_transform_identity() {
        let out = transform_point_by_inverse_matrix(
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [10.0, 20.0, 30.0, 0.0],
            [11.0, 22.0, 33.0, 0.0],
        );
        assert_eq!(out, [1.0, 2.0, 3.0, 0.0]);
    }

    #[test]
    fn subtract_vectors_uses_source_when_present() {
        let ident = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]];
        let out = subtract_vectors(&ident, [1.0, 1.0, 1.0, 0.0], [9.0, 9.0, 9.0, 9.0], None, &|| {});
        assert_eq!(out, [8.0, 8.0, 8.0, 9.0]);
        let out2 = subtract_vectors(&ident, [1.0, 1.0, 1.0, 0.0], [9.0, 9.0, 9.0, 9.0], Some([5.0, 5.0, 5.0, 5.0]), &|| {});
        assert_eq!(out2, [4.0, 4.0, 4.0, 5.0]);
    }

    #[test]
    fn ground_sweep_filters_and_retries() {
        let shapes = [(4u32, 9u32), (0, 5), (0, 9)];
        let mut calls = 0;
        let hit = ground_check_sweep(&shapes, 0.25, &mut |s, _rev| {
            calls += 1;
            if calls == 4 {
                0.5
            } else {
                s.fraction
            }
        });
        assert!(hit);
        assert_eq!(calls, 4);
        let no_hit = ground_check_sweep(&shapes, 0.25, &mut |_, _| 1.0);
        assert!(!no_hit);
    }
}
