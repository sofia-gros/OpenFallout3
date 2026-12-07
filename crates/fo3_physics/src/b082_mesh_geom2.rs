//! Havok メッシュ幾何の計算核その 2（バンドル B082、下書き）。
//!
//! 点群の変換境界、四面体体積、2 次元変換行列の構築、支持キャスト判定、
//! フレーム照会の結果選択を扱う。外部行列オブジェクトへの適用はシーム。

use crate::b082_mesh_geom::{component_add, component_max, component_min, component_scale, component_sub, dot3, Vec4};

/// 四面体の 6 倍体積（符号つきスカラー三重積）。
pub fn tetrahedron_volume6(v0: Vec4, v1: Vec4, v2: Vec4, v3: Vec4) -> f32 {
    let a = component_sub(v0, v3);
    let b = component_sub(v1, v3);
    let c = component_sub(v2, v3);
    let cross = [
        b[1] * c[2] - b[2] * c[1],
        b[2] * c[0] - b[0] * c[2],
        b[0] * c[1] - b[1] * c[0],
        0.0,
    ];
    dot3(a, cross)
}

/// 変換境界の計算結果。
pub struct TransformedBounds {
    /// 最小点。
    pub min: Vec4,
    /// 最大点。
    pub max: Vec4,
    /// 範囲 (max - min)。
    pub size: Vec4,
    /// 正方向フラグの保存値。
    pub positive_flag: bool,
    /// ワーク行列の主要値 (範囲で割ったスケールとオフセット)。
    pub work: [f32; 4],
}

/// 点群へ 4 列行列を適用し、境界とワーク値を求める。
///
/// 各点は stride バイト間隔で並び、stride が 16 以上の場合だけ 4 成分目を読む。
/// 変換後に最小・最大を集め、軸ごとの広がりが `expand_eps` 未満なら
/// その軸を前後に eps ずつ広げる。`equalize` が有効なら大きい方の軸に合わせて
/// 小さい方の軸を `(差 * pad_ratio)` ずつ広げ、小さい方の範囲を大きい方へ
/// 直接そろえる。ワーク値は範囲 = `range_base - flag * 2`（flag は 0.0 / 1.0）
/// から作る。最後に、ワーク値の適用シーム、下位オブジェクトへの適用シーム、
/// 再構築シーム（引数 1）を順に呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn transformed_point_bounds(
    points: &[f32],
    stride_bytes: usize,
    matrix: &[Vec4; 4],
    expand_eps: f64,
    pad_ratio: f64,
    hi_init: f32,
    lo_init: f32,
    w_init: f32,
    equalize: bool,
    positive: bool,
    range_base: f32,
    apply: &mut dyn FnMut([f32; 4]),
    sub_apply: &mut dyn FnMut(),
    rebuild: &mut dyn FnMut(i32),
) -> TransformedBounds {
    let mut mn = [hi_init, hi_init, hi_init, w_init];
    let mut fa = [lo_init, lo_init, lo_init, w_init];
    let elems_per_point = (stride_bytes / 4).max(1);
    let count = points.len() / elems_per_point;
    for k in 0..count {
        let base = k * elems_per_point;
        if base + 2 >= points.len() {
            break;
        }
        let t = if stride_bytes >= 16 && base + 3 < points.len() { points[base + 3] } else { 0.0 };
        let pt = [points[base], points[base + 1], points[base + 2], t];
        let mut fb = component_scale(matrix[0], pt[0]);
        fb = component_add(fb, component_scale(matrix[1], pt[1]));
        fb = component_add(fb, component_scale(matrix[2], pt[2]));
        fb = component_add(fb, matrix[3]);
        mn = component_min(mn, fb);
        fa = component_max(fa, fb);
    }
    for axis in 0..2 {
        if (fa[axis] as f64) - (mn[axis] as f64) < expand_eps {
            mn[axis] = (mn[axis] as f64 - expand_eps) as f32;
            fa[axis] = (expand_eps + fa[axis] as f64) as f32;
        }
    }
    let mut size = component_sub(fa, mn);
    if equalize {
        let i = if size[0] > size[1] { 0 } else { 1 };
        let j = 1 - i;
        let pad = ((size[i] as f64) - (size[j] as f64)) * pad_ratio;
        mn[j] = (mn[j] as f64 - pad) as f32;
        fa[j] = (fa[j] as f64 + pad) as f32;
        size[j] = size[i];
    }
    let f = if positive { 1.0f32 } else { 0.0f32 };
    let range = range_base - f * 2.0;
    let work = [
        range / size[0],
        range / size[1],
        f - (range / size[0]) * mn[0],
        f - (range / size[1]) * mn[1],
    ];
    apply(work);
    sub_apply();
    rebuild(1);
    TransformedBounds { min: mn, max: fa, size, positive_flag: positive, work }
}

