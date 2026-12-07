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

/// 点列から境界中心と広がりを求める。
///
/// 手順: 点が無ければ初期値の組をそのまま返し、戻り値は初期広がりの x。
/// 点がある場合は最小・最大を走査し、中心 = (最大+最小) * `center_scale`、
/// 広がり = 最大-最小、広がりの xyz をその最小成分で置き換え、
/// 広がり全体へ `1 / divisor` を掛ける。次に広がりを保存し、
/// シャッフルした広がりへ逆数近似（r = 1/t、p = r*t*r、結果 = 2r - p）を
/// 適用してから、中心の正規化シーム・広がりの正規化シーム・
/// ノードベクトル初期化シームを順に呼び、保存した広がりを復元する。
/// 最後に中心へ `final_scale` を掛け、フラグがあればハル構築シームを呼ぶ。
/// `shuffle_w` はシャッフルで差し込まれる定数ベクトルの w 成分。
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
    shuffle_w: f32,
    normalize_center: &mut dyn FnMut(&mut Vec4),
    normalize_extents: &mut dyn FnMut(&mut Vec4),
    reset_nodes: &mut dyn FnMut(),
    build_hull_call: &mut dyn FnMut(),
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
        let saved = extents;
        let t = [extents[0], extents[1], extents[2], shuffle_w];
        let r = [1.0 / t[0], 1.0 / t[1], 1.0 / t[2], 1.0 / t[3]];
        let p = [r[0] * t[0] * r[0], r[1] * t[1] * r[1], r[2] * t[2] * r[2], r[3] * t[3] * r[3]];
        extents = [r[0] + r[0] - p[0], r[1] + r[1] - p[1], r[2] + r[2] - p[2], r[3] + r[3] - p[3]];
        normalize_center(&mut center);
        normalize_extents(&mut extents);
        reset_nodes();
        extents = saved;
        center = component_scale(center, final_scale);
        if hull_flag {
            build_hull_call();
        }
    }
    BoundsResult { center, extents, returned: extents[0], build_hull }
}

