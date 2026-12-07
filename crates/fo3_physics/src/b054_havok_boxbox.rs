//! B054: 箱同士衝突検出 (台帳 G031 箱-箱系)。
//! 一致基準は計算トレース。別 VA / メンバ関数の呼び出しは名前付きシームとして明示する。
//! VV-02 検証で正典本文と要素単位で再照合し、不一致箇所を正典トレース通りに修正した。

use glam::{Vec3, Vec4};

/// 箱同士の分離軸検査の結果。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BoxBoxResult { Success, Failure }

/// 回転行列の要素 (行, 列) を絶対値で返す。列は glam の列ベクトルで保持する。
fn abs_elem(cols: &[Vec3; 3], row: usize, col: usize) -> f32 {
    let c = cols[col];
    let v = [c.x, c.y, c.z][row];
    v.abs()
}

/// 方向ベクトルへの回転適用 (RotatedDir): out_i = col0_i*x + col1_i*y + col2_i*z。
fn rotated_dir(cols: &[Vec3; 3], v: Vec3) -> Vec3 {
    cols[0] * v.x + cols[1] * v.y + cols[2] * v.z
}

/// 方向ベクトルへの逆回転適用 (RotatedInverseDir): out_i = col_i · v。
fn rotated_inverse_dir(cols: &[Vec3; 3], v: Vec3) -> Vec3 {
    Vec3::new(cols[0].dot(v), cols[1].dot(v), cols[2].dot(v))
}

/// 3 成分の逆平方根 (正典 hkBoxBoxUtils::rsqrtAll3): eps を加えてから逆平方根を取り、w は 0。
fn rsqrt_all3(v: &mut Vec4) {
    let eps = 1.192092896e-07f32;
    *v = Vec4::new(
        1.0 / (v.x + eps).sqrt(),
        1.0 / (v.y + eps).sqrt(),
        1.0 / (v.z + eps).sqrt(),
        0.0,
    );
}

/// 正典 hkBoxBoxUtils::selectIfGT3: greater の成分が than より大きければ result を select_if で置換する。
fn select_if_gt3(result: &mut Vec4, select_if: f32, greater: Vec4, than: f32) {
    if greater.x > than { result.x = select_if; }
    if greater.y > than { result.y = select_if; }
    if greater.z > than { result.z = select_if; }
}

/// 辺軸の射影ベクトル (正典メンバ関数 setvdProj の逐語移植)。
/// bRa の列は転置済み回転の列。a = dinA[nextNext] * col[next]、b = dinA[next] * col[nextNext]、差の絶対値。
fn set_vd_proj(b_ra_cols: &[Vec4; 3], next: usize, next_next: usize, d_in_a: Vec4) -> Vec4 {
    let a = b_ra_cols[next] * [d_in_a.x, d_in_a.y, d_in_a.z, d_in_a.w][next_next];
    let b = b_ra_cols[next_next] * [d_in_a.x, d_in_a.y, d_in_a.z, d_in_a.w][next];
    (a - b).abs()
}