/// 2 次元変換の構築結果（4×4 行列、行優先で対角は単位行列から始める）。
pub struct TwoDimTransform {
    /// 行列要素 [行][列]。
    pub matrix: [[f32; 4]; 4],
    /// 反転フラグ。
    pub flipped: bool,
}

/// 2 点と角度差から 2 次元変換を作る。
///
/// scale = (to - from) / f_scale。f_scale は基準値シームから
/// `base - flipped * 2` で作る。行列は
/// (0,0)=sx*cos, (0,1)=sy*sin, (0,3)=from.x,
/// (1,0)=-sin*sx, (1,1)=sy*cos, (1,3)=from.y を単位行列へ上書きする。
/// 最後に下位オブジェクトへの適用シームへ行列を渡し、
/// 再構築シーム（引数 1）を呼ぶ。
pub fn build_2d_transform(
    from: [f32; 2],
    to: [f32; 2],
    angle_difference: f32,
    flip: bool,
    base: f64,
    sub_apply: &mut dyn FnMut([[f32; 4]; 4]),
    rebuild: &mut dyn FnMut(i32),
) -> TwoDimTransform {
    let flipped = flip;
    let f_scale = (base - (if flipped { 1.0 } else { 0.0 }) * 2.0) as f32;
    let f_sin = angle_difference.sin();
    let f_cos = angle_difference.cos();
    let sx = (to[0] - from[0]) / f_scale;
    let sy = (to[1] - from[1]) / f_scale;
    let mut m = [[0.0f32; 4]; 4];
    for (i, row) in m.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    m[0][0] = sx * f_cos;
    m[0][1] = sy * f_sin;
    m[0][3] = from[0];
    m[1][0] = -f_sin * sx;
    m[1][1] = sy * f_cos;
    m[1][3] = from[1];
    sub_apply(m);
    rebuild(1);
    TwoDimTransform { matrix: m, flipped }
}

/// 支持キャスト判定の結果。
pub struct SupportCastResult {
    /// 戻り値（0.0 = ヒット、1.0 = なし）。
    pub returned: f32,
    /// ヒットフラグを立てたかどうか。
    pub has_hit: bool,
}

/// 平面に対する支持キャスト判定の部分着地。
///
/// 閾値 f = -tol、ただし f が下限シーム未満なら代替値シームを使う。
/// 正方向の支持点で内積が閾値未満なら即 1.0。負方向で
/// 内積が (1 - 閾値) 以下ならキャストシームを呼び、結果が tol 未満なら
/// ヒットとして 0.0 を返す。それ以外は 1.0。
#[allow(clippy::too_many_arguments)]
pub fn support_cast_test(
    plane_normal: Vec4,
    tol: f32,
    threshold_floor: f32,
    threshold_alt: f32,
    support: &dyn Fn(Vec4) -> Vec4,
    cast: &mut dyn FnMut() -> f32,
) -> SupportCastResult {
    let neg = [-plane_normal[0], -plane_normal[1], -plane_normal[2], -plane_normal[3]];
    let f = -tol;
    let f_threshold = if f < threshold_floor { threshold_alt } else { f };
    let out_pos = support(plane_normal);
    if dot3(plane_normal, out_pos) + plane_normal[3] * out_pos[3] < f_threshold {
        return SupportCastResult { returned: 1.0, has_hit: false };
    }
    let out_neg = support(neg);
    let d = dot3(plane_normal, out_neg) + plane_normal[3] * out_neg[3];
    if d <= 1.0 - f_threshold {
        let r = cast();
        if r < tol {
            return SupportCastResult { returned: 0.0, has_hit: true };
        }
    }
    SupportCastResult { returned: 1.0, has_hit: false }
}

