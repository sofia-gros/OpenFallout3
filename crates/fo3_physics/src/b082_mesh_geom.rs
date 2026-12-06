//! Havok メッシュ幾何の計算核（バンドル B082、下書き）。
//!
//! 対象は台帳の要素トレースに現れる境界計算・支持関数誤差・格子探索・
//! 点群変換境界であり、定数や外部呼び出しは名前つきシームとして引数で受ける。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 3 成分内積（w を含めない）。
pub fn dot3(a: Vec4, b: Vec4) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// 成分ごとの最小値。
pub fn component_min(a: Vec4, b: Vec4) -> Vec4 {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}

/// 成分ごとの最大値。
pub fn component_max(a: Vec4, b: Vec4) -> Vec4 {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// 成分ごとの加算。
pub fn component_add(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

/// 成分ごとの減算。
pub fn component_sub(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

/// 全成分へのスカラー倍。
pub fn component_scale(a: Vec4, s: f32) -> Vec4 {
    [a[0] * s, a[1] * s, a[2] * s, a[3] * s]
}

/// 境界計算の結果（中心候補・広がり・戻り値）。
pub struct BoundsResult {
    /// 中心候補（2 回のスケール適用後）。
    pub center: Vec4,
    /// 広がり（保存された値が復元される）。
    pub extents: Vec4,
    /// 戻り値（広がりの x 成分）。
    pub returned: f32,
    /// ハル構築が必要かどうか。
    pub build_hull: bool,
}

/// 点列から境界中心と広がりを求める計算の部分着地。
///
/// 手順: 点が無ければ初期値の組をそのまま返し、戻り値は初期広がりの x。
/// 点がある場合は最小・最大を走査し、中心 = (最大+最小) * `center_scale`、
/// 広がり = 最大-最小、広がりの xyz をその最小成分で置き換え、
/// 広がり全体へ `1 / divisor` を掛け、最後に中心へ `final_scale` を掛ける。
/// 逆数近似と正規化呼び出し、正規化後の広がり復元はシーム（本関数では
/// 復元後の保存値をそのまま使うため計算結果には現れない）。
#[allow(clippy::too_many_arguments)]
pub fn bounds_center_and_extents(
    points: &[Vec4],
    has_nodes: bool,
    hull_flag: bool,
    divisor: f32,
    initial_center: f32,
    initial_extents: f32,
    center_scale: f32,
    final_scale: f32,
) -> BoundsResult {
    let mut center = [initial_center; 4];
    let mut extents = [initial_extents; 4];
    let mut build_hull = false;
    if has_nodes {
        build_hull = hull_flag;
        let mut mn = points[0];
        let mut mx = mn;
        for &v in points {
            mn = component_min(mn, v);
            mx = component_max(mx, v);
        }
        center = component_scale(component_add(mx, mn), center_scale);
        extents = component_sub(mx, mn);
        let m = extents[0].min(extents[1]).min(extents[2]);
        extents[0] = m;
        extents[1] = m;
        extents[2] = m;
        let inv = 1.0f32 / divisor;
        extents = component_scale(extents, inv);
        center = component_scale(center, final_scale);
    }
    BoundsResult { center, extents, returned: extents[0], build_hull }
}

/// 支持方向への射影誤差を、打ち切り上限まで累積する。
///
/// 各点について `p = dir * (dot3(dir, v) * coefficient) + v` を作り、
/// 距離関数シームの戻り値の平方根を加算する。加算直後に合計が上限以上に
/// なればその場で走査を打ち切る。頂点列の後に三角形重心列が同じ手順で続く。
pub fn support_error_accum(
    nodes: &[Vec4],
    tri_centroids: &[Vec4],
    dir: Vec4,
    limit: f32,
    coefficient: f32,
    distance_squared: &dyn Fn(Vec4) -> f32,
) -> f32 {
    let mut total = 0.0f32;
    for &v in nodes.iter().chain(tri_centroids.iter()) {
        let d = dot3(dir, v) * coefficient;
        let p = component_add(component_scale(dir, d), v);
        total += distance_squared(p).sqrt();
        if total >= limit {
            break;
        }
    }
    total
}

/// 三角形の 3 頂点平均（重心）。
pub fn triangle_centroid(a: Vec4, b: Vec4, c: Vec4) -> Vec4 {
    component_scale(component_add(component_add(a, b), c), 1.0f32 / 3.0f32)
}

/// 4 分割格子による反復絞り込み探索。
///
/// 範囲 [0,1]×[0,1] から始め、7 回の反復で 4×4 格子の中心点を評価し、
/// 最良セルの左下へ範囲を移す。評価は射影シームと比較対象ベクトル、
/// 誤差評価シームを通す。hi は x 成分だけが更新される（トレース通り）。
pub fn grid_refine_search(
    target: Vec4,
    initial_best: f32,
    project: &dyn Fn(Vec4) -> Vec4,
    evaluate: &dyn Fn(Vec4, f32) -> f32,
    out: &mut Vec4,
) -> f32 {
    let mut lo = [0.0f32, 0.0f32];
    let mut hi = [1.0f32, 1.0f32];
    let mut best = initial_best;
    let mut n = 7;
    loop {
        let w = (hi[0] - lo[0]) * 0.25;
        let h = w * 0.5;
        let d = hi[0] - lo[0];
        let mut best_idx = [0i32, 0i32];
        for i in 0..4 {
            for j in 0..4 {
                let mut p = [0.0f32; 4];
                p[0] = j as f32 * 0.25 * d + lo[0] + h;
                p[1] = i as f32 * 0.25 * d + lo[1] + h;
                let mut q = project(p);
                q[3] = 1.0f32 - dot3(q, target);
                let r = evaluate(q, best);
                if r < best {
                    best = r;
                    *out = q;
                    best_idx = [j, i];
                }
            }
        }
        lo[0] += best_idx[0] as f32 * 0.25 * d;
        lo[1] += best_idx[1] as f32 * 0.25 * d;
        hi[0] = w + lo[0];
        n -= 1;
        if n == 0 {
            break;
        }
    }
    best
}

/// セルの中心と半径二乗（八分木セルの判定材料）。
pub fn cell_center_radius(min: Vec4, max: Vec4) -> (Vec4, f32) {
    let sum = component_add(max, min);
    let center = component_scale(sum, 0.5);
    let delta = component_sub(center, max);
    let square = [delta[0] * delta[0], delta[1] * delta[1], delta[2] * delta[2], delta[3] * delta[3]];
    (center, dot3(square, square))
}

/// 深さビットを取り出す（w のビット列の下位側マスク）。
pub fn cell_depth(min_w_bits: u32) -> u32 {
    min_w_bits & 0xc0ff_ffff
}

/// 子セルの隅点。添字 0..7 は (min/max) の xyz 組み合わせ、範囲外は中心。
pub fn cell_corner(min: Vec4, max: Vec4, sum: Vec4, index: i32) -> Vec4 {
    match index {
        0 => [min[0], min[1], min[2], min[3]],
        1 => [max[0], min[1], min[2], min[3]],
        2 => [max[0], max[1], min[2], min[3]],
        3 => [min[0], max[1], min[2], min[3]],
        4 => [min[0], min[1], max[2], min[3]],
        5 => [max[0], min[1], max[2], min[3]],
        6 => [max[0], max[1], max[2], min[3]],
        7 => [min[0], max[1], max[2], min[3]],
        _ => component_scale(sum, 0.5),
    }
}

/// 点を出力へ積むかの判定（距離が半径二乗より大きい場合のみ）。
pub fn should_collect_point(accepted: bool, builder_accepts: bool) -> bool {
    !accepted && builder_accepts
}

/// 内外判定の反転適用。
pub fn apply_invert(inside: bool, invert: bool) -> bool {
    if invert { !inside } else { inside }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_two_points() {
        // 独立計算: mn=(0,0,0), mx=(4,2,6) → 中心=(4,2,6)*0.5*2=(4,2,6)
        // 広がり=(4,2,6,0) → xyz最小=2 → (2,2,2,0) → /2 → (1,1,1,0), 戻り値 1
        let r = bounds_center_and_extents(
            &[[0.0, 0.0, 0.0, 0.0], [4.0, 2.0, 6.0, 0.0]],
            true, false, 2.0, 9.0, 8.0, 0.5, 2.0,
        );
        assert_eq!(r.center, [4.0, 2.0, 6.0, 0.0]);
        assert_eq!(r.extents, [1.0, 1.0, 1.0, 0.0]);
        assert_eq!(r.returned, 1.0);
        assert!(!r.build_hull);
    }

    #[test]
    fn bounds_no_nodes_returns_initial() {
        let r = bounds_center_and_extents(&[], false, true, 2.0, 9.0, 8.0, 0.5, 2.0);
        assert_eq!(r.center, [9.0; 4]);
        assert_eq!(r.returned, 8.0);
    }

    #[test]
    fn support_accum_breaks_at_limit() {
        // 距離二乗シームが常に 4 を返す → 毎回 2 加算。limit 5 で 3 回目に打ち切り。
        let nodes = [[1.0, 0.0, 0.0, 0.0]; 10];
        let total = support_error_accum(&nodes, &[], [1.0, 0.0, 0.0, 0.0], 5.0, 1.0, &|_| 4.0);
        assert_eq!(total, 6.0);
    }

    #[test]
    fn grid_search_picks_origin_cell() {
        // 評価シーム: p の原点からの距離。最良は常に左下セル。
        let mut out = [0.0; 4];
        let best = grid_refine_search([0.0; 4], f32::MAX, &|p| p, &|q, _| q[0] * q[0] + q[1] * q[1], &mut out);
        assert!(best < 0.01);
        assert!(out[0] < 0.01 && out[1] < 0.01);
    }

    #[test]
    fn cell_center_and_corner() {
        let (center, r2) = cell_center_radius([0.0, 0.0, 0.0, 0.0], [2.0, 2.0, 2.0, 0.0]);
        assert_eq!(center, [1.0, 1.0, 1.0, 0.0]);
        assert_eq!(r2, 3.0);
        assert_eq!(cell_corner([0.0; 4], [2.0, 2.0, 2.0, 0.0], [2.0; 4], 6), [2.0, 2.0, 2.0, 0.0]);
        assert_eq!(cell_depth(0xffff_ffff), 0xc0ff_ffff);
    }
}