/// 支持方向への射影誤差を、打ち切り上限まで累積する。
///
/// 各点について `p = dir * (dot3(dir, v) * coefficient) + v` を作り、
/// 距離関数シームの戻り値の平方根を加算する。加算直後に合計が上限以上に
/// なれば、その走査だけを打ち切る。頂点列の走査の後に、三角形の重心
/// （3 頂点の和へ `centroid_coefficient` を掛けたもの）について同じ手順の
/// 2 本目の走査が続く（1 本目で打ち切っても 2 本目は実行される）。
pub fn support_error_accum(
    nodes: &[Vec4],
    tris: &[[Vec4; 3]],
    dir: Vec4,
    limit: f32,
    coefficient: f32,
    centroid_coefficient: f32,
    distance_squared: &dyn Fn(Vec4) -> f32,
) -> f32 {
    let mut total = 0.0f32;
    for &v in nodes {
        let d = dot3(dir, v) * coefficient;
        let p = component_add(component_scale(dir, d), v);
        total += distance_squared(p).sqrt();
        if total >= limit {
            break;
        }
    }
    for tri in tris {
        let c = component_add(component_add(tri[0], tri[1]), tri[2]);
        let v = component_scale(c, centroid_coefficient);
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
/// 最良値は反復ごとに `initial_best` へ戻される。射影結果の w は
/// `w_base - dot3(射影結果, target)` で作る。
pub fn grid_refine_search(
    target: Vec4,
    initial_best: f32,
    w_base: f32,
    project: &dyn Fn(Vec4) -> Vec4,
    evaluate: &dyn Fn(Vec4, f32) -> f32,
    out: &mut Vec4,
) -> f32 {
    let mut lo = [0.0f32, 0.0f32];
    let mut hi = [1.0f32, 1.0f32];
    let mut best = initial_best;
    let mut n = 7;
    loop {
        best = initial_best;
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
                q[3] = w_base - dot3(q, target);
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
/// 半径二乗は差分二乗の xyz 成分の水平和。
pub fn cell_center_radius(min: Vec4, max: Vec4) -> (Vec4, f32) {
    let sum = component_add(max, min);
    let center = component_scale(sum, 0.5);
    let delta = component_sub(center, max);
    let square = [delta[0] * delta[0], delta[1] * delta[1], delta[2] * delta[2], delta[3] * delta[3]];
    (center, square[0] + square[1] + square[2])
}

/// セルの境界（最小点・最大点）。
#[derive(Clone, Copy)]
pub struct CellBounds {
    /// 最小点（w のビット列に深さを持つ）。
    pub min: Vec4,
    /// 最大点。
    pub max: Vec4,
}

/// 点群収集: 構築シームの結果が成功でなければ何もせず戻る。
/// 保留スタック（末尾から取り出す）へ根セルを積み、正規化シームを呼び、
/// 根の深さビットを立てる。各セルについて中心・半径二乗・深さを求め、
/// 距離シームの (距離, 内側か) から採用可否を決める。距離が半径二乗より
/// 大きければ、未採用かつ構築側シームが受け入れる場合だけ
/// `w = sqrt(距離) * scale` の点を出力へ積む。そうでなく深さが上限未満なら
/// 子セル 8 個（隅点との最小・最大、深さ +1）をスタックへ積む。
#[allow(clippy::too_many_arguments)]
pub fn collect_points(
    root: CellBounds,
    depth_limit: i32,
    scale: f32,
    invert: bool,
    build_ok: &dyn Fn() -> bool,
    normalize_root: &mut dyn FnMut(&mut CellBounds),
    distance: &dyn Fn(Vec4) -> (f32, bool),
    builder_accepts: &dyn Fn(Vec4) -> bool,
    output: &mut Vec<Vec4>,
) {
    if !build_ok() {
        return;
    }
    let mut pending: Vec<CellBounds> = vec![root];
    normalize_root(&mut pending[0]);
    pending[0].min[3] = f32::from_bits(0x3f00_0000);
    while let Some(bounds) = pending.pop() {
        let (center, radius_squared) = cell_center_radius(bounds.min, bounds.max);
        let depth = (bounds.min[3].to_bits() & 0xc0ff_ffff) as i32;
        let (dist, inside) = distance(center);
        let accepted = apply_invert(inside, invert);
        if dist > radius_squared {
            if should_collect_point(accepted, builder_accepts(center)) {
                let mut point = center;
                point[3] = dist.sqrt() * scale;
                output.push(point);
            }
        } else if depth < depth_limit {
            let child_depth = ((depth as u32) + 1) | 0x3f00_0000;
            let sum = component_add(bounds.max, bounds.min);
            for i in 0..8 {
                let corner = cell_corner(bounds.min, bounds.max, sum, i);
                let mut child_min = component_min(center, corner);
                let child_max = component_max(center, corner);
                child_min[3] = f32::from_bits(child_depth);
                pending.push(CellBounds { min: child_min, max: child_max });
            }
        }
    }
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
        let order = std::cell::RefCell::new(Vec::new());
        let r = bounds_center_and_extents(
            &[[0.0, 0.0, 0.0, 0.0], [4.0, 2.0, 6.0, 0.0]],
            true, false, 2.0, 9.0, 8.0, 0.5, 2.0, 1.0,
            &mut |_| order.borrow_mut().push("nc"),
            &mut |_| order.borrow_mut().push("ne"),
            &mut || order.borrow_mut().push("rn"),
            &mut || order.borrow_mut().push("bh"),
        );
        assert_eq!(r.center, [4.0, 2.0, 6.0, 0.0]);
        assert_eq!(r.extents, [1.0, 1.0, 1.0, 0.0]);
        assert_eq!(r.returned, 1.0);
        assert!(!r.build_hull);
        // 正規化 2 回と初期化 1 回が順に呼ばれ、ハル構築は呼ばれない
        assert_eq!(*order.borrow(), vec!["nc", "ne", "rn"]);
    }

    #[test]
    fn bounds_no_nodes_returns_initial() {
        let r = bounds_center_and_extents(&[], false, true, 2.0, 9.0, 8.0, 0.5, 2.0, 1.0, &mut |_| {}, &mut |_| {}, &mut || {}, &mut || {});
        assert_eq!(r.center, [9.0; 4]);
        assert_eq!(r.returned, 8.0);
    }

    #[test]
    fn support_accum_breaks_at_limit() {
        // 距離二乗シームが常に 4 を返す → 毎回 2 加算。limit 5 で 3 回目に打ち切り。
        let nodes = [[1.0, 0.0, 0.0, 0.0]; 10];
        let total = support_error_accum(&nodes, &[], [1.0, 0.0, 0.0, 0.0], 5.0, 1.0, 1.0 / 3.0, &|_| 4.0);
        assert_eq!(total, 6.0);
        // 1 本目で打ち切っても 2 本目（三角形）は走査される: 頂点 10 件で打ち切り後、
        // 三角形 1 件で +2 され、合計が上限以上なので 2 本目も 1 件で打ち切る。
        let tris = [[[3.0, 0.0, 0.0, 0.0]; 3]; 5];
        let total2 = support_error_accum(&nodes, &tris, [1.0, 0.0, 0.0, 0.0], 5.0, 1.0, 1.0 / 3.0, &|_| 4.0);
        assert_eq!(total2, 8.0);
    }

    #[test]
    fn grid_search_picks_origin_cell() {
        // 評価シーム: p の原点からの距離。最良は常に左下セル。
        let mut out = [0.0; 4];
        let best = grid_refine_search([0.0; 4], f32::MAX, 1.0, &|p| p, &|q, _| q[0] * q[0] + q[1] * q[1], &mut out);
        assert!(best < 0.01);
        assert!(out[0] < 0.01 && out[1] < 0.01);
    }

    #[test]
    fn collect_points_paths() {
        use std::cell::Cell;
        let root = CellBounds { min: [0.0, 0.0, 0.0, 0.0], max: [2.0, 2.0, 2.0, 0.0] };
        // 構築失敗なら何もしない
        let mut out = Vec::new();
        collect_points(root, 1, 2.0, false, &|| false, &mut |_| {}, &|_| (100.0, true), &|_| true, &mut out);
        assert!(out.is_empty());
        // 距離 > 半径二乗、内側なので通常は不採用、反転すると採用され w = sqrt(100)*2 = 20
        collect_points(root, 1, 2.0, true, &|| true, &mut |_| {}, &|_| (100.0, true), &|_| true, &mut out);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0], [1.0, 1.0, 1.0, 20.0]);
        // 距離 0 <= 半径二乗かつ深さ上限 1: 根 + 子 8 件で距離シームが 9 回呼ばれる
        let calls = Cell::new(0);
        let mut out2 = Vec::new();
        collect_points(root, 1, 2.0, false, &|| true, &mut |_| {}, &|_| { calls.set(calls.get() + 1); (0.0, false) }, &|_| true, &mut out2);
        assert_eq!(calls.get(), 9);
        assert!(out2.is_empty());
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