/// フレーム照会の結果選択: 照会シームが成功 (0) なら結果の w 成分、
/// 失敗なら代替定数シームを返す。照会カウンタは呼び出しごとに増える。
pub fn frame_query_value(
    counter: &mut u32,
    query: &dyn Fn() -> Option<Vec4>,
    fallback: f32,
) -> f32 {
    *counter += 1;
    match query() {
        Some(out) => out[3],
        None => fallback,
    }
}

/// 接触フィルタ: 述語シームが偽の要素を末尾と入れ替えて除く走査。
/// 除去後に同じ添字を再検査する（添字を進めない）。
pub fn filter_contacts<T: Copy>(items: &mut Vec<T>, keep: &dyn Fn(&T) -> bool) {
    let mut i = 0;
    while i < items.len() {
        if !keep(&items[i]) {
            let last = items.len() - 1;
            if last != i {
                items[i] = items[last];
            }
            items.truncate(last);
        } else {
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume6_unit_tetra() {
        // 単位四面体: 三重積 = 1
        let v = tetrahedron_volume6([0.0, 0.0, 1.0, 0.0], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(v.abs(), 1.0);
    }

    #[test]
    fn bounds_identity_matrix() {
        let m = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 0.0]];
        let pts = [0.0, 0.0, 0.0, 0.0, 2.0, 4.0, 1.0, 0.0];
        let r = transformed_point_bounds(&pts, 16, &m, 0.001, 0.0, f32::MAX, f32::MIN, 0.0, false, false, 1.0, &mut |_| {}, &mut || {}, &mut |_| {});
        assert_eq!(r.min[0], 0.0);
        assert_eq!(r.max[0], 2.0);
        assert_eq!(r.max[1], 4.0);
        assert_eq!(r.size[0], 2.0);
        // range = 1、work[0] = 1/2、work[2] = 0 - (1/2)*0 = 0
        assert_eq!(r.work[0], 0.5);
        assert_eq!(r.work[2], 0.0);
    }

    #[test]
    fn transform_2d_no_flip_no_angle() {
        let t = build_2d_transform([1.0, 2.0], [3.0, 6.0], 0.0, false, 1.0, &mut |_| {}, &mut |_| {});
        assert_eq!(t.matrix[0][0], 2.0);
        assert_eq!(t.matrix[1][1], 4.0);
        assert_eq!(t.matrix[0][3], 1.0);
        assert_eq!(t.matrix[1][3], 2.0);
        assert!(!t.flipped);
    }

    #[test]
    fn support_cast_hit_and_miss() {
        // 支持点が常に原点 → 内積 0。正方向: 0 < 閾値(-0.1→代替 0.5?) を確認
        let mut cast_calls = 0;
        let r = support_cast_test([0.0, 0.0, 1.0, 0.0], 0.1, 0.0, 0.25, &|_| [0.0; 4], &mut || { cast_calls += 1; 0.05 });
        // f=-0.1 < floor 0.0 → threshold=0.25。正方向内積 0 < 0.25 → 即 1.0
        assert_eq!(r.returned, 1.0);
        assert_eq!(cast_calls, 0);
    }

    #[test]
    fn frame_query_paths() {
        let mut c = 0;
        assert_eq!(frame_query_value(&mut c, &|| Some([1.0, 2.0, 3.0, 4.0]), 9.0), 4.0);
        assert_eq!(frame_query_value(&mut c, &|| None, 9.0), 9.0);
        assert_eq!(c, 2);
    }

    #[test]
    fn filter_contacts_swap_remove() {
        let mut v = vec![1, 2, 3, 4];
        filter_contacts(&mut v, &|x| *x % 2 == 0);
        assert_eq!(v.len(), 2);
        assert!(v.contains(&2) && v.contains(&4));
    }
}