/// 箱同士の分離軸検査 (G031-00a3bc00)。面軸 2 組 + 辺軸 3 組の全てを正典本文通りに実装する。
/// rot_cols は A から見た B の回転の列 (絶対値化は内部で行う)。
/// tolerance は引数の許容誤差、member_tolerance は検出オブジェクト保持の許容誤差 (辺軸の比較用)。
#[allow(clippy::too_many_arguments)]
pub fn box_box_check_intersection(
    rot_cols: [Vec3; 3],
    radius_a: Vec3, radius_b: Vec3,
    d_in_a: Vec3, d_in_b: Vec3,
    tolerance: Vec4,
    member_tolerance: Vec4,
    sep_dist: &mut [Vec4; 5],
) -> BoxBoxResult {
    const EDGE_IGNORE_TOLERANCE: f32 = 1.0 / 0.001;
    const FLT_MIN_PS: f32 = -1e17;
    // 絶対値回転の列。
    let abs_cols = [
        Vec3::new(rot_cols[0].x.abs(), rot_cols[0].y.abs(), rot_cols[0].z.abs()),
        Vec3::new(rot_cols[1].x.abs(), rot_cols[1].y.abs(), rot_cols[1].z.abs()),
        Vec3::new(rot_cols[2].x.abs(), rot_cols[2].y.abs(), rot_cols[2].z.abs()),
    ];
    {
        let width = rotated_dir(&abs_cols, radius_b);
        let proj = d_in_a.abs() - (width + radius_a);
        if proj.x > tolerance.x || proj.y > tolerance.y || proj.z > tolerance.z {
            return BoxBoxResult::Failure;
        }
        sep_dist[0] = Vec4::from((proj, 0.0));
    }
    {
        let width = rotated_inverse_dir(&abs_cols, radius_a);
        let proj = d_in_b.abs() - (width + radius_b);
        if proj.x > tolerance.x || proj.y > tolerance.y || proj.z > tolerance.z {
            return BoxBoxResult::Failure;
        }
        sep_dist[1] = Vec4::from((proj, 0.0));
    }
    // 転置回転 bRa の列 (元の回転の行)。
    let b_ra = [
        Vec4::new(rot_cols[0].x, rot_cols[1].x, rot_cols[2].x, 0.0),
        Vec4::new(rot_cols[0].y, rot_cols[1].y, rot_cols[2].y, 0.0),
        Vec4::new(rot_cols[0].z, rot_cols[1].z, rot_cols[2].z, 0.0),
    ];
    let sq = [
        Vec4::new(b_ra[0].x * b_ra[0].x, b_ra[0].y * b_ra[0].y, b_ra[0].z * b_ra[0].z, b_ra[0].w * b_ra[0].w),
        Vec4::new(b_ra[1].x * b_ra[1].x, b_ra[1].y * b_ra[1].y, b_ra[1].z * b_ra[1].z, b_ra[1].w * b_ra[1].w),
        Vec4::new(b_ra[2].x * b_ra[2].x, b_ra[2].y * b_ra[2].y, b_ra[2].z * b_ra[2].z, b_ra[2].w * b_ra[2].w),
    ];
    let d_in_a4 = Vec4::from((d_in_a, 0.0));
    // 辺軸ブロック (next, nextNext, 幅の式, 二乗和の組, 格納先) は正典の 3 ブロックを逐語で展開する。
    let edge_blocks: [(usize, usize, [f32; 3], (usize, usize), usize); 3] = [
        (1, 2, [
            abs_elem(&rot_cols, 2, 0) * radius_a.y + abs_elem(&rot_cols, 1, 0) * radius_a.z + abs_elem(&rot_cols, 0, 2) * radius_b.y + abs_elem(&rot_cols, 0, 1) * radius_b.z,
            abs_elem(&rot_cols, 2, 1) * radius_a.y + abs_elem(&rot_cols, 1, 1) * radius_a.z + abs_elem(&rot_cols, 0, 2) * radius_b.x + abs_elem(&rot_cols, 0, 0) * radius_b.z,
            abs_elem(&rot_cols, 2, 2) * radius_a.y + abs_elem(&rot_cols, 1, 2) * radius_a.z + abs_elem(&rot_cols, 0, 1) * radius_b.x + abs_elem(&rot_cols, 0, 0) * radius_b.y,
        ], (2, 1), 2),
        (2, 0, [
            abs_elem(&rot_cols, 2, 0) * radius_a.x + abs_elem(&rot_cols, 0, 0) * radius_a.z + abs_elem(&rot_cols, 1, 2) * radius_b.y + abs_elem(&rot_cols, 1, 1) * radius_b.z,
            abs_elem(&rot_cols, 2, 1) * radius_a.x + abs_elem(&rot_cols, 0, 1) * radius_a.z + abs_elem(&rot_cols, 1, 2) * radius_b.x + abs_elem(&rot_cols, 1, 0) * radius_b.z,
            abs_elem(&rot_cols, 2, 2) * radius_a.x + abs_elem(&rot_cols, 0, 2) * radius_a.z + abs_elem(&rot_cols, 1, 1) * radius_b.x + abs_elem(&rot_cols, 1, 0) * radius_b.y,
        ], (2, 0), 3),
        (0, 1, [
            abs_elem(&rot_cols, 1, 0) * radius_a.x + abs_elem(&rot_cols, 0, 0) * radius_a.y + abs_elem(&rot_cols, 2, 2) * radius_b.y + abs_elem(&rot_cols, 2, 1) * radius_b.z,
            abs_elem(&rot_cols, 1, 1) * radius_a.x + abs_elem(&rot_cols, 0, 1) * radius_a.y + abs_elem(&rot_cols, 2, 0) * radius_b.z + abs_elem(&rot_cols, 2, 2) * radius_b.x,
            abs_elem(&rot_cols, 1, 2) * radius_a.x + abs_elem(&rot_cols, 0, 2) * radius_a.y + abs_elem(&rot_cols, 2, 1) * radius_b.x + abs_elem(&rot_cols, 2, 0) * radius_b.y,
        ], (1, 0), 4),
    ];
    for (next, next_next, width, (sq_hi, sq_lo), slot) in edge_blocks {
        let mut proj = set_vd_proj(&b_ra, next, next_next, d_in_a4);
        proj -= Vec4::new(width[0], width[1], width[2], 0.0);
        let mut inv_len = sq[sq_hi] + sq[sq_lo];
        rsqrt_all3(&mut inv_len);
        proj *= inv_len;
        if proj.x > member_tolerance.x || proj.y > member_tolerance.y || proj.z > member_tolerance.z {
            return BoxBoxResult::Failure;
        }
        select_if_gt3(&mut proj, FLT_MIN_PS, inv_len, EDGE_IGNORE_TOLERANCE);
        sep_dist[slot] = proj;
    }
    BoxBoxResult::Success
}

/// マニフォールドへ辺-辺の追加点を条件付きで加える (G031-00a3d0e0)。
pub fn box_box_add_additional_edge(
    in_manifold: bool,
    is_valid: bool,
    distance: f32,
    closest_point_dist: f32,
    mut add_point: impl FnMut(),
) {
    if !in_manifold && is_valid && distance >= closest_point_dist * 0.999 {
        add_point();
    }
}

/// 辺同士の特徴から 4 通りの符号反転バリエーションを追加する (G031-00a3d5d0)。
/// 小端エンディアン側の軸シフト (X=3, Y=2, Z=1) を使う。
pub fn box_box_add_additional_edges(
    base_feature_a: u32, base_feature_b: u32,
    next_vert_a: i32, next_vert_b: i32,
    mut add_helper: impl FnMut(u32, u32),
) {
    fn shift(next_vert: i32) -> u32 { match next_vert { 0 => 3, 1 => 2, _ => 1 } }
    let (mut fa, mut fb) = (base_feature_a, base_feature_b);
    add_helper(fa, fb);
    let sign_flip_a = 1u32 << (shift(next_vert_a) + 4);
    let sign_flip_b = 1u32 << (shift(next_vert_b) + 4);
    fa ^= sign_flip_a;
    add_helper(fa, fb);
    fb ^= sign_flip_b;
    add_helper(fa, fb);
    fa ^= sign_flip_a;
    add_helper(fa, fb);
}

/// 最も分離量の大きい特徴を探す走査 (G031-00a3d7c0 の走査部分、正典逐語)。
pub fn box_box_best_sep_feature(sep_dist: &[Vec4; 5]) -> (i32, f32) {
    let mut sep_feature = 0i32;
    let mut best_dist = sep_dist[0].x;
    for i in 0..5 {
        if sep_dist[i].x > best_dist { sep_feature = (i << 2) as i32; best_dist = sep_dist[i].x; }
        if sep_dist[i].y > best_dist { sep_feature = (i << 2) as i32 + 1; best_dist = sep_dist[i].y; }
        if sep_dist[i].z > best_dist { sep_feature = (i << 2) as i32 + 2; best_dist = sep_dist[i].z; }
    }
    (sep_feature, best_dist)
}

/// 特徴点キャッシュ (検証データ構築シームが読み書きするモデル)。
#[derive(Default)]
pub struct FeaturePointCache {
    pub feature_index_a: i32,
    pub feature_index_b: i32,
}

/// 最も近い特徴を探す (G031-00a3d7c0)。検証データ生成・ビットセット計算・マニフォールド検索・
/// 有効性判定は別 VA / メンバ関数のシーム。戻り値: 0=有効な点なし / 1=既にマニフォールド内 / 2=有効な点。
/// 棄却した特徴は分離量を -3.40282e+38 に落として再走査する (最大 8 回、正典の静的定数)。
#[allow(clippy::too_many_arguments)]
pub fn box_box_find_closest_point(
    sep_dist: &mut [Vec4; 5],
    feature_ids: &mut (u8, u8),
    cache: &mut FeaturePointCache,
    mut build_face_a: impl FnMut(&mut FeaturePointCache, i32),
    mut build_face_b: impl FnMut(&mut FeaturePointCache, i32),
    mut build_edge: impl FnMut(&mut FeaturePointCache),
    mut calc_bitset_face_a: impl FnMut(&FeaturePointCache) -> u8,
    mut calc_bitset_face_b: impl FnMut(&FeaturePointCache) -> u8,
    mut set_edge_ids: impl FnMut(&mut FeaturePointCache, &mut (u8, u8)),
    mut find_in_manifold: impl FnMut(u8, u8) -> bool,
    mut is_valid_face_a: impl FnMut(&FeaturePointCache) -> bool,
    mut is_valid_face_b: impl FnMut(&FeaturePointCache) -> bool,
    mut is_valid_edge: impl FnMut(&FeaturePointCache) -> bool,
) -> i32 {
    for _ in 0..8 {
        let (sep_feature, _) = box_box_best_sep_feature(sep_dist);
        if sep_feature <= 2 {
            let feature_index = sep_feature;
            feature_ids.0 = sep_feature as u8;
            build_face_a(cache, feature_index);
            feature_ids.1 = calc_bitset_face_a(cache);
            if find_in_manifold(feature_ids.0, feature_ids.1) { return 1; }
            if is_valid_face_a(cache) { return 2; }
        } else if sep_feature <= 6 {
            let feature_index = sep_feature - 4;
            feature_ids.0 = sep_feature as u8;
            build_face_b(cache, feature_index);
            feature_ids.1 = calc_bitset_face_b(cache);
            if find_in_manifold(feature_ids.0, feature_ids.1) { return 1; }
            if is_valid_face_b(cache) { return 2; }
        } else {
            let f_i = sep_feature - 8;
            cache.feature_index_a = f_i >> 2;
            cache.feature_index_b = f_i & 3;
            build_edge(cache);
            set_edge_ids(cache, feature_ids);
            cache.feature_index_a = feature_ids.0 as i32;
            cache.feature_index_b = feature_ids.1 as i32;
            if find_in_manifold(feature_ids.0, feature_ids.1) { return 1; }
            if is_valid_edge(cache) { return 2; }
        }
        // 棄却: その特徴の分離量を最小値へ落として再走査する。
        let slot = (sep_feature >> 2) as usize;
        match sep_feature & 3 {
            0 => sep_dist[slot].x = -3.40282e+38,
            1 => sep_dist[slot].y = -3.40282e+38,
            _ => sep_dist[slot].z = -3.40282e+38,
        }
    }
    0
}

/// 箱マニフォールドの計算ドライバ (G031-00a3e820)。各段は別 VA / メンバ関数のシーム、
/// 制御フローと定数 (許容誤差の 0.05 倍、有効点コード 2) は正典通り。
#[allow(clippy::too_many_arguments)]
pub fn box_box_calc_manifold(
    num_points: usize,
    point_distances: &[f32],
    tolerance4: Vec4,
    is_complete: bool,
    mut init_work: impl FnMut(),
    mut refresh_manifold: impl FnMut(),
    mut query_normal_consistency: impl FnMut() -> bool,
    mut check_intersection: impl FnMut(Vec4) -> BoxBoxResult,
    mut find_closest: impl FnMut() -> i32,
    mut calc_normal: impl FnMut(i32, bool),
    mut manifold_normal_initialized: impl FnMut() -> bool,
    mut check_normal_consistency: impl FnMut(),
    mut add_point: impl FnMut() -> BoxBoxResult,
    mut find_additional: impl FnMut(),
) {
    init_work();
    refresh_manifold();
    let request_normal = query_normal_consistency();
    if !request_normal && is_complete { return; }
    let points_available = if num_points > 0 {
        let mut min_dist = point_distances[point_distances.len() - 1];
        for i in (0..num_points - 1).rev() {
            min_dist = min_dist.min(point_distances[i]);
        }
        min_dist -= tolerance4.x * 0.05;
        check_intersection(Vec4::splat(min_dist))
    } else {
        check_intersection(tolerance4)
    };
    if points_available == BoxBoxResult::Success {
        let valid = find_closest();
        if request_normal && valid != 0 {
            calc_normal(valid, valid == 2);
            if manifold_normal_initialized() {
                check_normal_consistency();
            }
        }
        if valid == 2 && add_point() == BoxBoxResult::Success {
            find_additional();
        }
    }
}
